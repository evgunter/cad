//! `offset_charts_together` — the SIMULTANEOUS offset door for bodies
//! whose junction corners mix PLANES with cylinder, cone, sphere and
//! torus walls.
//!
//! # Why the planar door could not simply be widened
//!
//! [`crate::offset_planes_together`] solves a corner as `nᵢ·x = cᵢ`
//! over the distinct moved planes meeting it: three equations, three
//! unknowns, Cramer. **Measured on this unit's own corpus, a curved
//! junction corner does not have three equations.** A full revolve's
//! rim vertex is incident to exactly TWO distinct surfaces — the wall
//! and the cap it meets — and two surfaces determine a CURVE, not a
//! point. What pins the vertex on that curve is the revolve's own seam,
//! whose azimuth is conventional data (D2) carried from the operand,
//! exactly as the planar door carries a line's `t = 0` anchor.
//!
//! So this is not "the planar solve with more surface kinds". It is a
//! different reduction, and it exists in this shape because the corpus
//! was measured before it was written:
//!
//! ```text
//! sphere-zone vase   4 corners  2 [plane ∩ sphere]     + 2 axis poles
//! cone frustum       4 corners  2 [plane ∩ cone]       + 2 axis poles
//! drum               4 corners  2 [plane ∩ cylinder]   + 2 axis poles
//! bellied pot        2 corners  2 [plane ∩ sphere]
//!                    2 corners  2 [cylinder ∩ sphere]
//!                    2 corners  2 [plane ∩ cylinder]   + 2 axis poles
//! partial wedge      4 corners  3 [cylinder ∩ plane ∩ plane]
//!                    2 corners  3 [plane ∩ plane ∩ plane]
//! sphere lune        2 corners  3 [sphere ∩ meridian ∩ meridian]
//! klein elbow        4 corners  2 [torus ∩ meridian]
//! full torus         2 corners  1 [torus seam ∩ torus seam]
//! D-shaft            4 corners  3 [cylinder ∩ plane ∩ plane]
//! bored box          8 corners  3 [plane ∩ plane ∩ plane]
//!                    4 corners  2 [cylinder ∩ plane]
//! ```
//!
//! There is no `plane ∩ curved ∩ curved` corner anywhere in it, and no
//! corner with two axis-parallel planes holding the axis between them
//! and a curved wall, so neither is built: both refuse typed
//! ([`ReplaceFaceError::TogetherAxialCorner`]) rather than being
//! written on the presumption that something will need them.
//!
//! # Charts, not material
//!
//! Each move's distance is along its chart's stored normal, and no
//! face's sense decides the move: its argument is stated against charts
//! alone, so it takes construction state, a [`Body`] tier 2 in and
//! tier 2 out, where a door whose argument means something about
//! material takes an [`crate::AtRestBody`] (`crates/topo/README.md`,
//! "Shell and offset surgery"). Its result becomes finished only
//! through the scalar's finish ([`crate::finish`](fn@crate::finish)): on an inside-out solid the
//! charts move as they would on any other, and the result refuses
//! there as the operand would, `NegativeVolume`.
//!
//! # The reduction
//!
//! Every surface this door accepts is a surface of revolution about ONE
//! axis `(o, a)`, or a plane normal to it, or a plane PARALLEL to it —
//! through the axis or beside it, at any stand-off. That roster is what
//! "axial" means here: expressible in one axial frame. It is closed
//! under the door's own output (an offset moves each kind within
//! itself), so a body the door built passes its gate again. Passing the gate is not building: a second
//! run meets the same corner and edge solves as the first, and an
//! offset large enough to change the body's topology is not seen by
//! them — [`meeting_lines_hold`] reads the one such change this door
//! knows, before any corner is solved.
//! A point `p` is read in axial coordinates
//!
//! ```text
//! h = (p − o)·a          the station along the axis
//! ρ = |p − o − a·h|      the distance from it
//! e = (p − o − a·h)/ρ    the azimuth direction (undefined at ρ = 0)
//! ```
//!
//! and in the `(ρ, h)` half-plane every accepted surface is a LINE or a
//! CIRCLE:
//!
//! | surface | in `(ρ, h)` |
//! |---|---|
//! | plane normal to `a` | the line `h = h₀` |
//! | cylinder | the line `ρ = r` |
//! | cone | the generator line through `(0, h_apex)` |
//! | sphere centred on `a` | the circle `ρ² + (h − h_c)² = R²` |
//! | torus coaxial with `a` | the meridian circle `(ρ − R)² + (h − h_c)² = r²` |
//! | plane parallel to `a` | not a profile constraint at all — through the axis it fixes the AZIMUTH; at stand-off `c` it fixes the azimuth given `ρ` (`ρ·cos(φ − φ_n) = c`, `φ_n` its normal's azimuth) |
//!
//! A corner is therefore solved in two steps, the profile first and
//! the azimuth from it, both closed form, neither of them marching:
//!
//! 1. **the profile** — the first well-conditioned PAIR of profile
//!    constraints, solved as line∩line or line∩circle, with every
//!    further profile constraint VERIFIED against the answer. A corner
//!    with ONE profile circle is answered too, from the fact the wedge
//!    fixture taught this module: a partial revolve's meridian caps
//!    stop containing the axis when offset, so the corner they meet is
//!    displaced off it. TWO moved caps meet in a line parallel to the
//!    axis, which is the derived wall constraint `ρ = ρ_L` and the
//!    same line∩circle solve; ONE moved cap leaves the profile angle
//!    free, and it is CARRIED — the old corner's point moved
//!    concentrically with its circle, the same conventional datum the
//!    sphere-seam mint below trusts. A corner ALL of whose faces lie
//!    on ONE surface of revolution — a full torus's seam vertex, where
//!    the tube's two half-circle walls meet along their meridian seams
//!    and share their two equators — is a point OF that surface, and
//!    the offset of a surface moves each of its points along its own
//!    normal: so the corner is the old point's image under the one
//!    profile's own offset, the concentric move on a circle and the
//!    perpendicular foot on a line, with the azimuth carried as every
//!    seam's is;
//! 2. **the azimuth** — carried from the old vertex when no plane
//!    parallel to the axis meets this corner (the seam's own
//!    conventional datum) or when the one that does touches the wall
//!    along an edge of it (a fillet's trimline), solved as circle∩plane
//!    when exactly one cuts it, or read off the moved caps' meeting line when a
//!    circle-profile corner stands on two.
//!
//! **The offsets themselves are [`geom_brep::offset_surface`]'s** — the
//! same analytic mint the general door uses. One derivation, not a
//! second copy that could drift from it.
//!
//! # Every edge, and where its carrier comes from
//!
//! An edge whose two charts do not move keeps its carrier, and only
//! its window is re-read. A moved edge's carrier is one of two things.
//!
//! **A rim between a sphere, torus or cone wall and a plane parallel to
//! the axis is the moved pair's own SECTION** —
//! [`geom_brep::plane_sphere_section`]'s circle, great or small,
//! [`geom_brep::plane_torus_section`]'s two meridian circles when the
//! moved plane stands through the axis or its two spiric ovals when it
//! stands beside it, and [`geom_brep::plane_cone_section`]'s generator
//! pair when the moved plane holds the moved apex, the line the old
//! edge's middle stands nearer. Beside the apex the cone's section is a
//! hyperbola, and the edge is its exact rational-quadratic arc between
//! the moved corners, on the branch the old edge's middle stands beside
//! ([`geom_brep::ConicBranch::arc`]); it rests where the plane×cone
//! section states the bounds that retire its tube or where that tube
//! certifies, and an arc whose tube cannot certify it refuses as
//! [`ReplaceFaceError::TogetherConicArc`]. The kind is the
//! section's, whatever the old carrier's was: a cavity's cap offset off
//! the axis turns a meridian circle into a spiric, and a run that puts
//! it back turns the spiric into a circle. The old carrier
//! supplies only which of the two torus curves the rim is (its
//! midpoint's side of the cap's trace of the axis) and the sense (its
//! plane normal against the section's).
//!
//! **Every other carrier keeps the OLD carrier's kind and conventional
//! frame with its position re-solved** — a line keeps its direction
//! and moves perpendicular to itself, a latitude circle (a rim between
//! two charts, or a full tube's equator seam) keeps its normal and
//! `u_ref` and takes the corner's own station and radius, a sphere
//! seam's great circle keeps its centre and plane and takes the
//! chart's radius.
//!
//! Then the carrier is **verified**: both endpoints are read onto it
//! and metered, and its midpoint is metered against BOTH moved
//! surfaces. The parameters are always re-read, because a corner's
//! motion slides an endpoint ALONG its own edge as readily as it moves
//! the edge.
//!
//! # Which refusals have a row, and what builds their operand
//!
//! A `what:` string with a row is one a test reaches; whether a DOOR
//! builds the operand that reaches it is a separate fact, and the two
//! lists keep them apart. Everything else is written for correctness
//! and said so at the end.
//!
//! **A door builds the operand, and `shell` reaches the refusal:** the
//! two-root tie of [`ReplaceFaceError::TogetherAxialCorner`] ([`tie`];
//! the opened tangent dome, `shell_curved_mouth`); the
//! meridian-pair arm's parallel-caps refusal (the half-turn lune) and
//! its tangent-or-miss refusal (the narrow 20° lune, whose moved caps'
//! meeting line stands `t/sin 10° ≈ 0.288` from the axis, past the
//! shrunk circle's `r − t = 0.25`) — both `torax_axial`;
//! `TogetherNotAxial`'s oblique-plane arm; `TogetherEdgeDisagreement`
//! (`sf2b_r1_probes`); the window's no-forward-window refusal
//! (`sf2b_r1_probes::r1p2`'s sliver wedge, whose moved meridian planes
//! cross outside the shrunk wall, and `sf2b_r2_probes`'s 1/12-turn
//! conical wedge, whose moved caps cross outside the shrunk top disc);
//! the apex corner of a whole cone's wedge, read as a pole beside two
//! moved caps, as `TogetherEdgeDisagreement` (`sf2b_r2_probes`).
//!
//! **A hand-made operand, or the door called directly:** the
//! no-profile-constraint refusal (a wedge's axis edge split by
//! `Body::split_edge`, `shell7_seam_corner`); the line-beside-a-
//! meridian refusal (a wedge's wall/cap generator split the same way,
//! `shell7_seam_corner`); the partial-set and chart-mixed gates and the
//! sphere lune's whole rim solve (`offset_charts_together` called
//! directly, `torax_axial` — `shell`'s closing tier 3 needs a volume
//! the sphere flux arm cannot yet give the cavity's lens face, whose
//! rims are the moved caps' off-centre sections).
//!
//! **The re-author's turned ends have door-built rows**: a revolved
//! point whose ends the moved meridian caps turn about the axis — the
//! klein elbow's equator seams (`torax_axial`, `verbs_shell`,
//! `shell7_seam_corner`, `torax_interval`). The two-arc lune's seam,
//! cut by hand, is construction state since tier 3's check 12, so its
//! `shell` row is retired; the partial revolve ends with the merge,
//! which glues cocircular arcs' walls into one.
//!
//! **The near-tangent arms have door-built rows**, all on a dome over a
//! cylinder (`shell_curved_mouth`, `sf2b_axial`): [`branch`]'s side of
//! the foot (a cap short of tangent by `1e-12`, whose roots tie), and
//! [`tangent_foot`] (the tangent dome, whose roots tie on the foot
//! itself, and the tangent bullet, too ill-conditioned to solve). The
//! profile solve's own refusal for a pair that is nearly tangent outside
//! the band, parallel, or missing has none
//! (`work/shell/axial-corner-nearly-tangent-refusal-has-no-row.md`).
//!
//! **The carried arms themselves have door-built rows**: a full tube's
//! seam vertex (torus circle), a drum's collinear wall vertex
//! (cylinder line) and a frustum's collinear generator vertex (cone
//! line) all shell through `shell7_seam_corner`. A cap's collinear
//! vertex (station line) is read only by this door on a body in
//! construction state (`shell7_seam_corner`'s collinear-cap row): a
//! vertex whose only surface is a plane has every face round it on
//! that plane, which tier 3 refuses at rest (check 12), so `shell`'s
//! finished operands never carry one. A sphere's same-surface vertex is
//! carried by a finished operand only where the merge records its run as
//! skipped (a period closed): the two-lune ball's poles, which `shell`
//! hollows (`step-import`'s `poles_inside_a_seam_region`), and a
//! sphere-circle vertex on the meridian-split side-cut ball's equator,
//! which `shell` refuses earlier at the side cut's corner. No revolve
//! builds a same-surface latitude (the partial revolve ends with the
//! merge, which glues cocircular arcs' walls), so the sphere-circle arm
//! has a direct-door row only: `shell7_seam_corner`'s two-arc sphere,
//! its latitude cut through the Euler door. **No row at all**, written for correctness:
//! the latitude posture's off-axis-centre refusal (no door-built
//! operand carries a circle between two distinct non-torus,
//! non-sphere charts with its centre off the axis; `torax_axial`
//! demonstrates it by mutation), the section rim mint's refusals (a cap
//! at or past its torus wall's inner equator or out of its reach, a
//! cap the section and the spiric constructor read on opposite sides
//! of the axis, a wall the section refuses as an operand, a midpoint
//! on the cap's trace of the axis, a sense that does not transfer, an
//! old carrier with no plane), the
//! circle-beside-three-caps refusal, the axis-pole station arm and its
//! off-axis-circle arm (a torus meridian cannot contain a pole,
//! `R − r > 0` keeps it clear), the seam arms' refusing sides, the
//! over-determined-azimuth arm — no constructible body here has more
//! than one plane parallel to the axis at a corner that is not also
//! all-planar or a cap pair — the re-author's turned-start refusal
//! (every door-built revolved point's sketch plane contains its axis; a
//! mutation that keeps the old azimuth reaches it on the klein elbow)
//! and its in-plane extrusion refusal (an extrude's vector never lies
//! in its own sketch plane), and the window's one-point refusal (a
//! door-built edge has two distinct ends), the anchor's undecided
//! tie-break (a fresh carrier's frame would have to put the old point
//! within the band of a quarter turn from its old parameter), and the
//! open-conic refusal, [`ReplaceFaceError::TogetherConicArc`], with
//! the hyperbola arm's own refusals (every door-built hyperbolic arc's
//! stretch stands clear of the moved apex's height, and its corners are
//! on its branch).
//!
//! **A chart that holds still beside ones that move**: `shell`'s opened
//! face. The klein elbow opened at both caps and at one (`verbs_shell`),
//! the lune opened at one cap and at both (`torax_axial`) — in the second
//! the corner stays on the axis, the pole arm answering the cap pair that
//! meets there. The extruded-point
//! re-author's moved stations are door-built by the bored hex prism
//! (`verbs_shell`).
//!
//! # What this door does not do
//!
//! - **No marching, no SSI, no crossing-pipeline entry.** Every solve
//!   above is a quadratic at worst.
//! - **It does not route through the C5 table.** A body with a surface
//!   that is neither of revolution about one axis nor a plane normal
//!   or parallel to it — or whose kind the gate does not know — never
//!   reaches here and keeps the refusal it had. The two section arms a
//!   rim calls are the table's own closed forms, called by name rather
//!   than through `route`: the one home of each pair's arithmetic. A
//!   FULL revolve's torus or sphere rim is a latitude circle and is
//!   this door's own.
//! - **It does not touch global clearance.** `shell`'s wall-clearance
//!   gate is the operand's and is unchanged; this door decides corners
//!   and edges. A sliver WEDGE whose two moved meridian planes cross
//!   outside the shrunk wall has no cavity at all, and every one of its
//!   rim corners still solves locally — each meets only ONE meridian
//!   plane — but the rim edge between two of them reads backwards, and
//!   the window's forward decision refuses it at the door
//!   (`OffsetAxialRead::EdgeWindow`, measured on `sf2b_r1_probes::r1p2`).
//!   That is a local symptom of a global fact, not a clearance meter.
//! - **It does not build a body whose topology the offset changes.** Two
//!   moved planes parallel to the axis that share no edge meet in a line
//!   no corner or edge reads; an offset that carries it into another
//!   region of a coaxial cylinder, sphere or torus — the fat klein elbow
//!   grown until its caps meet inside the tube, or a thin one grown
//!   until they meet beyond it — gives the true offset a new edge and a
//!   second region on each plane, and the door refuses it
//!   ([`ReplaceFaceError::TogetherAxialMeetingLine`],
//!   [`meeting_lines_hold`]) rather than return the operand's topology, a
//!   strict subset. It reads only that pair against those walls: a cone
//!   wall, a meeting locus with a plane normal to the axis or a curved
//!   wall in it, a third plane's cut that differs between the poses, and
//!   any other change of the body's global topology are not seen, and a
//!   line is skipped only where a third plane proven to support the
//!   operand cuts it away. `shell` does not reach the pose it reads — a
//!   cavity moves its caps inward — but a direct call does.
//!
//! # Conditioning
//!
//! As in the planar door, a dimensionless quantity's lever is the
//! geometry being judged and never the request: the profile solve's
//! `|det|` — a sine between two unit 2-D normals — is levered by the
//! arms of the corner's own incident edges ([`corner_arms`]), and the azimuth
//! solve's two roots
//! are separated by a LENGTH that is metered as one. A corner asked to
//! move nothing is answered before any meter runs. This is also what
//! refuses a TANGENT profile: a wall meeting a sphere with no angle
//! between them has no transversal corner to solve, and the meter says
//! so in the geometry's own terms rather than by a special case. A plane
//! parallel to the axis that touches a wall is no such refusal: its corner
//! keeps its azimuth (step 2 above), and no meter reads it.

use geom::SurfaceKind;
use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescription, SurfacePair};
use geom_brep::{ExtentBall, LeverBounds};
use geom_core::UnitVec3;
use geom_core::decision::Escalation;
use geom_core::k_stats::{decide, decide_reported};
use geom_core::ladder::{Answering, Climb, Rung, climb};
use geom_core::ladder::{FreeOf, Uncarried, Undecided, argmin_decided};
use geom_core::scalar_map::resting_on;
use geom_core::{
    Arc2, Band, Decide, Indeterminate, InfSpeed, Lever, Margin, MarginDiag, Point3, Real, Sign,
    SpanLocate, SupSpeed, Tol, Vec3,
};

use crate::attach::{Rechart, Redescription};
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, VertexKey};
use crate::geometry::SurfaceKey;
use crate::live::proven;
use crate::offset_restate::chart_moves;
use crate::offset_together::{ChartMove, unmoved_in_scope, unplaced_in_scope};
use crate::replace_face::{ReplaceFaceError, Unmoved};
use slotmap::SecondaryMap;

geom_core::decisions! {
    /// What an offset of a body about one axis reads: its charts'
    /// posture, its corners' solution, and the edges re-derived through
    /// them.
    pub enum OffsetAxialRead {
        /// A datum has a lever.
        DatumArm,
        /// A re-derived edge is on the surfaces it separates.
        EdgeOnSurface,
        /// Two moved planes meet in a line.
        MeetingLine,
        /// That meeting's two readings disagree.
        MeetingLineStraddle,
        /// The line is cut away by a face.
        MeetingLineCut,
        /// Which side of a boundary the line is on.
        MeetingLineSide,
        /// A face supports the line within scope.
        MeetingLineSupport,
        /// A chart's axis is along the frame's.
        Alignment,
        /// That alignment's two readings disagree.
        AlignmentStraddle,
        /// A plane holds the axis's direction.
        AxisParallel,
        /// That parallelism's two readings disagree.
        AxisParallelStraddle,
        /// A chart is asked to move.
        Request,
        /// A corner is on the axis.
        Pole,
        /// A circle's centre is on the axis.
        PoleCentre,
        /// A corner's radius agrees on both carriers.
        Radius,
        /// A corner is on its third face.
        Concurrence,
        /// A corner stands off the axis.
        AzimuthArm,
        /// A plane varies round the corner's circle.
        AzimuthAmp,
        /// A plane cuts the corner's circle.
        Azimuth,
        /// Which of two azimuths is the nearer.
        Branch,
        /// The azimuth chosen is on its plane.
        AzimuthResidual,
        /// A touching plane still holds the corner's old azimuth.
        AzimuthCarried,
        /// Two caps meet at an angle.
        CapPair,
        /// That angle's two readings disagree.
        CapPairStraddle,
        /// Two caps' line reaches the corner.
        CapLine,
        /// Three faces meet at an angle at the corner.
        Corner,
        /// That angle's two readings disagree.
        CornerStraddle,
        /// Two profiles touch at the corner.
        Tangency,
        /// Which of two roots is on the old corner's side.
        BranchSide,
        /// A seam moves radially.
        SeamRadial,
        /// A seam's circle keeps its centre.
        SeamConcentric,
        /// A seam's circle is a meridian.
        SeamMeridian,
        /// Which side of the axis a generator is on.
        GeneratorSide,
        /// A generator runs the way it ran.
        GeneratorSense,
        /// Which side of the axis a rim's start is on.
        RimSide,
        /// A rim runs the way it ran.
        RimSense,
        /// A profile reaches the axis.
        PoleStation,
        /// A carrier's centre is on the axis.
        Centre,
        /// A circle is square to the axis.
        LatitudeTilt,
        /// That squareness's two readings disagree.
        LatitudeTiltStraddle,
        /// An edge's end is at its corner.
        EdgeAgreement,
        /// A corner is on its edge's carrier.
        EdgeAnchor,
        /// A corner is at the parameter it was carried to.
        EdgeCarried,
        /// An edge's ends are a whole number of turns apart.
        EdgeTurn,
        /// An edge's window runs forward.
        EdgeWindow,
        /// An edge keeps the turn it had.
        KeepTurn,
        /// A recorded extrusion has a rise.
        ReauthorRise,
        /// An extrusion's start is where it was recorded.
        ReauthorExtrudeStart,
        /// An extrusion's end is where it was recorded.
        ReauthorExtrudeEnd,
        /// An end's plane holds the axis.
        ReauthorPlane,
        /// A revolution's end is where it was recorded.
        ReauthorEnd,
        /// A revolution's end moved by some angle.
        ReauthorAzimuth,
        /// Which side of the axis a point is on.
        Side,
    }
}

/// The revolution axis every accepted surface shares, and the region
/// the scope occupies ([`ScopeRegion`]): each verdict about a direction
/// levers at that region's reach from the point its datum is read at,
/// so a verdict about alignment is a statement about the geometry being
/// judged.
#[derive(Clone)]
struct Frame<T: Real> {
    /// The axis, its `dir` unit.
    axis: geom::Line<T>,
    /// The scope's region, read from either side at any pivot.
    region: ScopeRegion<T>,
}

/// **The region the scope occupies**, held as its two reads: the hull
/// of its faces' covers ([`crate::cover::face_cover`]), which holds what
/// bulges past the boundary, and its vertices, each a point of it. Its
/// reach from a pivot ([`Self::reach_from`]) is bounded from above by
/// the hull and from below by the vertices; a verdict takes the bound
/// its action needs (`geom-core`'s README, "Levers and extents": a definite
/// sign from below, a Zero acted on from above, every sign both).
#[derive(Clone)]
struct ScopeRegion<T: Real> {
    /// The hull of the scope's faces' covers; `None` where a face has
    /// none, whose reach from above reads poison and escalates every
    /// margin levered at it.
    cover: Option<geom::cover::Cover<T>>,
    /// The scope's vertices.
    vertices: Vec<Point3<T>>,
}

impl<T: Real> ScopeRegion<T> {
    /// How far the region reaches from `pivot`, bounded from both sides.
    /// A scope with no vertex has no bound from below, and reads poison
    /// there.
    fn reach_from(&self, pivot: Point3<T>) -> LeverBounds<T> {
        let poison = || ExtentBall::of_cover_from(None, pivot).lever_from(pivot);
        LeverBounds::Between {
            below: self
                .vertices
                .iter()
                .map(|&v| ExtentBall::point(v).lever_from(pivot))
                .reduce(Lever::max)
                .unwrap_or_else(poison),
            above: ExtentBall::of_cover_from(self.cover.as_ref(), pivot).lever_from(pivot),
        }
    }
}

impl<T: Real> Frame<T> {
    /// `p`'s station along the axis.
    fn station(&self, p: Point3<T>) -> T {
        self.axis.param(p)
    }

    /// `p`'s radial offset vector from the axis.
    fn radial(&self, p: Point3<T>) -> Vec3<T> {
        self.axis.offset(p)
    }

    /// `p` rebuilt from axial coordinates and an azimuth direction.
    fn place(&self, rho: T, h: T, e: Vec3<T>) -> Point3<T> {
        self.axis.at(h) + e * rho
    }
}

/// One moved chart, resolved once and read many times.
struct MovedChart<T: Real> {
    old_key: SurfaceKey,
    old: Surface<T>,
    /// The surface after [`geom_brep::offset_surface`].
    new: Surface<T>,
    /// The signed offset along the chart's stored normal — the
    /// caller's number.
    distance: T,
    /// The chart's constraint on a corner, in axial terms.
    constraint: Constraint<T>,
    /// The rigid displacement the chart underwent, when its offset IS a
    /// rigid translation — `None` when it is not.
    rigid: Option<Vec3<T>>,
}

/// A moved chart's constraint on a corner, in the axial frame.
///
/// The first five are PROFILE constraints — curves in the `(ρ, h)`
/// half-plane. The last is not: a plane parallel to the axis says
/// nothing about `(ρ, h)` and everything about the azimuth.
#[derive(Clone, Copy)]
enum Constraint<T: Real> {
    /// A plane normal to the axis, at station `h`.
    Station(T),
    /// A cylinder of radius `r`.
    Wall(T),
    /// A cone: `ρ·cos α = side·(h − h_apex)·sin α`.
    Generator { h_apex: T, sin_a: T, cos_a: T },
    /// A sphere centred on the axis at station `h_c`.
    Ball { h_c: T, r: T },
    /// A torus coaxial with the body: its meridian is the circle of
    /// radius `minor` centred `(major, h_c)` in the `(ρ, h)`
    /// half-plane. `major` is the only profile centre here that is not
    /// on the axis, and `major > minor > 0` is the standing
    /// construction invariant, netted upstream — no arm here re-decides
    /// it.
    Torus { major: T, h_c: T, minor: T },
    /// A plane PARALLEL to the axis, `m̂·x = c` with `m̂ ⊥ â`: through
    /// the axis (a partial revolve's meridian cap at rest) or standing
    /// beside it (that cap offset, a box's side, a shaft's flat). The
    /// stand-off is data — every corner and carrier arm reads `c`.
    AxisParallel { m: Vec3<T>, c: T },
}

/// A profile constraint as a line `n̂·(ρ, h) = c`, or a circle centred
/// `(ρ_c, h_c)` of radius `r`.
///
/// **The circle's centre carries a ρ, and every arithmetic site here
/// reads it.** A sphere's meridian is centred ON the axis and a torus's
/// is not — that one number is the whole difference between the two
/// kinds in this half-plane, so it lives in the datum rather than in a
/// fork per kind.
#[derive(Clone, Copy)]
enum Profile<T: Real> {
    Line { n: (T, T), c: T },
    Circle { rho_c: T, h_c: T, r: T },
}

impl<T: Real> Profile<T> {
    /// The signed residual of `(ρ, h)` against this curve, in meters: a
    /// projection onto a UNIT 2-D direction, or a Euclidean norm minus
    /// a radius. Both are lengths without a lever.
    fn residual(&self, rho: T, h: T) -> T {
        match *self {
            Self::Line { n, c } => n.0 * rho + n.1 * h - c,
            Self::Circle { rho_c, h_c, r } => Vec3::new(rho - rho_c, h - h_c, T::zero()).norm() - r,
        }
    }
}

impl<T: Decide> Profile<T> {
    /// The image of `(ρ, h)` under this curve's OWN offset — the point
    /// of the MOVED curve the old point's normal reaches: the
    /// perpendicular foot on a line, the concentric point on a circle.
    ///
    /// This is what a corner does when every surface meeting it is one
    /// surface of revolution, and it is ONE arithmetic whichever arm
    /// asks — a seam corner with nothing else at it, or a rim corner
    /// whose one moved cap fixes only the azimuth. `None` is a point
    /// standing at a circle's own centre, which fixes no direction to
    /// move along: decided here, named by the caller in its corner's
    /// own words.
    ///
    /// A point `δ` OFF its own profile is SNAPPED: its image lies on
    /// the moved curve exactly, `δ` from where the true surface point's
    /// image would be, never amplified — so a concurrence meter on the
    /// answer reads zero whatever `δ` was, and it is the edge layer
    /// (the endpoint and midpoint meters) that sees a corner that does
    /// not fit its edges.
    fn image_of(&self, rho: T, h: T, band: Band) -> Result<Option<(T, T)>, Indeterminate> {
        match *self {
            Self::Line { n, c } => {
                let gap = n.0 * rho + n.1 * h - c;
                Ok(Some((rho - gap * n.0, h - gap * n.1)))
            }
            Self::Circle { rho_c, h_c, r } => {
                let v = Vec3::new(rho - rho_c, h - h_c, T::zero());
                let len = v.norm();
                Ok(
                    match decide(OffsetAxialRead::DatumArm, Margin::of(len), band)
                        .map_err(Escalation::erased)?
                    {
                        Sign::Positive => Some((rho_c + v.x / len * r, h_c + v.y / len * r)),
                        Sign::Zero | Sign::Negative => None,
                    },
                )
            }
        }
    }
}

// ---------------------------------------------------------------------
// The door
// ---------------------------------------------------------------------

/// **Offset every chart of an axial `body` at once** (module docs).
///
/// `moves` names each chart and its signed distance along the chart's
/// stored normal. Every face of every SOLID the moves touch
/// must appear exactly once across them, and no solid may be touched in
/// part; a solid the moves do not name is not offset and its geometry
/// is not written.
///
/// **What it READS is not as tight as what it writes**, and the whole
/// account — which reads are scope-sized and which still read the whole
/// body — is [`crate::offset_together::Scope`]'s, stated
/// there once for both doors.
///
/// The door **ends with the join** (`docs/DESIGN.md`, maximal edges):
/// the moved body is joined on the clone before it is adopted, and the
/// joins are returned ([`crate::replace_face::OffsetOutcome`]).
///
/// # Errors
///
/// [`ReplaceFaceError`], the body untouched on every one: the whole
/// plan is decided before anything is written, and the writes go to a
/// clone that replaces `body` only on success.
// pcurve-posture: Transfers — the axial spelling of `offset_planes_together`, on the same terms
// tier1: survives — a pipeline of asserting operators: runs `offset_charts_together_staged`, whose
// asserting door works on a staging clone that `join_edges` finishes before it is adopted
pub fn offset_charts_together<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    moves: &[ChartMove<T>],
    band: Band,
    tol: Tol,
) -> Result<crate::replace_face::OffsetOutcome, ReplaceFaceError<T>> {
    let source = crate::SourceGeometry::of(body);
    let joins = offset_charts_together_staged(body, moves, band, tol, true)?;
    Ok(crate::replace_face::OffsetOutcome::of(
        source,
        crate::replace_face::StagedMove::asking_nothing_of_the_factor(joins),
    ))
}

/// [`offset_charts_together`], ending with the join where `join` is set. Unset, the
/// result is construction state a later step must join: the shell's
/// cavity, whose naming rows are keyed by the moved body's cells.
pub(crate) fn offset_charts_together_staged<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    moves: &[ChartMove<T>],
    band: Band,
    tol: Tol,
    join: bool,
) -> Result<Vec<crate::boolean::EdgeJoin>, ReplaceFaceError<T>> {
    // ---- Decide: the chart moves are well formed. ----
    let seen = crate::offset_together::well_formed(body, moves)?;
    let scope = crate::offset_together::scope_of_moves(body, moves)?;
    crate::offset_together::covers_its_solids(body, &scope, &seen)?;

    // ---- Decide: the axis, and every chart against it. ----
    //
    // The axis is the SCOPE's, not the body's: a box standing beside a
    // vessel has no axis of its own, and reading the seed or the
    // extent off it would answer a question about the vessel with the
    // box's geometry.
    let frame = axial_frame(body, &scope, band)?;
    let mut charts: Vec<(FaceKey, MovedChart<T>)> = Vec::new();
    for m in moves {
        // **The cone's mirror nappe is a CONSUMER obligation, and this
        // is where this door discharges it.**
        // [`geom_brep::ConeOffset`]'s action is the pushforward along
        // the continuous extension of the OPENING nappe's normal field
        // — `n₊` does not flip across the apex — so a mirror-nappe
        // face's surface moves `−d` along its OWN chart normal. A
        // `ChartMove`'s distance is along that chart normal, so below
        // the apex it and `n₊` are opposite and the caller's number is
        // turned over before it reaches the mint.
        // Measured on the cone frustum: unturned, the cavity comes back
        // LARGER than its operand (0.001058 against 0.000895) — a
        // shrink that grew.
        //
        // The nappe is a fact only the face has, decided at its one
        // home; the MOVE names a chart, so every face of it is decided
        // and the answers are agreed before one number is turned for
        // all of them. Only a cone is asked: every other chart has one
        // sheet whose own normal IS the mint's stored field, so the
        // turn is the identity and a corner walk would answer a
        // question the surface already settles.
        let first = *m.faces.first().ok_or(ReplaceFaceError::EmptyGroup)?;
        let first_data = body.proven_face(first);
        let d = match first_data.surface() {
            Ok(Surface::Cone { .. }) => {
                crate::offset_nappe::group_nappe(body, &m.faces, band)?.turn(m.distance)
            }
            _ => m.distance,
        };
        for &face in &m.faces {
            let data = body
                .face(face)
                .ok_or(ReplaceFaceError::StaleFace { face })?;
            let old = data
                .surface()
                .map_err(|_| ReplaceFaceError::PendingSurface { face })?
                .clone();
            let new = geom_brep::offset_surface(&old, d, band)
                .map_err(|error| ReplaceFaceError::Offset { face, error })?;
            let constraint = classify(face, &new, &frame, band)?;
            charts.push((
                face,
                MovedChart {
                    old_key: data.record().surface,
                    rigid: rigid_shift(&old, &new),
                    old,
                    new,
                    distance: m.distance,
                    constraint,
                },
            ));
        }
    }
    // `well_formed` refused a face named twice, so each face has one row.
    let chart_row: SecondaryMap<FaceKey, usize> = charts
        .iter()
        .enumerate()
        .map(|(i, (face, _))| (*face, i))
        .collect();
    let chart_of = |face: FaceKey| chart_row.get(face).map(|&i| &charts[i].1);
    meeting_lines_hold(body, &scope, &charts, &frame, band)?;

    // ---- Decide: every moved cone/cap edge's section reads. ----
    let mut cone_sections: std::collections::BTreeMap<EdgeKey, ConeCapSection<T>> =
        std::collections::BTreeMap::new();
    //
    // A cone wall's section with a plane parallel to the axis is a
    // generator pair where the plane holds the moved apex, and a
    // hyperbola where it stands off it. Read here, before any corner is
    // solved, so a section the pose leaves undecided refuses first.
    for view in body.edge_views() {
        let (edge, edge_data) = (view.key(), view.record());
        if !scope.holds_edge(edge) {
            continue;
        }
        let (fa, fb) = crate::readback::edge_sides_of(body, edge, edge_data).faces();
        let (ca, cb) = (
            chart_of(fa).unwrap_or_else(|| unmoved_in_scope(fa)),
            chart_of(fb).unwrap_or_else(|| unmoved_in_scope(fb)),
        );
        let Some((cone, cap)) = cone_and_cap(ca, cb) else {
            continue;
        };
        if !chart_moves(ca.distance, band)? && !chart_moves(cb.distance, band)? {
            continue;
        }
        // The edge stage refuses a moved edge with no carrier in these
        // words too; it is refused here so that it never reaches a solve.
        if view.certified().is_none() {
            return Err(ReplaceFaceError::CarrierLaneUnsupported {
                edge,
                what: "it has no curve to move",
            });
        }
        // cover-reader: two-sided — the old edge's cover is the region the moved pair's pose is read over (Reach::Region), which pivots and levers the C5 arms' angular margins, read on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner, a shorter one serves a pose the edge reads in band; no cover refuses the edge typed
        let region =
            crate::replace_face::region_reach(edge, crate::cover::edge_cover_linked(body, view))?;
        let section = cone_cap_section(edge, cone, cap, &region, band)?;
        cone_sections.insert(edge, section);
    }

    // ---- Decide: every corner, before anything is written. ----
    //
    // A corner whose charts the moves leave in place keeps its point;
    // the moved corners on one point are solved once, over every chart
    // meeting any of them, and move together, or part per solid where
    // two solids' corners no longer meet (the planar door's rule,
    // `offset_planes_together`).
    let mut at_vertex = Vec::new();
    for (vertex, _) in body.vertices() {
        if !scope.holds_vertex(vertex) {
            continue;
        }
        let mut at: Vec<&MovedChart<T>> = Vec::new();
        for face in body.faces_of_vertex_linked(vertex) {
            let c = chart_of(face).unwrap_or_else(|| unmoved_in_scope(face));
            if !at.iter().any(|q| q.old_key == c.old_key) {
                at.push(c);
            }
        }
        let here = body.point_of(vertex, proven(&body.vertices, vertex, EntityId::Vertex));
        at_vertex.push((vertex, here, at));
    }
    let mut position: Vec<(VertexKey, Point3<T>)> = Vec::new();
    let mut asked: Vec<VertexKey> = Vec::new();
    for (vertex, here, at) in &at_vertex {
        if asked_to_move(at, band)? {
            asked.push(*vertex);
        } else {
            position.push((*vertex, *here));
        }
    }
    let corner_row: SecondaryMap<VertexKey, usize> = at_vertex
        .iter()
        .enumerate()
        .map(|(i, (v, ..))| (*v, i))
        .collect();
    let solve = |group: &[VertexKey]| {
        let mut at: Vec<&MovedChart<T>> = Vec::new();
        let mut arms: Vec<LeverBounds<T>> = Vec::new();
        let mut touching: Vec<SurfacePair> = Vec::new();
        let mut here = None;
        // The group's corners in vertex-arena order, as `at_vertex` holds them.
        let mut rows: Vec<usize> = group
            .iter()
            .filter_map(|&v| corner_row.get(v).copied())
            .collect();
        rows.sort_unstable();
        rows.dedup();
        for (vertex, at_here, charts) in rows.into_iter().map(|i| &at_vertex[i]) {
            for c in charts {
                if !at.iter().any(|q| q.old_key == c.old_key) {
                    at.push(c);
                }
            }
            arms.extend(corner_arms(body, *vertex)?);
            touching.extend(tangent_pairs(body, *vertex));
            here.get_or_insert(*at_here);
        }
        let here = here.unwrap_or_else(|| {
            unreachable!("a group `group_by_point` answers holds the vertex it was asked about")
        });
        solve_corner(group[0], here, &at, (&arms, &touching), &frame, band)
    };
    let mut moved: Vec<(Vec<VertexKey>, Point3<T>)> = Vec::new();
    let mut work = crate::replace_face::group_by_point(body, asked.clone());
    work.reverse();
    while let Some(group) = work.pop() {
        let point = match solve(&group) {
            Ok(point) => point,
            // Only a corner the charts definitely leave without a point
            // parts (an all-planar corner refuses through the planar
            // solve); an escalated joint solve is undecided, not
            // refused, and propagates. Unpinned here: this door takes no
            // all-planar body, and no test builds a corner kiss of charts
            // it takes; `offset_a_corner_kiss` pins the other two doors.
            Err(
                refused @ (ReplaceFaceError::TogetherAxialCorner { .. }
                | ReplaceFaceError::TogetherCorner { .. }),
            ) => {
                let parts = crate::replace_face::split_by_solid(body, &group);
                if parts.len() < 2 {
                    return Err(refused);
                }
                work.extend(parts.into_iter().rev());
                continue;
            }
            Err(other) => return Err(other),
        };
        position.extend(group.iter().map(|&v| (v, point)));
        moved.push((group, point));
    }
    let mut placed: SecondaryMap<VertexKey, Point3<T>> = SecondaryMap::new();
    for &(v, p) in &position {
        if let Some(entry) = placed.entry(v) {
            entry.or_insert(p);
        }
    }
    let point_at = |v: VertexKey| placed.get(v).copied();
    let asked_at: SecondaryMap<VertexKey, ()> = asked.iter().map(|&v| (v, ())).collect();

    // ---- Decide: every edge's carrier and description. ----
    let mut specs: Vec<(EdgeKey, Redescription<T>)> = Vec::new();
    let mut conic_arcs: Vec<(EdgeKey, geom_brep::OpenConic)> = Vec::new();
    for view in body.edge_views() {
        let (edge, edge_data) = (view.key(), view.record());
        if !scope.holds_edge(edge) {
            continue;
        }
        let (fa, fb) = crate::readback::edge_sides_of(body, edge, edge_data).faces();
        let (ca, cb) = (
            chart_of(fa).unwrap_or_else(|| unmoved_in_scope(fa)),
            chart_of(fb).unwrap_or_else(|| unmoved_in_scope(fb)),
        );
        let (start, end) = crate::query::edge_ends(body, edge);
        let (p_start, p_end) = (
            point_at(start).unwrap_or_else(|| unplaced_in_scope(start)),
            point_at(end).unwrap_or_else(|| unplaced_in_scope(end)),
        );
        let old_point =
            |v: VertexKey| body.point_of(v, proven(&body.vertices, v, EntityId::Vertex));
        let (q_start, q_end) = (old_point(start), old_point(end));
        let Some(curve) = view.certified() else {
            return Err(ReplaceFaceError::CarrierLaneUnsupported {
                edge,
                what: "it has no curve to move",
            });
        };
        let old_carrier = curve.carrier().clone();
        let (t0_old, t1_old) = curve.params();
        let description = curve.description().clone();
        let authority = curve.authority();

        // **An edge whose two charts do not move keeps its carrier**:
        // both surfaces it separates are where they were, so their
        // section is too, and only its window is re-read (an end can
        // still slide along it, turned by a moved neighbour).
        let held = !chart_moves(ca.distance, band)? && !chart_moves(cb.distance, band)?;
        let carrier = if held {
            old_carrier.clone()
        } else {
            mint_carrier(
                edge,
                &old_carrier,
                (t0_old, t1_old),
                (p_start, p_end),
                (ca, cb),
                cone_sections.get(&edge),
                &frame,
                band,
            )?
        };

        // Both endpoints are READ onto the new carrier and metered. Two
        // corner solves agreeing about the edge between them is the
        // claim this door makes about every edge, and it is checked.
        //
        // A hyperbola's arc was minted between the moved corners, so its
        // own domain's ends are the ends, each metered against its
        // moved corner.
        let arc_ends = match (&carrier, cone_and_cap(ca, cb)) {
            (Curve3::Nurbs(net), Some(_)) if !held => Some(net.knot_values().domain()),
            _ => None,
        };
        // Nothing moved under this end: its parameter stands.
        let end_stands = |v: VertexKey| held && !asked_at.contains_key(v);
        let read = |t_old: T, v: VertexKey, q: Point3<T>, p: Point3<T>| {
            if end_stands(v) {
                Ok(t_old)
            } else {
                param_on(&carrier, t_old, q, p, edge, band)
            }
        };
        if arc_ends.is_some()
            && let Some(ConeCapSection::Conic(section)) = cone_sections.get(&edge)
        {
            conic_arcs.push((edge, section.conic()));
        }
        // REVIEW PROBE 31: an arc minted between its moved corners always runs
        // forward; its chord against the old one's says whether they passed.
        if arc_ends.is_some()
            && crate::replace_face::review_mutant() == 31
            && !matches!(
                decide(
                    OffsetAxialRead::EdgeWindow,
                    Margin::of((p_end - p_start).dot((q_end - q_start).normalize())),
                    band
                ),
                Ok(Sign::Positive)
            )
        {
            let used_up = crate::replace_face::used_up(body, edge, point_at, band);
            return Err(ReplaceFaceError::MovedCornersPass { edge, used_up });
        }
        let (t0, t1) = match arc_ends {
            Some((lo, hi)) => (
                end_agrees(&carrier, lo, p_start, edge, band)?,
                end_agrees(&carrier, hi, p_end, edge, band)?,
            ),
            None => (
                read(t0_old, start, q_start, p_start)?,
                read(t1_old, end, q_end, p_end)?,
            ),
        };
        let t1 =
            forward_window(&carrier, (t0_old, t1_old), t0, t1, edge, band).map_err(|refused| {
                match refused {
                    ReplaceFaceError::MovedCornersPass { edge, .. }
                        if crate::replace_face::review_mutant() == 20 =>
                    {
                        ReplaceFaceError::TogetherAxialEdge {
                            edge,
                            what: "an edge whose moved ends read as one point of its curve, or in reverse, so it \
                                   has no forward span left",
                        }
                    }
                    ReplaceFaceError::MovedCornersPass { edge, .. }
                        if crate::replace_face::review_mutant() == 6 =>
                    {
                        ReplaceFaceError::MovedCornersPass { edge, used_up: None }
                    }
                    ReplaceFaceError::MovedCornersPass { edge, .. } => {
                        let used_up = crate::replace_face::used_up(body, edge, point_at, band);
                        ReplaceFaceError::MovedCornersPass { edge, used_up }
                    }
                    other => other,
                }
            })?;

        // The carrier is VERIFIED onto both moved surfaces at its own
        // midpoint: a re-derived edge's claim is that it lies on the two
        // surfaces it separates.
        let mid = carrier.mid_point(t0, t1);
        for c in [ca, cb] {
            let gap = surface_residual(&c.new, mid, &frame);
            match decide(OffsetAxialRead::EdgeOnSurface, Margin::of(gap), band) {
                Ok(Sign::Zero) => {}
                Ok(_) => return Err(ReplaceFaceError::TogetherEdgeDisagreement { edge, gap }),
                Err(source) => {
                    return Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    });
                }
            }
        }

        // Every image this door does not restate on a held
        // neighbour SLIDES within its own chart: the door
        // re-solves both endpoints against every surface meeting
        // them, so an edge shortens and moves along its chart,
        // and a constant shift of the old image describes none of
        // that (measured: it refuses `ChartResidual` on the cone
        // frustum's anti-seam). A declaration is RE-AUTHORED in
        // its own sketch plane ([`reauthor`]): the offset moves
        // the profile within the meridian plane and leaves the
        // placement alone, which covers a translated chart and a
        // reshaped one alike.
        let description = crate::offset_restate::restate(
            description,
            authority,
            [
                (ca.old_key, chart_moves(ca.distance, band)?),
                (cb.old_key, chart_moves(cb.distance, band)?),
            ],
            true,
            (&carrier, t0, t1),
            |mc| reauthor(mc, &carrier, (p_start, p_end), edge, band),
            |declared| {
                crate::offset_restate::re_ask_on_pair(
                    edge,
                    [(ca.old_key, &ca.new), (cb.old_key, &cb.new)],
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
                    declared,
                    band,
                )
            },
            || {
                crate::offset_restate::re_ask_chart(
                    edge,
                    [(ca.old_key, &ca.new), (cb.old_key, &cb.new)],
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
                )
            },
        )?;
        // Both ends standing, the edge is where it was, on the
        // parameters it had.
        let listed = if end_stands(start) && end_stands(end) {
            Redescription::KeepsCurve(description)
        } else {
            Redescription::TakesCurve(EdgeCurveSpec {
                description,
                carrier,
                param_start: t0,
                param_end: t1,
            })
        };
        specs.push((edge, listed));
    }

    // ---- Mutation, on a clone (every decision is done). ----
    //
    // Under a surgery scope for the whole of it: the setters below are
    // this door's operator sequence, and the tier-2 gate the clone is
    // adopted on is the door's own whole-body check.
    let mut staged = body.clone();
    let mut work = staged.begin_surgery();
    let mut charts: Vec<Rechart<T>> = Vec::new();
    for m in moves {
        let Some(&first) = m.faces.first() else {
            return Err(ReplaceFaceError::EmptyGroup);
        };
        let c = chart_of(first).unwrap_or_else(|| unmoved_in_scope(first));
        // **A chart asked to move nothing keeps its chart.** Re-minting
        // it would put a fresh key in the arena describing the same
        // surface — which is not a no-op to anything reading keys, and
        // this door is called with a mixed set (`shell` holds a face it
        // opens still while the others move).
        if !chart_moves(c.distance, band)? {
            continue;
        }
        charts.push(crate::replace_face::offset_rechart(
            &work,
            crate::SurfaceSlot::of(crate::replace_face::exact_offset(first, c.new.clone())?),
            &m.faces,
        )?);
    }
    crate::replace_face::move_points_then_rechart(&mut work, &moved, charts, &specs, tol)
        .map_err(|error| uncertified_arc(error, &conic_arcs))?;
    // Tiers 1 and 2 over the WHOLE clone, in one walk (`Scope`'s docs
    // carry the account of what stays linear in the body).
    work.close_gated("offset_charts_together")
        .map_err(|errors| ReplaceFaceError::ResultNotClosed { errors })?;
    let joins =
        crate::replace_face::staged_join(&mut staged, join, tol, &|v| scope.holds_vertex(v))?;
    body.adopt(staged);
    Ok(joins)
}

/// **No moved planes' meeting line changes its region against a curved
/// wall.** Two planes parallel to the axis that share no edge meet in a
/// line parallel to it that is no edge's image, so no corner or edge
/// solve reads it; yet where the offset carries that line across a
/// coaxial cylinder, sphere or torus — the fat klein elbow's two moved
/// caps meeting inside its grown tube — the true offset gains an edge
/// along it and a second region on each plane, and a body built with
/// the operand's topology is a strict subset of it. So each such line is
/// read against each wall, in the operand and moved, and an offset that
/// moves it into another region refuses typed
/// ([`ReplaceFaceError::TogetherAxialMeetingLine`]).
///
/// **A wall's regions.** The line meets a surface of revolution at
/// `ρ = ρ_L` whatever its azimuth, so where it stands against a wall is
/// a profile fact: which interval of `ρ` between the wall's BOUNDARY
/// RADII — the radii at which a line parallel to the axis touches the
/// surface — holds `ρ_L`. A cylinder or a sphere centred on the axis has
/// one, its radius (inside or outside); a torus has two, `R − r` and
/// `R + r` (its hole, its tube, beyond it), so a line that crosses the
/// whole tube in one offset changes region though it misses the tube in
/// both poses. A cone has none: every line parallel to the axis crosses
/// it. "The same side in both poses" is the same count of boundary radii
/// below `ρ_L`, each decided as the length `ρ_L − ρ_b`; one in band in
/// either pose refuses too. The read is the wall's whole surface rather
/// than its face, which is the offset's own reading: the moved charts
/// are the extended surfaces the result is cut from.
///
/// **A line a third plane cuts away is skipped**, where that is proven:
/// the third plane parallel to the axis SUPPORTS the operand
/// ([`supports_scope`]), and the moved line stands definitely outside
/// its moved material side. A plane that does not support the operand —
/// a face of a notch in a non-convex section — proves nothing, since
/// material can stand past its plane beyond its face; such a line is
/// read. A plane's support is read when a pair first asks for it.
///
/// What it cannot see: a cone wall, a meeting locus with a plane normal
/// to the axis or with a curved wall in it, a cut that differs between
/// the poses, and the station planes' slab (a crossing outside it still
/// refuses).
fn meeting_lines_hold<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    scope: &crate::offset_together::Scope,
    charts: &[(FaceKey, MovedChart<T>)],
    frame: &Frame<T>,
    band: Band,
) -> Result<(), ReplaceFaceError<T>> {
    // One row per chart: a face of it, the chart, its operand
    // constraint, and whether it moves.
    let mut seen: SecondaryMap<SurfaceKey, ()> = SecondaryMap::new();
    let mut rows: Vec<(FaceKey, &MovedChart<T>, Constraint<T>, bool)> = Vec::new();
    for (face, c) in charts {
        if seen.insert(c.old_key, ()).is_none() {
            let old = classify(*face, &c.old, frame, band)?;
            rows.push((*face, c, old, chart_moves(c.distance, band)?));
        }
    }
    // Two charts sharing an edge meet along it, and the edge stage
    // re-derives that line.
    let mut adjacent: std::collections::BTreeSet<(SurfaceKey, SurfaceKey)> =
        std::collections::BTreeSet::new();
    for view in body.edge_views() {
        if !scope.holds_edge(view.key()) {
            continue;
        }
        let (fa, fb) = crate::readback::edge_sides_of(body, view.key(), view.record()).faces();
        let (ka, kb) = (
            body.proven_face(fa).record().surface,
            body.proven_face(fb).record().surface,
        );
        adjacent.insert((ka.min(kb), ka.max(kb)));
    }
    // The planes parallel to the axis: each with its operand and moved
    // `(m̂, c)`, whether it moves, and its material side (`+1` where its
    // stored normal points out of the material).
    let mut caps = Vec::new();
    for &(face, c, old, moves) in &rows {
        let (Constraint::AxisParallel { m: m0, c: c0 }, Constraint::AxisParallel { m, c: cn }) =
            (old, c.constraint)
        else {
            continue;
        };
        let out = body.proven_face(face).record().sense.signed(T::one());
        caps.push((face, c, (m0, c0), (m, cn), moves, out));
    }
    // Each plane's support, read where a pair's cut first asks for it,
    // with its decision's recording; and the planes the pair being read
    // asked of.
    let mut support: Vec<Option<(bool, geom_core::k_stats::Detached)>> =
        caps.iter().map(|_| None).collect();
    let mut asked: Vec<usize> = Vec::new();
    let outcome = meeting_pairs(
        body,
        (scope, &rows, &caps),
        &adjacent,
        frame,
        band,
        (&mut support, &mut asked),
    );
    // **Where a support's escalation stays on the log.** An undecided
    // support reads as no support, so its line is read. Where the pair
    // that asked then refuses or escalates, a finer band could have
    // proven the cut and skipped the line: the outcome may rest on the
    // escalation, which stays. Where the stage holds, proving more
    // supports only skips more lines, and a skipped line refuses
    // nothing, so no outcome rests on it and it is spliced superseded.
    for (k, read) in support.into_iter().enumerate() {
        if let Some((_, log)) = read {
            if outcome.is_err() && asked.contains(&k) {
                geom_core::k_stats::splice(log);
            } else {
                geom_core::k_stats::splice_superseded(log);
            }
        }
    }
    outcome
}

/// One axis-parallel plane of [`meeting_lines_hold`]: a face of it, its
/// chart, its operand and moved `(m̂, c)`, whether it moves, and its
/// material side.
type Cap<'c, T> = (
    FaceKey,
    &'c MovedChart<T>,
    (Vec3<T>, T),
    (Vec3<T>, T),
    bool,
    T,
);

/// [`meeting_lines_hold`]'s walk over the pairs of `caps`, reading each
/// plane's support into `support` when a pair's cut first asks for it,
/// and the planes the pair last read asked of into `asked`.
#[allow(clippy::type_complexity)] // the stage's own rows, read once
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a cutter's support, read once per cap and cached for every pair that asks: the run is not the pair's, so it is dropped"
)]
fn meeting_pairs<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (scope, rows, caps): (
        &crate::offset_together::Scope,
        &[(FaceKey, &MovedChart<T>, Constraint<T>, bool)],
        &[Cap<'_, T>],
    ),
    adjacent: &std::collections::BTreeSet<(SurfaceKey, SurfaceKey)>,
    frame: &Frame<T>,
    band: Band,
    (support, asked): (
        &mut [Option<(bool, geom_core::k_stats::Detached)>],
        &mut Vec<usize>,
    ),
) -> Result<(), ReplaceFaceError<T>> {
    for (i, &(face_a, a, old_a, new_a, moves_a, _)) in caps.iter().enumerate() {
        for &(face_b, b, old_b, new_b, moves_b, _) in &caps[i + 1..] {
            asked.clear();
            if adjacent.contains(&(a.old_key.min(b.old_key), a.old_key.max(b.old_key))) {
                continue;
            }
            // An offset moves a plane parallel to itself, so one reading
            // of the pair serves both poses. Parallel over the scope's
            // reach, the pair meets in no line inside it.
            let pair = CapPair::of(old_a.0, old_b.0, frame);
            match crate::validate::decide_levered(
                (
                    OffsetAxialRead::MeetingLine,
                    OffsetAxialRead::MeetingLineStraddle,
                ),
                pair.sine.abs(),
                frame.region.reach_from(frame.axis.origin),
                band,
            ) {
                Ok(Sign::Positive) => {}
                Ok(_) => continue,
                Err(source) => {
                    return Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    });
                }
            }
            let foot_old = pair.foot((old_a.1, old_b.1), frame);
            let foot_new = pair.foot((new_a.1, new_b.1), frame);
            let rho_of = |(alpha, beta): (T, T)| Vec3::new(alpha, beta, T::zero()).norm();
            let (rho_old, rho_new) = (rho_of(foot_old), rho_of(foot_new));
            let on_line = frame.axis.origin + pair.e1 * foot_new.0 + pair.e2 * foot_new.1;
            let mut cutters = Vec::new();
            for (k, &(_, chart, (m0, c0), plane, _, out)) in caps.iter().enumerate() {
                if chart.old_key == a.old_key || chart.old_key == b.old_key {
                    continue;
                }
                asked.push(k);
                let (supports, _) = support[k].get_or_insert_with(|| {
                    geom_core::k_stats::detached(|| {
                        supports_scope(body, scope.faces_in_scope(), (m0 * out, c0 * out), band)
                    })
                });
                if *supports {
                    cutters.push((plane, out));
                }
            }
            if cut_away(on_line, cutters, band)? {
                continue;
            }
            for &(wall, w, old_w, moves_w) in rows {
                let (Some(before), Some(after)) = (Reach::of(old_w), Reach::of(w.constraint))
                else {
                    continue;
                };
                if !(moves_a || moves_b || moves_w) {
                    continue;
                }
                let crossed = match (before.region(rho_old, band)?, after.region(rho_new, band)?) {
                    (Ok(was), Ok(now)) if was == now => continue,
                    // The boundary nearest the moved line on the side it
                    // came from.
                    (Ok(was), Ok(now)) if was < now => now - 1,
                    (Ok(_), Ok(now)) => now,
                    (_, Err(grazed)) | (Err(grazed), Ok(_)) => grazed,
                };
                return Err(ReplaceFaceError::TogetherAxialMeetingLine {
                    caps: [face_a, face_b],
                    wall,
                    clearance: after.past(rho_new, crossed),
                });
            }
        }
    }
    Ok(())
}

/// Whether `point` stands definitely outside the material side of one of
/// `planes`, each `(m̂, c)` with `+1` where `m̂` points out of the
/// material.
fn cut_away<T: Decide>(
    point: Point3<T>,
    planes: impl IntoIterator<Item = ((Vec3<T>, T), T)>,
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    for ((m, c), out) in planes {
        let past = (m.dot(vec_of(point)) - c) * out;
        match decide(OffsetAxialRead::MeetingLineCut, Margin::of(past), band) {
            Ok(Sign::Positive) => return Ok(true),
            Ok(_) => {}
            Err(source) => {
                return Err(ReplaceFaceError::Escalated {
                    source: source.erased(),
                });
            }
        }
    }
    Ok(false)
}

/// A coaxial wall's profile as a line parallel to the axis reads it,
/// at `ρ = ρ_L` whatever its station: a cylinder's line `ρ = r`, or a
/// sphere's or torus's circle centred `ρ_c` off the axis (`0` for a
/// sphere) of radius `r`.
#[derive(Clone, Copy)]
enum Reach<T: Real> {
    Radius(T),
    Circle { rho_c: T, r: T },
}

impl<T: Decide> Reach<T> {
    /// The wall's reach, for a kind that has one: a cone has none, every
    /// line parallel to the axis crossing it.
    fn of(wall: Constraint<T>) -> Option<Self> {
        match wall {
            Constraint::Wall(r) => Some(Self::Radius(r)),
            Constraint::Ball { r, .. } => Some(Self::Circle {
                rho_c: T::zero(),
                r,
            }),
            Constraint::Torus { major, minor, .. } => Some(Self::Circle {
                rho_c: major,
                r: minor,
            }),
            _ => None,
        }
    }

    /// The line at `rho`'s REGION, counted out from the axis across the
    /// wall's boundaries — the radii where a line parallel to the axis
    /// touches it: inside a cylinder `0` and outside `1`; a circle's
    /// hole `0` (nearer the axis than its centre, off it), its disc `1`,
    /// beyond it `2`. `Err(b)` names boundary `b` (a circle's `0` the
    /// inner, `1` the outer) where the line reads in band against it.
    fn region(self, rho: T, band: Band) -> Result<Result<usize, usize>, ReplaceFaceError<T>> {
        let side = |x: T| {
            decide(OffsetAxialRead::MeetingLineSide, Margin::of(x), band).map_err(|source| {
                ReplaceFaceError::Escalated {
                    source: source.erased(),
                }
            })
        };
        Ok(match self {
            Self::Radius(r) => match side(rho - r)? {
                Sign::Negative => Ok(0),
                Sign::Positive => Ok(1),
                Sign::Zero => Err(0),
            },
            Self::Circle { rho_c, r } => {
                let off = rho - rho_c;
                match (side(off.abs() - r)?, side(off)?) {
                    (Sign::Negative, _) => Ok(1),
                    (Sign::Positive, Sign::Negative) => Ok(0),
                    (Sign::Positive, Sign::Positive) => Ok(2),
                    (_, Sign::Negative) => Err(0),
                    (_, Sign::Positive | Sign::Zero) => Err(1),
                }
            }
        })
    }

    /// How far the line at `rho` stands past boundary `b`, positive
    /// farther from the axis: `ρ_L` less the boundary's radius.
    fn past(self, rho: T, b: usize) -> T {
        match self {
            Self::Radius(r) => rho - r,
            Self::Circle { rho_c, r } if b == 0 => rho - rho_c + r,
            Self::Circle { rho_c, r } => rho - rho_c - r,
        }
    }
}

// ---------------------------------------------------------------------
// The axis gate
// ---------------------------------------------------------------------

/// **Is this a body this door can take?** Structural and cheap: every
/// surface is a plane, cylinder, cone, sphere or TORUS, the curved ones
/// share one axis LINE, and every plane is normal to it or parallel to
/// it, through it or beside it — "axial" is "expressible in one axial
/// frame", not "a body of revolution". A box with a coaxial bore, a
/// flatted shaft and a hollow the door itself built are all axial.
///
/// `shell` reads this per SOLID to pick that solid's branch, so a solid
/// outside it keeps exactly the posture it had.
///
/// # Errors
///
/// **An ESCALATION is not a `false`.** The gate's own tests are
/// margined — a normal's misalignment levered by the scope's extent, a
/// centre's distance from the axis — and a margin that lands in the
/// ambiguity band means this body's kinds are not DECIDED either way
/// (D4 ¶3). Answering `false` there would turn "I cannot tell" into a
/// silent branch choice, and the branch it silently chooses is the
/// general door — whose refusal would then name a carrier rather than
/// the undecided geometry that actually stopped it. So the escalation
/// is returned typed and the caller refuses with it. Every other
/// verdict — a NURBS or fitted wall, a skew cylinder, a torus whose own
/// axis is NOT the scope's, an all-planar scope with no axis at all — is
/// a definite `false` and stays one. A COAXIAL torus is no longer one
/// of them: it is inside the roster this door takes, and the table at
/// the top of this module carries its meridian circle.
///
/// **The band is not reachable from any operand this workspace's sweeps
/// build, and that is measured rather than assumed.** Every margin this
/// gate takes is EXACTLY zero on a revolve — the caps' normals, the
/// wall's axis and the frame's direction are minted from one
/// `AxisFrame`, so `n̂ × â` and `m̂ · â` are exact zeros, not small
/// numbers — and `revolve` refuses a 2-D axis that is not `±x`/`±y`
/// outright, so there is no tilted body to feed it either.
/// `sf2b_r1_probes::r1p5_the_axis_gates_third_outcome_is_unreachable_from_the_sweeps`
/// reads eighteen decades of band scale and reports no escalation
/// anywhere, and goes red the day one appears. The escalating arm is
/// therefore written for correctness rather than pinned by a fixture,
/// which is stated here rather than left to be discovered as a gap.
///
/// # Panics
///
/// On a torn body — a face's surface or a vertex's point that does not
/// resolve, a shell or loop walk that does not close — naming the
/// record (D2 row 4): only a kernel bug reaches one.
pub fn is_axial<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    let scope = crate::offset_together::Scope::whole(body);
    is_axial_in(body, &scope, band)
}

/// [`is_axial`] over the faces of the solids `scope` names, and nothing
/// else. Axiality is a property of a solid — a box beside a vessel is
/// not a body of revolution and each of the two is one — so the door
/// decision is read per solid and a solid's answer never depends on
/// what stands beside it.
pub(crate) fn is_axial_in<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    scope: &crate::offset_together::Scope,
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    let frame = match axial_frame(body, scope, band) {
        Ok(frame) => frame,
        // No curved chart, or no face at all: nothing revolves.
        Err(ReplaceFaceError::TogetherAxialUnsupported { .. } | ReplaceFaceError::EmptyGroup) => {
            return Ok(false);
        }
        Err(source) => return Err(source),
    };
    for f in body.face_views() {
        let face = f.key();
        if !scope.holds_face(face) {
            continue;
        }
        // A pending face is no axial chart, as a spline one is not.
        let Ok(surface) = f.surface() else {
            return Ok(false);
        };
        match classify(face, surface, &frame, band) {
            Ok(_) => {}
            // The gate's own definite verdicts: this body is not
            // axial, and that is an answer.
            Err(ReplaceFaceError::TogetherAxialUnsupported { .. })
            | Err(ReplaceFaceError::TogetherNotAxial { .. }) => return Ok(false),
            Err(source) => return Err(source),
        }
    }
    Ok(true)
}

/// **Whether the plane `n·x = c` supports the scope**, `n` its unit
/// outward normal and `faces` the scope's: every face reads a support
/// along `n` ([`crate::cover::face_support_along`], an upper bound read
/// off its boundary and its carrier's crest on it, never off a pruning
/// cover), and the greatest less `c` decides `Zero` or `Negative`.
///
/// Anything else is no support: a face whose support is not read, no
/// face, a `Positive`, and an indeterminate margin. The plane is then not
/// proven to support the scope, the line it would cut away is read, and
/// the door refuses where that line crosses a wall. A looser bound only
/// proves fewer planes, so the bound's slack (an ellipse, spiric or
/// spline edge's cover) refuses more, never cuts a line it should read.
/// The decision's escalation is the caller's to keep or supersede
/// ([`meeting_lines_hold`]).
fn supports_scope<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: impl IntoIterator<Item = FaceKey>,
    (n, c): (Vec3<T>, T),
    band: Band,
) -> bool {
    // cover-reader: refuses — each scope face's support along a third plane's outward normal, from its boundary's edge covers and its carrier's critical points not placed Out, is an upper bound the plane's offset must meet at Zero or Negative to prove it supports the scope: a looser bound proves fewer planes, so the meeting line is read and the door refuses typed, never cuts away a line it should read
    let read: Option<Vec<T>> = faces
        .into_iter()
        // From the world's origin, which `c` is stated from.
        .map(|face| crate::cover::face_support_along(body, face, Point3::origin(), n, band))
        .collect();
    let Some(greatest) = read.and_then(|supports| supports.into_iter().reduce(T::max)) else {
        return false;
    };
    matches!(
        decide(
            OffsetAxialRead::MeetingLineSupport,
            Margin::of(greatest - c),
            band
        ),
        Ok(Sign::Zero | Sign::Negative)
    )
}

/// The revolution axis of the solids `scope` names, read off the first
/// curved chart in scope, and the region the scope occupies
/// ([`ScopeRegion`]: its faces' covers' hull and its vertices), which
/// each consumer reads its reach from at its own pivot. An all-planar
/// scope has no axis and is not this door's; a scope holding no face
/// (an empty move set, a faceless body) names nothing to revolve and
/// answers [`ReplaceFaceError::EmptyGroup`].
fn axial_frame<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    scope: &crate::offset_together::Scope,
    band: Band,
) -> Result<Frame<T>, ReplaceFaceError<T>> {
    let first = body
        .faces()
        .find(|(k, _)| scope.holds_face(*k))
        .map(|(k, _)| k)
        .ok_or(ReplaceFaceError::EmptyGroup)?;
    let mut seed: Option<geom::Line<T>> = None;
    for f in body.face_views() {
        let face = f.key();
        if !scope.holds_face(face) {
            continue;
        }
        let Ok(surface) = f.surface() else {
            return Err(ReplaceFaceError::PendingSurface { face });
        };
        let found = match surface {
            // A torus carries `center` + `axis` exactly as a sphere
            // does: the centre is the tube midplane's own point on the
            // axis, and the axis is the revolution axis itself.
            surface @ (Surface::Cylinder { .. }
            | Surface::Cone { .. }
            | Surface::Sphere { .. }
            | Surface::Torus { .. }) => surface.axis_line(),
            Surface::Plane { .. } => None,
            other => {
                return Err(ReplaceFaceError::TogetherAxialUnsupported {
                    face,
                    kind: other.kind(),
                });
            }
        };
        if found.is_some() {
            seed = found;
            break;
        }
    }
    let seed = seed.ok_or(ReplaceFaceError::TogetherAxialUnsupported {
        face: first,
        kind: SurfaceKind::Plane,
    })?;
    // **The axis point is CANONICALIZED to its own foot at the world
    // origin**, not left as whichever chart happened to seed it. A
    // station is then a world coordinate along the axis rather than a
    // difference from an arbitrary point, and rebuilding a corner from
    // it is exact where the arbitrary point's round trip was not: on a
    // vessel whose cylinder stores its origin at the far cap, a cavity
    // station of `0.2` came back `0.19999999999999996` purely from
    // subtracting and re-adding `2.0`. Measured on the byte-dump
    // harness, which now reports the curved fixtures unchanged.
    let (origin, dir) = (seed.foot(Point3::origin()), seed.dir);
    // The region is the SCOPE's own: its faces' covers and its vertices.
    // A box standing beside a vessel would lever the vessel's margins by
    // its own distance away, which is a fact about the assembly and not
    // about the vessel's charts.
    //
    // **The scoping of this walk is pinned by a row, not by any verdict
    // the suite reaches.** Every margin the region levers is EXACTLY zero
    // or far from the band on every body of revolution this workspace
    // builds: the caps' normals, the wall's axis and the frame's
    // direction are minted from one `AxisFrame`, so the sines and dot
    // products are exact zeros or unit cosines rather than small numbers,
    // and a whole-body walk leaves every suite verdict as it is. What
    // pins it is `frame_extent_rows`, which reads the region itself on a
    // body holding a solid outside the scope.
    // cover-reader: two-sided — the scope's faces' covers' hull is the frame's region from above, which the alignment sines and the latitude tilt read beside the vertices from each datum's pivot, acting only where the two agree, and which the torus section reads alone: a looser hull widens a straddle, which escalates, or leaves Zero sooner, which refuses an alignment; a hull short of a face's own reach would read a misaligned chart aligned
    let covers = scope
        .faces_in_scope()
        .into_iter()
        .map(|face| crate::cover::face_cover(body, face, band));
    // cover-reader: two-sided — the scope's faces' covers' hull is the frame's region from above, which the alignment sines and the latitude tilt read beside the vertices from each datum's pivot, acting only where the two agree, and which the torus section reads alone: a looser hull widens a straddle, which escalates, or leaves Zero sooner, which refuses an alignment; a hull short of a face's own reach would read a misaligned chart aligned
    let cover = crate::cover::hull_of_covers(covers)
        .unwrap_or_else(|| unreachable!("the scope holds {first:?}"))
        .ok();
    let vertices = body
        .vertices()
        .filter(|&(k, _)| scope.holds_vertex(k))
        .map(|(key, vertex)| body.point_of(key, vertex))
        .collect();
    Ok(Frame {
        axis: geom::Line { origin, dir },
        region: ScopeRegion { cover, vertices },
    })
}

/// A chart's alignment with the frame's axis, and its straddle row
/// ([`classify`]).
const ALIGNMENT: (OffsetAxialRead, OffsetAxialRead) = (
    OffsetAxialRead::Alignment,
    OffsetAxialRead::AlignmentStraddle,
);

/// A plane's normal standing perpendicular to the frame's axis, and its
/// straddle row ([`classify`]).
const AXIS_PARALLEL: (OffsetAxialRead, OffsetAxialRead) = (
    OffsetAxialRead::AxisParallel,
    OffsetAxialRead::AxisParallelStraddle,
);

/// `surface`'s constraint on a corner, or the typed refusal that says
/// the chart is not expressible in this axial frame.
///
/// **One surface, read as it stands.** The gate reads a body's charts
/// and the door reads them moved, and the answer is the same kind
/// either way: an offset keeps a coaxial surface coaxial, a plane
/// normal to the axis normal to it, and a plane parallel to the axis
/// parallel to it — at whatever stand-off the offset leaves it. So the
/// roster is closed under the door's own output, and a body the door
/// built is classified by the same predicates as its operand.
fn classify<T: Decide>(
    face: FaceKey,
    surface: &Surface<T>,
    frame: &Frame<T>,
    band: Band,
) -> Result<Constraint<T>, ReplaceFaceError<T>> {
    let not_axial = |what: &'static str| ReplaceFaceError::TogetherNotAxial { face, what };
    // A direction's misalignment is a SINE, levered by how far the scope
    // reaches from the point the chart's datum is read at: the length a
    // tilt pinned there moves a point of the scope by. Every sign is acted
    // on. Inside the door a Zero names the chart aligned and any other
    // sign either sends a plane on to the axis-parallel read or refuses.
    // The gate (`is_axial_in`) reads that refusal as "not axial", which
    // chooses the general door. So the sine is read at both bounds of the
    // reach and acted on where they agree. A straddle escalates under the
    // predicate's own straddle row, at the door and at the gate alike.
    let sine = |x: T,
                at: Point3<T>,
                names: (OffsetAxialRead, OffsetAxialRead)|
     -> Result<bool, ReplaceFaceError<T>> {
        crate::validate::decide_levered(names, x, frame.region.reach_from(at), band)
            .map(|sign| sign == Sign::Zero)
            .map_err(|source| ReplaceFaceError::Escalated {
                source: source.erased(),
            })
    };
    let on_axis = |p: Point3<T>| {
        centre_on_axis(frame, p, band).map_err(|source| ReplaceFaceError::Escalated { source })
    };
    let parallel = |v: Vec3<T>| v.normalize().cross(frame.axis.dir.get()).norm();
    Ok(match surface {
        Surface::Plane {
            frame: carrier_frame,
            ..
        } => {
            let (origin, normal) = (carrier_frame.origin(), carrier_frame.axis());
            let n = normal.normalize();
            if sine(parallel(n), origin, ALIGNMENT)? {
                Constraint::Station(frame.station(origin))
            } else {
                // A plane whose normal is PERPENDICULAR to the axis is
                // parallel to it, through it or beside it. Anything
                // else cuts the body obliquely to its own axis of
                // revolution — a corner this reduction has no
                // coordinates for.
                if !sine(n.dot(frame.axis.dir.get()).abs(), origin, AXIS_PARALLEL)? {
                    return Err(not_axial(
                        "a plane neither normal to the axis nor parallel to it",
                    ));
                }
                Constraint::AxisParallel {
                    m: n,
                    c: n.dot(vec_of(origin)),
                }
            }
        }
        Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            if !sine(parallel(axis), origin, ALIGNMENT)? || !on_axis(origin)? {
                return Err(not_axial("a cylinder that is not coaxial with the body"));
            }
            Constraint::Wall(radius.get())
        }
        Surface::Cone {
            frame: carrier_frame,
            half_angle,
            ..
        } => {
            let (apex, axis) = (carrier_frame.origin(), carrier_frame.axis());
            if !sine(parallel(axis), apex, ALIGNMENT)? || !on_axis(apex)? {
                return Err(not_axial("a cone that is not coaxial with the body"));
            }
            let (sin_a, cos_a) = half_angle.sin_cos();
            Constraint::Generator {
                h_apex: frame.station(apex),
                sin_a,
                cos_a,
            }
        }
        Surface::Sphere {
            frame: carrier_frame,
            radius,
            ..
        } => {
            let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
            if !sine(parallel(axis), center, ALIGNMENT)? || !on_axis(center)? {
                return Err(not_axial("a sphere whose centre is off the body's axis"));
            }
            Constraint::Ball {
                h_c: frame.station(center),
                r: radius.get(),
            }
        }
        Surface::Torus {
            frame: carrier_frame,
            ring,
            ..
        } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
            if !sine(parallel(axis), center, ALIGNMENT)? || !on_axis(center)? {
                return Err(not_axial("a torus whose centre is off the body's axis"));
            }
            Constraint::Torus {
                major: major_radius,
                h_c: frame.station(center),
                minor: minor_radius,
            }
        }
        other => {
            return Err(ReplaceFaceError::TogetherAxialUnsupported {
                face,
                kind: other.kind(),
            });
        }
    })
}

/// The arm of every edge ending at a vertex — the lengths this door's
/// conditioning is levered by: each edge's reach from the corner, where
/// the corner's transversality is read ([`crate::cover::edge_reach_bounds`]).
/// That reading acts on every sign (a definite transversality serves the
/// branch root, a Zero the tangent foot), and the cap pair's sine
/// refuses typed on its Zero, a claim of its own; so each reach is held
/// from both sides, exact on a line and a circle arc, and read at both
/// bounds where they differ. A closed one-seam arc reaches its diameter from its
/// vertex, never its zero chord.
fn corner_arms<T: Decide>(
    body: &Body<T>,
    vertex: VertexKey,
) -> Result<Vec<LeverBounds<T>>, ReplaceFaceError<T>> {
    let corner = body.resolve_vertex_point(vertex, crate::live::Proven);
    let mut out = Vec::new();
    for he in body.vertex_orbit_linked(vertex) {
        let key = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        let edge = body.linked_edge(key, EntityId::HalfEdge(he), "edge");
        if edge.certified().is_none() {
            return Err(ReplaceFaceError::CarrierLaneUnsupported {
                edge: key,
                what: "it has no curve to move",
            });
        }
        // cover-reader: two-sided — each edge's reach from the corner levers its transversality, which serves the branch root on a definite sign and the tangent foot on Zero: the bounds are decided at both where they differ (decide_levered) and act only where they agree, and on a line or circle edge the bound is the cover's own and exact, so a looser cover there lengthens the arm and reads a definite sign sooner
        let Some(reach) = crate::cover::edge_reach_bounds(body, edge, corner) else {
            unreachable!("{key:?}: a certified curve is no null scaffolding")
        };
        out.push(reach);
    }
    Ok(out)
}

/// The surface pairs an edge ending at `vertex` states as tangent along
/// it ([`EdgeDescription::TangentIntersection`]).
fn tangent_pairs<T: Decide>(body: &Body<T>, vertex: VertexKey) -> Vec<SurfacePair> {
    body.vertex_orbit_linked(vertex)
        .into_iter()
        .filter_map(|he| {
            let key = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
            let edge = body.linked_edge(key, EntityId::HalfEdge(he), "edge");
            match edge.certified()?.description() {
                EdgeDescription::TangentIntersection { pair, .. } => Some(*pair),
                _ => None,
            }
        })
        .collect()
}

/// The chart's rigid displacement when its offset IS a translation.
///
/// A plane's is `n̂·d`. A cone's is the apex slide — the offset cone is
/// the same cone with its apex moved along the axis, so a generator
/// seam translates exactly. A cylinder's and a sphere's are radius
/// changes and are not translations of the surface at all, so they
/// report `None` and a mapped description on them refuses rather than
/// being shifted by a vector that does not exist.
fn rigid_shift<T: Real>(old: &Surface<T>, new: &Surface<T>) -> Option<Vec3<T>> {
    match (old, new) {
        (Surface::Plane { frame: a, .. }, Surface::Plane { frame: b, .. })
        | (Surface::Cone { frame: a, .. }, Surface::Cone { frame: b, .. }) => {
            Some(b.origin() - a.origin())
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------
// The corner
// ---------------------------------------------------------------------

/// Whether the moves ask the corner on `at`'s charts to move —
/// decided from the request (how far its charts are offset), before
/// any meter runs on the corner. Metering a motion of zero would call
/// every corner of a stationary body degenerate, and the refusals' own
/// words have to stay true.
fn asked_to_move<T: Decide>(
    at: &[&MovedChart<T>],
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    let requested = at.iter().fold(T::zero(), |acc, c| acc + c.distance.abs());
    match decide(OffsetAxialRead::Request, Margin::of(requested), band) {
        Ok(Sign::Zero) => Ok(false),
        Ok(_) => Ok(true),
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: source.erased(),
        }),
    }
}

/// The corner: the profile solve, then the azimuth (module docs).
fn solve_corner<T: Decide>(
    vertex: VertexKey,
    here: Point3<T>,
    at: &[&MovedChart<T>],
    (arms, touching): (&[LeverBounds<T>], &[SurfacePair]),
    frame: &Frame<T>,
    band: Band,
) -> Result<Point3<T>, ReplaceFaceError<T>> {
    let refuse = |what: &'static str| ReplaceFaceError::TogetherAxialCorner {
        vertex,
        surfaces: at.len(),
        what,
    };
    // A corner where every chart is a PLANE has no axis in it, and the
    // planar door's own solve answers it — the same arithmetic, so an
    // all-planar corner of a mixed body reads exactly as it would on an
    // all-planar one.
    if at.len() >= 3 && at.iter().all(|c| plane_of(&c.new).is_some()) {
        let planes: Vec<(Vec3<T>, Point3<T>)> =
            at.iter().filter_map(|c| plane_of(&c.new)).collect();
        // The planar solve claims a corner only on a definite
        // transversality and refuses where none is: each reach from below.
        let arms: Vec<Lever<T>> = arms.iter().map(|arm| arm.below()).collect();
        return crate::offset_together::solve_planar_corner(here, &planes, &arms, band)
            .map_err(|miss| miss.at_an_offset(vertex, planes.len()));
    }

    let h_old = frame.station(here);
    let radial_old = frame.radial(here);
    let (e_old, rho_old) = radial_old.direction_and_length();
    let mut profiles: Vec<Profile<T>> = Vec::new();
    let mut meridians: Vec<(Vec3<T>, T)> = Vec::new();
    // Whether a plane parallel to the axis touches one of the walls here
    // along an edge of the corner.
    let mut touches = false;
    for c in at {
        match c.constraint {
            Constraint::AxisParallel { m, c: k } => {
                meridians.push((m, k));
                touches |= touching.iter().any(|pair| pair.contains(c.old_key));
            }
            Constraint::Station(h) => profiles.push(Profile::Line {
                n: (T::zero(), T::one()),
                c: h,
            }),
            Constraint::Wall(r) => profiles.push(Profile::Line {
                n: (T::one(), T::zero()),
                c: r,
            }),
            Constraint::Ball { h_c, r } => profiles.push(Profile::Circle {
                rho_c: T::zero(),
                h_c,
                r,
            }),
            Constraint::Torus { major, h_c, minor } => profiles.push(Profile::Circle {
                rho_c: major,
                h_c,
                r: minor,
            }),
            Constraint::Generator {
                h_apex,
                sin_a,
                cos_a,
            } => {
                // The generator LINE has two branches, one on each side
                // of the apex station. A cone FACE lives on one of them,
                // and which one is read from this corner's own side of
                // the apex rather than guessed.
                //
                // This is NOT the face's nappe read a second time, and
                // the two cannot be unified. The nappe is the face's
                // corners against the BASE cone's apex; this is one
                // corner against the MOVED one, and the two differ by
                // the slide `d/sin α` — which is the whole content of
                // the apex-window question, here at corner granularity.
                // A corner is also shared with its neighbouring faces,
                // so it has no one face's nappe to inherit; and the
                // same predicate answers the sphere's equator below,
                // where there is no nappe at all.
                let side = side_of(
                    h_old - h_apex,
                    vertex,
                    "stands at its cone's apex station, where the generator has no side to \
                     offset toward",
                    band,
                )?;
                profiles.push(Profile::Line {
                    n: (cos_a, -side * sin_a),
                    c: -side * h_apex * sin_a,
                });
            }
        }
    }

    // ---- The shapes a SINGLE profile constraint answers. A vertex on
    // the axis is the classical one: its `ρ = 0` is not a guess — it is
    // what makes it a revolve's pole — and the station comes from the
    // surface that meets it. A CIRCLE profile answers two more, both
    // born from one measured fact (the wedge's own module-doc law, now
    // met by a circle wall): a partial revolve's meridian caps stop
    // containing the axis the moment they are offset, so a corner they
    // meet is displaced OFF it. With BOTH moved caps here, the caps
    // jointly determine the corner's radial line and the circle
    // supplies its station ([`cap_pair_corner`]); with ONE, the corner
    // keeps its own angular position on the moved circle — the carried
    // datum, the same one the sphere-seam mint below trusts — and the
    // cap fixes the azimuth through the shared meridian solve. With
    // NO plane parallel to the axis, the corner is a point of its one
    // surface — a full tube's seam vertex — and moves as that surface's
    // offset moves every point of it: the same carried arm, for a
    // LINE profile as for a circle, with the azimuth carried too. ----
    let mut carried: Option<(T, T)> = None;
    if profiles.len() < 2 {
        // The Zero that puts the corner on the axis, where one does.
        let mut pole = match decide_reported(OffsetAxialRead::Pole, Margin::of(rho_old), band) {
            Ok(on) => on.at_zero(),
            Err(source) => {
                return Err(ReplaceFaceError::Escalated {
                    source: source.erased(),
                });
            }
        };
        let [only] = profiles[..] else {
            return Err(refuse(
                "no profile constraint meets here, so no point in the meridian half-plane is \
                 determined",
            ));
        };
        if let (Profile::Circle { .. }, &[cap0, cap1]) = (&only, &meridians[..]) {
            // The meridian-pair arm. `None` says the moved caps meet ON
            // the axis, so the corner is its pole — the one it already
            // was, or the one a move putting both caps back through the
            // axis brings it to — and the pole arm below answers it.
            match cap_pair_corner(
                vertex,
                at.len(),
                (rho_old, h_old),
                &only,
                (cap0, cap1),
                arms,
                frame,
                band,
            )? {
                CapsMeet::Off(point) => return Ok(point),
                CapsMeet::OnAxis(zero) => pole = Some(zero),
            }
        }
        if pole.is_none() {
            // The carried arm: the corner's `(ρ, h)` is the OLD corner's
            // profile point under the one profile's OWN offset —
            // concentric with its circle, centre fixed and radius the
            // moved circle's own, or the perpendicular foot on the
            // moved line. The azimuth is solved below exactly as every
            // corner's is: carried when no plane parallel to the axis
            // meets it (a seam corner, the seam's own datum), from the
            // moved cap when one does (a rim corner, the wedge's law).
            // Carrying a circle corner's angle about its centre beside
            // a moved cap, and NOT carrying a line corner's station
            // beside one, is a convention this door chooses rather
            // than a geometric necessity — both are datums the operand
            // fixed — and the line case refuses rather than guesses.
            match (only, &meridians[..]) {
                (_, []) | (Profile::Circle { .. }, [_]) => {}
                (Profile::Line { .. }, [_, ..]) => {
                    return Err(refuse(
                        "a line profile and a plane parallel to the axis meet here off the axis: \
                         the plane fixes an azimuth and the line one coordinate, and nothing \
                         records where along the line the corner stands",
                    ));
                }
                (Profile::Circle { .. }, [_, _, ..]) => {
                    return Err(refuse(
                        "a circle profile meets more than two planes parallel to the axis \
                         here, so the corner is neither the caps' meeting line nor a carried \
                         point",
                    ));
                }
            }
            carried = Some(
                only.image_of(rho_old, h_old, band)
                    .map_err(|source| ReplaceFaceError::Escalated { source })?
                    .ok_or_else(|| {
                        refuse(
                            "a corner standing at its own profile circle's centre, which fixes no \
                             direction to carry it along",
                        )
                    })?,
            );
        } else {
            let h = match only {
                Profile::Line { n, c } => {
                    match pole_station(n.1, frame, band) {
                        Ok(Sign::Positive) => {}
                        Ok(_) => {
                            return Err(refuse(
                                "a corner on the axis whose one surface fixes no \
                                               height along it",
                            ));
                        }
                        Err(source) => return Err(ReplaceFaceError::Escalated { source }),
                    }
                    c / n.1
                }
                Profile::Circle { rho_c, h_c, r } => {
                    // **A profile circle centred OFF the axis contains no
                    // point of the axis.** Its nearest approach is
                    // `ρ_c − r`, which the torus's standing construction
                    // invariant `R > r > 0` keeps strictly positive — so a
                    // vertex read as a pole against one is a contradiction,
                    // not a station, and `h_c ± r` would answer it with a
                    // number that is on no surface here. The arm decides
                    // the centre rather than the kind: it is the circle's
                    // own geometry that makes the step below valid.
                    match decide(OffsetAxialRead::PoleCentre, Margin::of(rho_c), band) {
                        Ok(Sign::Zero) => {}
                        Ok(_) => {
                            return Err(refuse(
                                "a corner on the axis whose one surface is a profile circle \
                                 centred off the axis, which no point of the axis lies on",
                            ));
                        }
                        Err(source) => {
                            return Err(ReplaceFaceError::Escalated {
                                source: source.erased(),
                            });
                        }
                    }
                    h_c + side_of(
                        h_old - h_c,
                        vertex,
                        "is an axis pole at its sphere's own equator station, where the pole \
                         has no side to move to",
                        band,
                    )? * r
                }
            };
            let at = frame.axis.at(h);
            return Ok(match pole {
                Some(on_axis) => resting_on(&at, on_axis),
                None => at,
            });
        }
    }

    // ---- The profile solve: the first well-conditioned PAIR, in the
    // order the vertex's own fan is walked, whose branch is determined
    // ([`branch`]: the nearest root, or on a tie the old corner's side of
    // the pair's foot). The conditioning arm is the corner's OWN edge
    // chords — the solve amplifies each surface's ε by 1/|det|, and the
    // question is whether that stays below a length at which this is
    // still a corner. Levering by the offset instead would make the
    // verdict a statement about the request wearing the words of a
    // statement about the geometry. A tangent pair whose roots the solve
    // cannot tell apart — too ill-conditioned to resolve, or tied on the
    // foot itself — names its foot ([`tangent_foot`]), the answer only
    // when no pair resolves; a tangency the band cannot decide escalates
    // only then too, so the outcome does not hang on the order the fan
    // is walked. A conditioning the band cannot decide is kept the same
    // way, and refuses ahead of any foot: a tighter band may resolve its
    // pair to a root. ----
    let solved = match carried {
        Some(corner) => Some(corner),
        None => solve_pairs(&profiles, arms, (rho_old, h_old), vertex, band)?,
    };
    let (rho, h) = solved.ok_or_else(|| {
        refuse(
            "no pair of the surfaces here meets transversally enough to resolve this corner \
             against the edges that end at it — they are nearly tangent, parallel, or they \
             miss",
        )
    })?;
    match decide(OffsetAxialRead::Radius, Margin::of(rho), band) {
        Ok(Sign::Positive) => {}
        Ok(_) => return Err(refuse("the solved corner is on or across the axis")),
        Err(source) => {
            return Err(ReplaceFaceError::Escalated {
                source: source.erased(),
            });
        }
    }
    // Every profile constraint is read against the answer. On a corner
    // solved from a PAIR this is where a THIRD surface is verified —
    // a corner placed off one of its own surfaces is a wrong body no
    // tier catches — and for the pair itself, and for a CARRIED corner
    // that [`Profile::image_of`] landed ON its one profile, the residual
    // is rounding by construction and this meter decides nothing. The
    // meter for those is the edge layer: every endpoint is read back
    // onto its carrier and every carrier's midpoint onto both moved
    // surfaces, which is where a corner that does not fit its edges
    // is caught.
    for p in &profiles {
        let gap = p.residual(rho, h);
        match decide(OffsetAxialRead::Concurrence, Margin::of(gap), band) {
            Ok(Sign::Zero) => {}
            Ok(_) => {
                return Err(refuse(
                    "the surfaces meeting here do not concur after the offset, so this corner \
                     has no offset point",
                ));
            }
            Err(source) => {
                return Err(ReplaceFaceError::Escalated {
                    source: source.erased(),
                });
            }
        }
    }

    // ---- The azimuth. ----
    match decide(OffsetAxialRead::AzimuthArm, Margin::of(rho_old), band) {
        Ok(Sign::Positive) => {}
        Ok(_) => {
            return Err(refuse(
                "the corner stands on the axis, so it has no azimuth to carry or to solve",
            ));
        }
        Err(source) => {
            return Err(ReplaceFaceError::Escalated {
                source: source.erased(),
            });
        }
    }
    match meridians[..] {
        // Carried: the seam's azimuth is the operand's own conventional
        // datum (D2). Carrying it is what makes an unmoved corner come
        // back unchanged, and it is the same law the planar door applies
        // to a line's `t = 0` anchor.
        [] => Ok(frame.place(rho, h, e_old)),
        [(m, c)] => {
            // The plane touches a wall here along the ruling the corner
            // stands on, so the corner's azimuth is the plane normal's own,
            // which no offset turns: it is carried, and the plane read
            // there. A plane that has left that ruling (the wall moved by
            // another distance) misses the corner's circle or cuts it twice,
            // the same way off, and the solve below refuses either.
            // The plane's two azimuths are never metered at a touch: they
            // part as the root of its distance from tangency, whose rounding
            // stands far past the band. Only a stated touch is carried: a
            // plane that cuts the wall at a shallow angle may read on the old
            // azimuth while its own ruling stands off it.
            if touches {
                let p = frame.place(rho, h, e_old);
                match decide(
                    OffsetAxialRead::AzimuthCarried,
                    Margin::of(m.dot(vec_of(p)) - c),
                    band,
                ) {
                    Ok(Sign::Zero) => return Ok(p),
                    Ok(_) => {}
                    Err(source) => {
                        return Err(ReplaceFaceError::Escalated {
                            source: source.erased(),
                        });
                    }
                }
            }
            let w = frame.axis.dir.get().cross(e_old);
            let a_co = rho * m.dot(e_old);
            let b_co = rho * m.dot(w);
            let rhs = c - m.dot(vec_of(frame.axis.origin)) - m.dot(frame.axis.dir.get()) * h;
            let amp = Vec3::new(a_co, b_co, T::zero()).norm();
            // The two azimuths are `φ₀ ± Δ`, and the points they name are
            // `2ρ·sin Δ` apart — a LENGTH, which dies exactly as the
            // plane goes tangent to this corner's circle. Metered as the
            // length it is; no lever is needed and none is invented.
            // The plane's own reach across this corner's circle. A zero
            // amplitude means the plane is the axis itself as far as
            // this circle can tell, and there is no azimuth in it.
            match decide(OffsetAxialRead::AzimuthAmp, Margin::of(amp), band) {
                Ok(Sign::Positive) => {}
                Ok(_) => {
                    return Err(refuse(
                        "the plane parallel to the axis has no reach across this corner's circle, \
                         so it fixes no azimuth",
                    ));
                }
                Err(source) => {
                    return Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    });
                }
            }
            let cos_d = clamp_unit(rhs / amp);
            let sin_d = (T::one() - cos_d.powi(2)).sqrt();
            let separation = T::from_f64(2.0) * rho * sin_d;
            match decide(OffsetAxialRead::Azimuth, Margin::of(separation), band) {
                Ok(Sign::Positive) => {}
                Ok(_) => {
                    return Err(refuse(
                        "the plane parallel to the axis does not cut this corner's circle \
                         transversally, so its azimuth is not determined",
                    ));
                }
                Err(source) => {
                    return Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    });
                }
            }
            // atan2: harmonic — a harmonic's phase, read once
            let base = b_co.atan2(a_co);
            let delta = cos_d.acos();
            // The two roots are `separation` apart and that length has
            // just been decided positive, so which of them the offset
            // keeps IS determined — and it is decided, not compared.
            // argmin-fold: pair — not the decided argmin: two candidates read by one comparison,
            // whose tie and whose undecided reading are each this site's own refusal.
            let mut p = {
                let (s, cph) = (base + delta).sin_cos();
                frame.place(rho, h, e_old * cph + w * s)
            };
            let other = {
                let (s, cph) = (base - delta).sin_cos();
                frame.place(rho, h, e_old * cph + w * s)
            };
            match decide(
                OffsetAxialRead::Branch,
                Margin::of(other.distance(here) - p.distance(here)),
                band,
            ) {
                Ok(Sign::Negative) => p = other,
                Ok(Sign::Positive) => {}
                Ok(Sign::Zero) => {
                    return Err(refuse(
                        "the two azimuths stand the same distance from the corner being moved, \
                         so which one the offset keeps is not determined",
                    ));
                }
                Err(source) => {
                    return Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    });
                }
            }
            // The chosen root is VERIFIED onto the plane it came from.
            let gap = m.dot(vec_of(p)) - c;
            match decide(OffsetAxialRead::AzimuthResidual, Margin::of(gap), band) {
                Ok(Sign::Zero) => Ok(p),
                Ok(_) => Err(refuse("the azimuth solve did not land on its own plane")),
                Err(source) => Err(ReplaceFaceError::Escalated {
                    source: source.erased(),
                }),
            }
        }
        _ => Err(refuse(
            "more than one plane parallel to the axis meets here, so the azimuth is \
             over-determined",
        )),
    }
}

/// Where two moved meridian caps meet a wall ([`cap_pair_corner`]).
#[derive(Debug)]
enum CapsMeet<T: Real> {
    /// Off the axis: the corner.
    Off(Point3<T>),
    /// On the axis, as this Zero read it.
    OnAxis(MarginDiag),
}

/// **The rim corner a circle-profile wall shares with BOTH moved
/// meridian caps** — the sphere lune's pole corner once its caps are
/// offset.
///
/// A partial revolve's two meridian caps contain the axis at rest and
/// stop containing it when they are offset inward, so the corner that
/// stood at an axis pole is displaced off the axis. The two moved
/// planes both stay parallel to the axis and meet in a LINE parallel to
/// it, and that line is one radial fact plus one azimuth: `ρ = ρ_L` is
/// exactly a cylinder's profile constraint, so the caps' joint
/// constraint is DERIVED as that line and handed to the standard pair
/// machinery against the circle — [`transversality`] levered by the
/// corner's own arms, [`roots`]' closed form, the branch decided by
/// [`nearest`] against the old corner. The azimuth is the line's own;
/// no datum is carried, because the two caps leave nothing free.
///
/// The line is solved in the cross-section normal to the axis — a
/// meridian normal's axial component was decided zero at
/// classification — and the answer is then VERIFIED against both FULL
/// plane equations, so the projection is a solving convenience and not
/// a trusted convention.
///
/// Answers [`CapsMeet::OnAxis`] when they meet there (`ρ_L = 0`):
/// the corner is then an axis pole — one it already stood on, or one a
/// move that puts both caps back through the axis brings it to — and
/// the pole arm answers it.
#[allow(clippy::too_many_arguments)]
fn cap_pair_corner<T: Decide>(
    vertex: VertexKey,
    surfaces: usize,
    old: (T, T),
    circle: &Profile<T>,
    caps: ((Vec3<T>, T), (Vec3<T>, T)),
    arms: &[LeverBounds<T>],
    frame: &Frame<T>,
    band: Band,
) -> Result<CapsMeet<T>, ReplaceFaceError<T>> {
    let refuse = |what: &'static str| ReplaceFaceError::TogetherAxialCorner {
        vertex,
        surfaces,
        what,
    };
    let (rho_old, h_old) = old;
    let ((m0, c0), (m1, c1)) = caps;

    // The caps' meeting line. The pair's transversality is levered by
    // the corner's own arms exactly as the profile pairs' is: the solve
    // divides by it, so it is decided first.
    let pair = CapPair::of(m0, m1, frame);
    let sine = pair.sine;
    // Only Positive goes on; the typed refusal on Zero claims the caps
    // parallel, which only the arm from above proves, so the sine is read
    // at both bounds and a disagreement is in band and escalates.
    for &arm in arms {
        match crate::validate::decide_levered(
            (OffsetAxialRead::CapPair, OffsetAxialRead::CapPairStraddle),
            sine.abs(),
            arm,
            band,
        ) {
            Ok(Sign::Positive) => {}
            Ok(_) => {
                return Err(refuse(
                    "the two moved meridian caps meet in no line this corner's own edges can \
                     resolve — their planes are parallel or nearly so",
                ));
            }
            Err(source) => {
                return Err(ReplaceFaceError::Escalated {
                    source: source.erased(),
                });
            }
        }
    }
    let (alpha, beta) = pair.foot((c0, c1), frame);
    let (e1, e2) = (pair.e1, pair.e2);
    let rho_line = Vec3::new(alpha, beta, T::zero()).norm();
    match decide_reported(OffsetAxialRead::CapLine, Margin::of(rho_line), band) {
        Ok(off) => match off.sign {
            // The caps still hold the axis: the pole arm's territory.
            Sign::Zero => return Ok(CapsMeet::OnAxis(off.margin)),
            Sign::Positive => {}
            Sign::Negative => {
                unreachable!("{vertex:?}: `rho_line` is a norm, which no margin decides negative")
            }
        },
        Err(source) => {
            return Err(ReplaceFaceError::Escalated {
                source: source.erased(),
            });
        }
    }
    let e = (e1 * alpha + e2 * beta) / rho_line;

    // The caps' joint constraint as the profile line `ρ = ρ_L`, against
    // the circle through the standard machinery.
    let wall = Profile::Line {
        n: (T::one(), T::zero()),
        c: rho_line,
    };
    let det = transversality(&wall, circle)
        .unwrap_or_else(|| unreachable!("a line and a circle always have a transversality"));
    let mut resolvable = true;
    for &arm in arms {
        match crate::validate::decide_levered(
            (OffsetAxialRead::Corner, OffsetAxialRead::CornerStraddle),
            det.abs(),
            arm,
            band,
        ) {
            Ok(Sign::Positive) => {}
            Ok(_) => {
                resolvable = false;
                break;
            }
            Err(source) => {
                return Err(ReplaceFaceError::Escalated {
                    source: source.erased(),
                });
            }
        }
    }
    let nearest_root = if resolvable {
        branch(&wall, circle, det, rho_old, h_old, band)?
    } else {
        None
    };
    // A tangent meeting the solve cannot resolve, or whose roots tie,
    // is answered by its foot ([`tangent_foot`]).
    let (rho, h) = match (nearest_root, tangent_foot(&wall, circle, band)?) {
        (Some(root), _) => root,
        (None, Some(foot)) => foot,
        (None, None) if resolvable => return Err(tie(vertex)),
        (None, None) => {
            return Err(refuse(
                "the moved caps' meeting line does not cross the profile circle \
                 transversally against the edges that end here — it is nearly tangent, or it \
                 misses the circle",
            ));
        }
    };
    match decide(OffsetAxialRead::Radius, Margin::of(rho), band) {
        Ok(Sign::Positive) => {}
        Ok(_) => return Err(refuse("the solved corner is on or across the axis")),
        Err(source) => {
            return Err(ReplaceFaceError::Escalated {
                source: source.erased(),
            });
        }
    }
    // The root read back onto the circle it came from: the same shape
    // as the corner solve's concurrence loop on its own pair, so it can
    // see only a root the quadratic lost to rounding, never a corner
    // off a surface — the full planes below and the edge layer are the
    // meters that can.
    let gap = circle.residual(rho, h);
    match decide(OffsetAxialRead::Concurrence, Margin::of(gap), band) {
        Ok(Sign::Zero) => {}
        Ok(_) => {
            return Err(refuse(
                "the surfaces meeting here do not concur after the offset, so this corner has \
                 no offset point",
            ));
        }
        Err(source) => {
            return Err(ReplaceFaceError::Escalated {
                source: source.erased(),
            });
        }
    }

    // The answer, VERIFIED onto both full planes — the cross-section
    // projection above was a solving step, not a claim.
    let p = frame.place(rho, h, e);
    for (m, c) in [(m0, c0), (m1, c1)] {
        let gap = m.dot(vec_of(p)) - c;
        match decide(OffsetAxialRead::AzimuthResidual, Margin::of(gap), band) {
            Ok(Sign::Zero) => {}
            Ok(_) => {
                return Err(refuse(
                    "the rim corner solve did not land on its own moved cap",
                ));
            }
            Err(source) => {
                return Err(ReplaceFaceError::Escalated {
                    source: source.erased(),
                });
            }
        }
    }
    Ok(CapsMeet::Off(p))
}

/// Two planes parallel to the axis, `m̂·x = c`, read in the axis's
/// normal plane: each normal's projection off the axis, the
/// cross-section basis `(e1, e2)` (`e1` along the first projection), and
/// the SINE between the projections — the transversality of the line the
/// planes meet in, a pure number for the caller to lever.
///
/// The divisors are certified UPSTREAM, not here: the normals are unit
/// normals whose axial component `classify` decided Zero at
/// `OffsetAxialRead::AxisParallel` (levered by the scope's own extent), so
/// each projection keeps norm ~1 — a certified distance from zero these
/// divisions stand on, cited rather than re-decided.
struct CapPair<T: Real> {
    m: (Vec3<T>, Vec3<T>),
    n: (T, T),
    e1: Vec3<T>,
    e2: Vec3<T>,
    /// The second projection along `e1`.
    across: T,
    sine: T,
}

impl<T: Real> CapPair<T> {
    fn of(m0: Vec3<T>, m1: Vec3<T>, frame: &Frame<T>) -> Self {
        let a = frame.axis.dir.get();
        let mp0 = m0 - a * m0.dot(a);
        let mp1 = m1 - a * m1.dot(a);
        let (n0, n1) = (mp0.norm(), mp1.norm());
        let e1 = mp0 / n0;
        Self {
            m: (m0, m1),
            n: (n0, n1),
            e1,
            e2: a.cross(e1),
            across: mp1.dot(e1),
            sine: (mp0.cross(mp1) / (n0 * n1)).dot(a),
        }
    }

    /// Where the planes at offsets `(c0, c1)` meet: the foot of their
    /// line on the axis's normal plane, as `(α, β)` in `(e1, e2)`. The
    /// caller has decided [`Self::sine`] nonzero: the foot divides by it.
    fn foot(&self, (c0, c1): (T, T), frame: &Frame<T>) -> (T, T) {
        let o = vec_of(frame.axis.origin);
        let alpha = (c0 - self.m.0.dot(o)) / self.n.0;
        let beta = (c1 - self.m.1.dot(o) - alpha * self.across) / (self.n.1 * self.sine);
        (alpha, beta)
    }
}

/// Two profile curves' TRANSVERSALITY — the sine of the angle at which
/// they cross, a pure number for the caller to lever by the corner's
/// own arms. `None` for circle∩circle: a form the corpus has no fixture
/// for, so it is not written.
///
/// Split from [`roots`] deliberately. The sine is what decides whether
/// the corner resolves at all, and the roots divide by it — so the
/// division happens only after a `decide` has certified the divisor,
/// rather than being computed and hoped over.
fn transversality<T: Real>(a: &Profile<T>, b: &Profile<T>) -> Option<T> {
    match (a, b) {
        (Profile::Line { n: na, .. }, Profile::Line { n: nb, .. }) => {
            // Two UNIT 2-D normals: this IS the sine of the crossing
            // angle.
            Some(na.0 * nb.1 - na.1 * nb.0)
        }
        (Profile::Line { .. }, Profile::Circle { .. })
        | (Profile::Circle { .. }, Profile::Line { .. }) => {
            // The half-chord over the radius is the sine of the angle
            // at which the line crosses the circle, and it dies exactly
            // at tangency. Clamped at zero because a line that MISSES
            // has no crossing at all, which is the same verdict.
            let (r, d, _) = line_circle(a, b)?;
            Some((r.powi(2) - d.powi(2)).max(T::zero()).sqrt() / r)
        }
        (Profile::Circle { .. }, Profile::Circle { .. }) => None,
    }
}

/// A line–circle pair's circle radius `r`, the signed distance
/// `d = n̂·(ρ_c, h_c) − c` from the circle's centre to the line, and the
/// centre's foot on the line (the centre stepped back along the line's
/// unit normal by `d`). The
/// centre's own ρ is part of the projection, and a centre on the axis
/// is its `ρ_c = 0` case, not a different formula. `None` for any other
/// pair.
fn line_circle<T: Real>(a: &Profile<T>, b: &Profile<T>) -> Option<(T, T, (T, T))> {
    let ((Profile::Line { n, c }, Profile::Circle { rho_c, h_c, r })
    | (Profile::Circle { rho_c, h_c, r }, Profile::Line { n, c })) = (a, b)
    else {
        return None;
    };
    let d = n.0 * *rho_c + n.1 * *h_c - *c;
    Some((*r, d, (*rho_c - n.0 * d, *h_c - n.1 * d)))
}

/// A line–circle pair the band calls TANGENT, and its one meeting
/// point: the foot of the circle's centre on the line. `None` for a
/// pair that is not a line and a circle, and for one whose gap
/// `r − |d|` (a length) is not Zero.
///
/// The foot is a FALLBACK, taken only where the solve cannot tell the
/// pair's two roots apart: the conditioning meter cannot resolve the
/// pair, or [`branch`] finds them tied with the old corner on the foot
/// itself. A gap inside the band still leaves the roots `2√(2r·gap)`
/// apart, which can be far outside it, and wherever a root is
/// determined it is the corner the operand's crossing edge describes;
/// the foot would sit `√(2r·gap)` off it, where the moved surfaces are
/// tangent and that description does not certify. Where no root is,
/// the foot is the corner the exact data name: the double root, and the
/// midpoint of a split pair.
fn tangent_foot<T: Decide>(
    a: &Profile<T>,
    b: &Profile<T>,
    band: Band,
) -> Result<Option<(T, T)>, ReplaceFaceError<T>> {
    let Some((r, d, foot)) = line_circle(a, b) else {
        return Ok(None);
    };
    match decide_reported(OffsetAxialRead::Tangency, Margin::of(r - d.abs()), band) {
        Ok(tangent) if tangent.sign == Sign::Zero => Ok(Some((
            foot.0.resting_on(tangent.margin),
            foot.1.resting_on(tangent.margin),
        ))),
        Ok(_) => Ok(None),
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: source.erased(),
        }),
    }
}

/// **The profile solve over pairs of the corner's profiles**
/// ([`solve_corner`]), in the order the vertex's fan is walked: two
/// ladders ([`climb`], [`Answering::First`]).
///
/// 1. The pairs: the first well-conditioned pair whose branch is
///    determined ([`branch`]) answers. A conditioning in band is kept,
///    and refuses where no pair resolves.
/// 2. Where no pair resolved and none was kept, the tangent feet of the
///    pairs that could not resolve ([`tangent_foot`]): the first answers,
///    and a tangency in band refuses where no later foot answers.
///
/// `None` where neither answers.
///
/// # Errors
///
/// [`ReplaceFaceError::Escalated`] on a reading in band as above;
/// [`branch`]'s own, and [`tie`] for a resolvable pair whose roots tie
/// off any foot.
fn solve_pairs<T: Decide>(
    profiles: &[Profile<T>],
    arms: &[LeverBounds<T>],
    (rho_old, h_old): (T, T),
    vertex: VertexKey,
    band: Band,
) -> Result<Option<(T, T)>, ReplaceFaceError<T>> {
    // Each unresolvable pair's tangent reading, for ladder 2.
    let mut tangents: Vec<Result<(T, T), Indeterminate>> = Vec::new();
    let pairs = profiles
        .iter()
        .enumerate()
        .flat_map(|(i, a)| profiles.iter().skip(i + 1).map(move |b| (a, b)));
    let resolving = climb(Answering::First, pairs, |(a, b)| {
        let Some(det) = transversality(a, b) else {
            return Rung::Passes;
        };
        let mut resolvable = true;
        for &arm in arms {
            match crate::validate::decide_levered(
                (OffsetAxialRead::Corner, OffsetAxialRead::CornerStraddle),
                det.abs(),
                arm,
                band,
            ) {
                Ok(Sign::Positive) => {}
                Ok(_) => {
                    resolvable = false;
                    break;
                }
                Err(source) => return Rung::kept(source.erased()),
            }
        }
        if resolvable {
            match branch(a, b, det, rho_old, h_old, band) {
                Ok(Some(root)) => return Rung::Answers(Ok(root)),
                Ok(None) => {}
                Err(e) => return Rung::Aborts(Err(e)),
            }
        }
        match tangent_foot(a, b, band) {
            Ok(Some(foot)) => tangents.push(Ok(foot)),
            Ok(None) if resolvable => return Rung::Aborts(Err(tie(vertex))),
            Ok(None) => {}
            Err(ReplaceFaceError::Escalated { source }) => tangents.push(Err(source)),
            Err(e) => return Rung::Aborts(Err(e)),
        }
        Rung::Passes
    });
    let solved = match resolving {
        Climb::Answered { answer, .. } => Some(answer?),
        Climb::Undecided(source) => return Err(ReplaceFaceError::Escalated { source }),
        Climb::Passed => climb(Answering::First, tangents, |tangent| match tangent {
            Ok(foot) => Rung::Answers(foot),
            Err(source) => Rung::kept(source),
        })
        .into_reading()
        .map_err(|source| ReplaceFaceError::Escalated { source })?,
    };
    Ok(solved)
}

/// The meeting points of two profile curves whose transversality the
/// caller has already certified positive.
fn roots<T: Real>(a: &Profile<T>, b: &Profile<T>, det: T) -> Vec<(T, T)> {
    match (a, b) {
        (Profile::Line { n: na, c: ca }, Profile::Line { n: nb, c: cb }) => vec![(
            (*ca * nb.1 - na.1 * *cb) / det,
            (na.0 * *cb - *ca * nb.0) / det,
        )],
        (Profile::Line { n, .. }, Profile::Circle { .. })
        | (Profile::Circle { .. }, Profile::Line { n, .. }) => {
            let Some((r, _, foot)) = line_circle(a, b) else {
                unreachable!("a line and a circle have a foot")
            };
            let half = det * r;
            let dir = (-n.1, n.0);
            vec![
                (foot.0 + dir.0 * half, foot.1 + dir.1 * half),
                (foot.0 - dir.0 * half, foot.1 - dir.1 * half),
            ]
        }
        (Profile::Circle { .. }, Profile::Circle { .. }) => Vec::new(),
    }
}

/// The root nearest the old corner — the branch a small offset keeps —
/// or `None` where two roots tie.
///
/// The choice is DECIDED, not compared: two roots the same distance
/// from the old corner are two answers, and picking one of them would
/// be a guess. [`branch`] decides what a tie means.
fn nearest<T: Decide>(
    roots: &[(T, T)],
    rho: T,
    h: T,
    band: Band,
) -> Result<Option<(T, T)>, ReplaceFaceError<T>> {
    let far = |r: (T, T)| Vec3::new(r.0 - rho, r.1 - h, T::zero()).norm();
    // Both callers hand over a line pair's one root or a line–circle
    // pair's two, whose transversality they certified first.
    // The decided argmin, free of nothing: two roots no root is decided
    // nearer than are a tie, whatever order they come in.
    let cmp = |a: &(T, T), b: &(T, T)| {
        decide(OffsetAxialRead::Branch, Margin::of(far(*a) - far(*b)), band)
            .map_err(|e| Undecided::of(e.erased()))
    };
    match argmin_decided(roots.iter().copied(), cmp, FreeOf::Nothing) {
        Ok(Some(root)) => Ok(Some(root)),
        Ok(None) => unreachable!("a certified-transversal profile pair has a root"),
        Err(unpicked) => match unpicked.carried() {
            Ok(source) => Err(ReplaceFaceError::Escalated { source }),
            Err(Uncarried::Tied(_)) => Ok(None),
            Err(Uncarried::Cyclic) => unreachable!("one distance's difference ranks in no cycle"),
        },
    }
}

/// The branch a small offset keeps on a profile pair whose
/// transversality the caller has certified: the [`nearest`] root, and
/// where two roots tie, the one on the old corner's side of the pair's
/// foot along the line. `None` where that side decides Zero too.
///
/// A tie is the shape of a pair near tangency, not of an ambiguous one:
/// the two roots stand symmetric about the foot, and every point near
/// the foot is nearly equidistant from them, so nearness cannot say
/// which root continues the corner. The side can: the old corner is a
/// point of the unmoved pair, which crossed on the same side of its own
/// foot, and that side is a length decided like any other.
fn branch<T: Decide>(
    a: &Profile<T>,
    b: &Profile<T>,
    det: T,
    rho: T,
    h: T,
    band: Band,
) -> Result<Option<(T, T)>, ReplaceFaceError<T>> {
    let roots = roots(a, b, det);
    if let Some(root) = nearest(&roots, rho, h, band)? {
        return Ok(Some(root));
    }
    let (Some((_, _, foot)), &[up, down]) = (line_circle(a, b), &roots[..]) else {
        unreachable!("only a line–circle pair has two roots to tie")
    };
    let along = (up.0 - foot.0) * (rho - foot.0) + (up.1 - foot.1) * (h - foot.1);
    // `det` is certified positive, so the roots stand apart and `reach`
    // divides.
    let reach = Vec3::new(up.0 - foot.0, up.1 - foot.1, T::zero()).norm();
    match decide(OffsetAxialRead::BranchSide, Margin::of(along / reach), band) {
        Ok(Sign::Positive) => Ok(Some(up)),
        Ok(Sign::Negative) => Ok(Some(down)),
        Ok(Sign::Zero) => Ok(None),
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: source.erased(),
        }),
    }
}

/// Two distinct roots the same distance from the corner being moved.
fn tie<T: Decide>(vertex: VertexKey) -> ReplaceFaceError<T> {
    ReplaceFaceError::TogetherAxialCorner {
        vertex,
        surfaces: 0,
        what: "two solutions stand the same distance from the corner being moved, so which one \
               the offset keeps is not determined",
    }
}

// ---------------------------------------------------------------------
// The edge
// ---------------------------------------------------------------------

/// **A moved rim's section refusal, as its edge's**: every escalation
/// the section carries, a constructor's frame among them
/// ([`geom_brep::SectionError::escalation`]), an escalation; a torus's
/// own standing, a degenerate torus; and each other cause, a typed
/// refusal of the edge naming why the moved cap has no two ovals.
fn rim_section_refused<T: Decide>(
    edge: EdgeKey,
    error: geom_brep::SectionError,
) -> ReplaceFaceError<T> {
    let refuse = |what: &'static str| ReplaceFaceError::TogetherAxialEdge { edge, what };
    if let Some(source) = error.escalation() {
        return ReplaceFaceError::Escalated { source };
    }
    match error {
        geom_brep::SectionError::RoutesToGeneralRung { .. }
        | geom_brep::SectionError::Spiric(geom::SpiricInvalid::NotTwoOvals) => refuse(
            "a rim whose moved cap stands at or past the torus wall's inner equator, or \
             out of its reach — the section there is a node, one folded loop or \
             nothing, not two ovals",
        ),
        geom_brep::SectionError::Spiric(geom::SpiricInvalid::ThroughAxis) => refuse(
            "a rim whose moved cap the kernel reads both off the torus wall's axis and \
             through it",
        ),
        geom_brep::SectionError::Escalated(_)
        | geom_brep::SectionError::ApexStandOff(_)
        | geom_brep::SectionError::WrongLane { .. }
        | geom_brep::SectionError::DegenerateOperand { .. }
        | geom_brep::SectionError::ConeAtTheBand { .. }
        | geom_brep::SectionError::NoRegion { .. }
        | geom_brep::SectionError::CoincidentSurfaces
        | geom_brep::SectionError::Carrier(_)
        | geom_brep::SectionError::Size { .. }
        | geom_brep::SectionError::Spiric(_)
        | geom_brep::SectionError::Pinched { .. }
        | geom_brep::SectionError::Unordered { .. }
        | geom_brep::SectionError::NoMarch { .. }
        | geom_brep::SectionError::Unaccounted { .. } => refuse(
            "a rim whose moved wall is no longer a ring torus or a sphere a cap can be cut \
             against",
        ),
        geom_brep::SectionError::Spent(cap) => unreachable!(
            "{edge:?}: a cap's section with a sphere or a torus is a closed form, which spends \
             no counted work, and {cap}"
        ),
    }
}

/// The moved edge's carrier: its KIND and conventional frame carried
/// from the operand, its position taken from the corner solves. The
/// caller reads both endpoints back onto it and meters the result, and
/// meters its midpoint against both moved surfaces.
#[allow(clippy::too_many_arguments)] // the mint's own inputs, the section read once at the gate
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn mint_carrier<T: Decide>(
    edge: EdgeKey,
    old: &Curve3<T>,
    old_span: (T, T),
    (p_start, p_end): (Point3<T>, Point3<T>),
    charts: (&MovedChart<T>, &MovedChart<T>),
    cone_section: Option<&ConeCapSection<T>>,
    frame: &Frame<T>,
    band: Band,
) -> Result<Curve3<T>, ReplaceFaceError<T>> {
    let (t0_old, _) = old_span;
    let (ca, cb) = charts;
    let refuse = |what: &'static str| ReplaceFaceError::TogetherAxialEdge { edge, what };
    let translate = |delta: Vec3<T>| crate::replace_face::translate_curve(old, delta);
    // A latitude's refusals name the edge and its first chart's move.
    let latitude = (edge, ca.distance);

    // A SEAM is not an intersection of two surfaces — the two are the
    // same surface — so it moves under that chart's OWN offset map.
    //
    // **Every same-surface circle in the LATITUDE posture — centred on
    // the axis, in a plane normal to it — is a latitude circle, and
    // takes the latitude rule whatever its surface is**: a cylinder's
    // or a cone's collinear-vertex ring, a sphere's latitude between
    // two cocircular arcs' walls, a cap plane split by a collinear
    // vertex, a full
    // tube's equator. The posture is decided FIRST, by the one helper
    // every centre-on-axis question here goes through; the arms below
    // are the seams that are NOT latitudes — a generator line, a
    // sphere's great circle, a torus's meridian circle — and each
    // certifies its own posture.
    if ca.old_key == cb.old_key {
        if let Curve3::Circle(seam) = old
            && latitude_posture(frame, seam.frame().axis_line(), band)?.is_none()
        {
            return latitude_circle(latitude, frame, p_start, seam, band);
        }
        return match (&ca.old, old) {
            // A plane's and a cone's offsets are rigid translations, so
            // their seams translate with them.
            (Surface::Plane { .. } | Surface::Cone { .. }, _) => {
                Ok(translate(ca.rigid.unwrap_or_else(|| {
                    unreachable!("a plane's or a cone's offset is a translation of its own kind")
                })))
            }
            // A cylinder's seam is a generator LINE, and the radius
            // change moves it perpendicular to itself, radially — a
            // rigid translation OF THAT LINE even though the surface's
            // own motion is not one.
            (Surface::Cylinder { .. }, Curve3::Line(geom::Line { origin, .. })) => {
                let e = frame.radial(*origin);
                let (e_hat, n) = e.direction_and_length();
                match decide(OffsetAxialRead::SeamRadial, Margin::of(n), band) {
                    Ok(Sign::Positive) => {}
                    Ok(_) => {
                        return Err(refuse(
                            "a cylinder seam standing on the axis has no radial direction to \
                             move along",
                        ));
                    }
                    Err(source) => {
                        return Err(ReplaceFaceError::Escalated {
                            source: source.erased(),
                        });
                    }
                }
                Ok(translate(e_hat * ca.distance))
            }
            // A sphere's seam is a GREAT circle about the sphere's own
            // centre, and the offset is concentric: same centre, same
            // plane, radius moved by the chart's distance. Not a
            // translation, and not pretended to be one.
            (
                Surface::Sphere {
                    frame: sphere_frame,
                    ..
                },
                Curve3::Circle(circle),
            ) => {
                let cc = circle.frame().origin();
                let center = sphere_frame.origin();
                let radius = circle.radius();
                let off = cc.distance(center);
                match decide(OffsetAxialRead::SeamConcentric, Margin::of(off), band) {
                    Ok(Sign::Zero) => moved_seam(circle, radius + ca.distance, band)
                        .map_err(|unmoved| unmoved.refused(edge, ca.distance)),
                    Ok(_) => Err(refuse(
                        "a sphere seam that is not a great circle about the sphere's own centre",
                    )),
                    Err(source) => Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    }),
                }
            }
            // A torus's seam that is no latitude (its equators were
            // taken above) is a MERIDIAN circle, centred on the
            // tube-centre circle `(ρ, h) = (R, h_c)` and moved
            // concentrically about it for the same reason a sphere's
            // is about the sphere's: the mint keeps `center`, `axis`,
            // `major_radius` and `u_ref` and moves only the minor
            // radius, so the tube centre is the datum that does not
            // move. The certificate is one length in the meridian
            // half-plane.
            (
                Surface::Torus {
                    frame: torus_frame,
                    ring,
                    ..
                },
                Curve3::Circle(circle),
            ) => {
                let major_radius = ring.major_radius();
                let cc = circle.frame().origin();
                let center = torus_frame.origin();
                let radius = circle.radius();
                let off = tube_centre_offset(frame, cc, center, major_radius);
                match decide(OffsetAxialRead::SeamMeridian, Margin::of(off), band) {
                    Ok(Sign::Zero) => moved_seam(circle, radius + ca.distance, band)
                        .map_err(|unmoved| unmoved.refused(edge, ca.distance)),
                    Ok(_) => Err(refuse(
                        "a torus seam that is neither a latitude circle nor a meridian circle \
                         about the tube's own centre",
                    )),
                    Err(source) => Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    }),
                }
            }
            _ => Err(refuse(
                "a seam whose curve and surface have no exact offset together",
            )),
        };
    }

    // ---- A rim between a sphere or torus wall and a plane parallel
    // to the axis: the moved pair's own SECTION. ----
    //
    // The cap's stand-off is whatever the offset left it — zero on a
    // partial revolve's meridian cap that holds still, nonzero once a cap is offset off the axis
    // — and the section names the kind: a plane cuts a sphere in a
    // circle, great or small, and a torus in its two meridian circles
    // through the axis or its two spiric ovals beside it. The old
    // carrier supplies only what the section cannot: WHICH of the two
    // torus curves (the side of the plane's trace its midpoint stands
    // on) and the SENSE (its plane normal against the section's).
    let wall_and_cap = match (&ca.constraint, &cb.constraint) {
        (Constraint::Ball { .. } | Constraint::Torus { .. }, Constraint::AxisParallel { .. }) => {
            Some((ca, cb))
        }
        (Constraint::AxisParallel { .. }, Constraint::Ball { .. } | Constraint::Torus { .. }) => {
            Some((cb, ca))
        }
        _ => None,
    };
    // ---- A cone wall and a plane parallel to the axis: the moved
    // pair's own section. Where the moved plane holds the moved apex it
    // is the generator pair, and the line is the one the old edge's
    // middle stands nearer, run the old way; beside the apex it is a
    // hyperbola, and the edge is its arc between the moved corners on
    // the branch the old edge's middle stands beside, minted exactly. ----
    // The gate read this section for every moved cone/cap edge, and
    // hands it here; its presence is the arm's condition.
    if let Some(section) = cone_section.cloned() {
        let (l1, l2) = match section {
            ConeCapSection::Generators(l1, l2) => (l1, l2),
            ConeCapSection::Conic(section) => {
                let conic = |error: geom_brep::ConicArcError| match error {
                    geom_brep::ConicArcError::Escalated(source) => {
                        ReplaceFaceError::Escalated { source }
                    }
                    _ => refuse(
                        "an edge between a cone wall and an axis-parallel cap whose moved \
                         corners do not bound an arc of the moved pair's hyperbola",
                    ),
                };
                let branch = section
                    .branch_at(old.mid_point(old_span.0, old_span.1), band)
                    .map_err(conic)?;
                return branch.arc(p_start, p_end, band).map_err(conic);
            }
            ConeCapSection::Neither => {
                return Err(refuse(
                    "an edge between a cone wall and an axis-parallel cap whose moved cap \
                     touches the moved cone, or misses it",
                ));
            }
        };
        let old_dir = old.eval(old_span.1) - old.eval(old_span.0);
        let q_mid = old.mid_point(old_span.0, old_span.1);
        // Each generator runs along a ruling of the moved cone's squared
        // frame (`PlaneConeSection::ApexLinePair`), never the zero vector,
        // so its distance and its normalized direction need no decision.
        let off = |l: &Curve3<T>| {
            let Some(line) = l.as_line() else {
                unreachable!("{edge:?}: a generator pair is two lines")
            };
            line.distance(q_mid)
        };
        let chosen = match decide(
            OffsetAxialRead::GeneratorSide,
            Margin::of(off(&l2) - off(&l1)),
            band,
        ) {
            Ok(Sign::Positive) => l1,
            Ok(Sign::Negative) => l2,
            Ok(Sign::Zero) => {
                return Err(refuse(
                    "a generator edge whose old middle stands as near one line of the moved \
                     pair as the other",
                ));
            }
            Err(source) => {
                return Err(ReplaceFaceError::Escalated {
                    source: source.erased(),
                });
            }
        };
        let Some(geom::Line { origin, dir }) = chosen.as_line() else {
            unreachable!("{edge:?}: a generator pair is two lines")
        };
        // The sense is a definite sign, levered from below at the old
        // edge's middle, where the two directions are compared.
        let lever = frame
            .region
            .reach_from(old.mid_point(old_span.0, old_span.1))
            .below();
        return match decide(
            OffsetAxialRead::GeneratorSense,
            Margin::levered(old_dir.normalize().dot(dir.get().normalize()), lever),
            band,
        ) {
            Ok(Sign::Positive) => Ok(Curve3::Line(geom::Line { origin, dir })),
            // The reversed direction, `0 − dir` as it was spelled, its
            // zeros positive ([`UnitVec3::reversed`]).
            Ok(Sign::Negative) => Ok(Curve3::line(origin, dir.reversed())),
            Ok(Sign::Zero) => Err(refuse(
                "a generator edge whose moved line stands square to its old one",
            )),
            Err(source) => Err(ReplaceFaceError::Escalated {
                source: source.erased(),
            }),
        };
    }

    if let Some((wall, cap)) = wall_and_cap {
        // Each refusal the section arm can return names its own cause.
        let section_refused = |error| rim_section_refused(edge, error);
        // The section's curves, with the torus's two named by the side
        // of the cap's trace of the axis each stands on: `plus` on the
        // `+a × n` side, for the torus's own axis `a` and the cap's
        // normal `n` (the section's documented placement).
        let (plus, minus) = match &wall.new {
            Surface::Sphere { .. } => {
                match geom_brep::plane_sphere_section(&cap.new, &wall.new, band)
                    .map_err(section_refused)?
                {
                    geom_brep::PlaneSphereSection::Circle(circle) => (circle, None),
                    geom_brep::PlaneSphereSection::TangentPoint(_)
                    | geom_brep::PlaneSphereSection::Empty => {
                        return Err(refuse(
                            "a cap standing tangent to or beyond its sphere wall, whose \
                             section leaves no rim circle",
                        ));
                    }
                }
            }
            // The section reads several decisions off one lever (its fork
            // and the ovals' lean), so it takes one bound: the region from
            // above, about the torus's centre, where its datum is read.
            // Before the frame held a region it took the scope's vertices
            // from the frame's axis point, a bound from below. Its read of
            // both bounds waits on the turn-lever row
            // (`a-turns-lever-is-read-from-below-for-every-caller`).
            _ => match geom_brep::plane_torus_section(
                &cap.new,
                &wall.new,
                frame.region.reach_from(torus_centre(&wall.new)).above(),
                band,
            )
            .map_err(section_refused)?
            {
                geom_brep::PlaneTorusSection::MeridianCircles { c1, c2 } => (c2, Some(c1)),
                geom_brep::PlaneTorusSection::SpiricOvals { s1, s2 } => (s1, Some(s2)),
                geom_brep::PlaneTorusSection::ConcentricCircles { .. }
                | geom_brep::PlaneTorusSection::TangentCircle(_)
                | geom_brep::PlaneTorusSection::Empty => {
                    unreachable!(
                        "{edge:?}: a plane classified parallel to the axis is not normal to it"
                    )
                }
            },
        };
        // Which curve: a sphere's one circle straddles the trace and
        // needs no choosing; of a torus's two, the one the OLD rim's
        // midpoint stands beside — its offset along `a × n` from the
        // torus centre, a metre length, no lever (`±ρ` of the midpoint
        // on a meridian rim, and never less than `R − r` in size).
        let chosen = match (minus, &wall.new, &cap.new) {
            (None, ..) => plus,
            (
                Some(minus),
                Surface::Torus {
                    frame: torus_frame, ..
                },
                Surface::Plane {
                    frame: plane_frame, ..
                },
            ) => {
                let (center, axis) = (torus_frame.origin(), torus_frame.axis());
                let normal = plane_frame.axis();
                let q_mid = old.mid_point(old_span.0, old_span.1);
                let side = axis.cross(normal).dot(q_mid - center);
                match decide(OffsetAxialRead::RimSide, Margin::of(side), band) {
                    Ok(Sign::Positive) => plus,
                    Ok(Sign::Negative) => minus,
                    Ok(Sign::Zero) => {
                        return Err(refuse(
                            "a torus rim whose old midpoint stands on the cap's own trace of \
                             the axis, so neither section curve is named",
                        ));
                    }
                    Err(source) => {
                        return Err(ReplaceFaceError::Escalated {
                            source: source.erased(),
                        });
                    }
                }
            }
            (Some(_), ..) => {
                unreachable!("{edge:?}: two section curves are a plane × torus pair's")
            }
        };
        // The sense: both curves lie in planes parallel to the cap, and
        // each runs counterclockwise about its own plane normal (a
        // circle's `axis`, a spiric's `u_ref`), so the cosine between
        // the two normals says whether the parameter runs the old way.
        // A cosine of unit vectors, levered at the body's extent.
        let normal_of = |c: &Curve3<T>| match c {
            Curve3::Circle(_) | Curve3::Ellipse(_) => c.conic().map(|k| k.axis().normalize()),
            Curve3::Spiric { frame, .. } => {
                let u_ref = frame.u_ref();
                Some(u_ref.normalize())
            }
            Curve3::Line(_) | Curve3::Nurbs(_) | Curve3::Periodic(_) => None,
        };
        let Some(old_normal) = normal_of(old) else {
            return Err(refuse(
                "a rim between a curved wall and a plane parallel to the axis whose curve is not \
                 a flat curve with a direction to carry",
            ));
        };
        let new_normal = normal_of(&chosen)
            .unwrap_or_else(|| unreachable!("{edge:?}: a section curve is a circle or a spiric"));
        // The sense is a definite sign, levered from below at the old
        // rim's middle.
        let lever = frame
            .region
            .reach_from(old.mid_point(old_span.0, old_span.1))
            .below();
        return match decide(
            OffsetAxialRead::RimSense,
            Margin::levered(old_normal.dot(new_normal), lever),
            band,
        ) {
            Ok(Sign::Positive) => Ok(chosen),
            Ok(Sign::Negative) => Ok(chosen.reversed()),
            Ok(Sign::Zero) => Err(refuse(
                "a rim whose old curve's plane is not parallel to its cap's, so its direction \
                 does not carry over",
            )),
            Err(source) => Err(ReplaceFaceError::Escalated {
                source: source.erased(),
            }),
        };
    }

    // Two distinct charts: the carrier keeps its KIND and its
    // conventional frame, and its position is re-solved from the corner
    // solves. The caller reads both endpoints back onto it and meters
    // the result, and meters its midpoint against both moved surfaces.
    match old {
        Curve3::Line(geom::Line { origin, dir }) => {
            // Two moved surfaces that both contain a straight edge move
            // it perpendicular to itself: the direction survives, and
            // the old carrier's `t = 0` anchor is conventional data
            // whose carrying is what keeps an unmoved corner's edge
            // bit-identical.
            //
            // **That is a posture, not a proof, and it is VERIFIED like
            // every other one here**: the caller's endpoint meters and
            // the midpoint-on-surface meter refuse a moved pair that
            // carries no line. A cone and a plane parallel to its axis,
            // the pair whose section leaves the line, take their own
            // section above.
            let delta = geom::Line {
                origin: old.eval(t0_old),
                dir: *dir,
            }
            .offset(p_start);
            Ok(Curve3::line(*origin + delta, *dir))
        }
        Curve3::Circle(circle) => {
            // A LATITUDE circle: coaxial with the body, so its centre
            // stays on the axis and its radius is the corner's own.
            if let Some(what) = latitude_posture(frame, circle.frame().axis_line(), band)? {
                return Err(refuse(what));
            }
            latitude_circle(latitude, frame, p_start, circle, band)
        }
        _ => Err(refuse(
            "an edge between two different surfaces whose curve is neither a line nor a circle",
        )),
    }
}

/// A re-chart refused because an arc this door minted on a cone does not
/// certify at its uniqueness tube, read as the door's own refusal: the
/// re-chart names the edge whose re-description does not certify, and an
/// arc whose plane×cone section states no bounds (C2) owes the tube, so
/// the arc it names refuses as [`ReplaceFaceError::TogetherConicArc`]
/// where the tube decided it could not certify the arc ([`tube_failed`]).
/// Any other refusal stands with its own ending.
fn uncertified_arc<T: Real>(
    error: ReplaceFaceError<T>,
    arcs: &[(EdgeKey, geom_brep::OpenConic)],
) -> ReplaceFaceError<T> {
    let ReplaceFaceError::Op {
        error:
            crate::EulerOpError::DescriptionUncertified {
                edge: crate::EdgeSubject::Keyed(edge),
                error: geom_brep::CertifyError::AnalyticRung3(refusal),
            },
        ..
    } = &error
    else {
        return error;
    };
    if !tube_failed(refusal) {
        return error;
    }
    match arcs.iter().find(|(arc, _)| arc == edge) {
        Some(&(edge, conic)) => ReplaceFaceError::TogetherConicArc { edge, conic },
        None => error,
    }
}

/// **Whether an edge's tube refusal says the tube could not certify the
/// arc**: no enclosure of an operand, every rung's enclosure refused
/// somewhere, a decided sliver or an enclosure left undecided across the band
/// ([`geom_brep::AnalyticRung3Refusal::tube_straddled`]), or a decided
/// one-arc shortfall. A band escalation (`Escalated`, a one-arc proof left undecided) is the
/// input's ambiguity at the tolerance and keeps its own ending, and so
/// do an empty ladder (the extent's recourse), a silent ladder with
/// nothing refused and a degenerate tube, which are no reading of the arc.
fn tube_failed(refusal: &geom_brep::AnalyticRung3Refusal) -> bool {
    use geom_brep::AnalyticRung3Refusal as A;
    use geom_brep::edge_nurbs::TubeRefusal;
    if refusal.tube_straddled() {
        return true;
    }
    match refusal {
        A::NoTubeEnclosure { .. } | A::TubeStraddles { .. } => true,
        A::TubeNotOneArc { cause, .. } => !matches!(
            cause,
            geom_brep::ssi::OneArcRefusal::Undecided(_)
                | geom_brep::ssi::OneArcRefusal::EndUndecided { .. }
        ),
        A::Tube(TubeRefusal::ProbeSilent { refused, .. }) => *refused > 0,
        A::Tube(TubeRefusal::LadderEmpty { .. } | TubeRefusal::Degenerate(_))
        | A::Escalated { .. }
        | A::Limb { .. }
        | A::KernelLimit { .. }
        | A::PastReach { .. }
        | A::Stalled { .. }
        | A::NoOffsetBound { .. }
        | A::CarrierEnclosure(_)
        | A::Unsupported { .. }
        | A::OutsideVocabulary => false,
    }
}

/// The cone wall and the plane parallel to the axis of an edge between
/// the two, in that order.
fn cone_and_cap<'c, T: Real>(
    ca: &'c MovedChart<T>,
    cb: &'c MovedChart<T>,
) -> Option<(&'c MovedChart<T>, &'c MovedChart<T>)> {
    match (&ca.constraint, &cb.constraint) {
        (Constraint::Generator { .. }, Constraint::AxisParallel { .. }) => Some((ca, cb)),
        (Constraint::AxisParallel { .. }, Constraint::Generator { .. }) => Some((cb, ca)),
        _ => None,
    }
}

/// **The moved cone wall's section with its moved cap**, read over the
/// old edge's region.
#[derive(Clone)]
enum ConeCapSection<T: Real> {
    /// The generator pair the moved cap cuts where it holds the moved
    /// apex.
    Generators(Curve3<T>, Curve3<T>),
    /// The hyperbola it cuts beside the apex, in closed form.
    Conic(geom_brep::OpenConicSection<T>),
    /// The moved cap touches the moved cone, or misses it.
    Neither,
}

/// The moved cone wall's section with its moved cap, read over the old
/// edge's region.
///
/// # Errors
///
/// [`ReplaceFaceError::Escalated`] where the section's pose is in band,
/// and [`ReplaceFaceError::TogetherAxialEdge`] where the section refuses
/// the moved cone as an operand.
fn cone_cap_section<T: Decide>(
    edge: EdgeKey,
    cone: &MovedChart<T>,
    cap: &MovedChart<T>,
    reach: &geom_brep::Reach<T>,
    band: Band,
) -> Result<ConeCapSection<T>, ReplaceFaceError<T>> {
    let section = geom_brep::plane_cone_section(&cap.new, &cone.new, reach, band).map_err(
        |error| match error {
            geom_brep::SectionError::Escalated(margin) => ReplaceFaceError::Escalated {
                source: margin.reading(),
            },
            geom_brep::SectionError::Spent(cap) => unreachable!(
                "{edge:?}: a plane's section with a cone is a closed form, which spends no \
                 counted work, and {cap}"
            ),
            geom_brep::SectionError::ApexStandOff(_)
            | geom_brep::SectionError::WrongLane { .. }
            | geom_brep::SectionError::DegenerateOperand { .. }
            | geom_brep::SectionError::ConeAtTheBand { .. }
            | geom_brep::SectionError::RoutesToGeneralRung { .. }
            | geom_brep::SectionError::NoRegion { .. }
            | geom_brep::SectionError::CoincidentSurfaces
            | geom_brep::SectionError::Carrier(_)
            | geom_brep::SectionError::Size { .. }
            | geom_brep::SectionError::Spiric(_)
            | geom_brep::SectionError::Pinched { .. }
            | geom_brep::SectionError::Unordered { .. }
            | geom_brep::SectionError::NoMarch { .. }
            | geom_brep::SectionError::Unaccounted { .. } => ReplaceFaceError::TogetherAxialEdge {
                edge,
                what: "an edge between a cone wall and an axis-parallel cap whose moved \
                           cone the section refuses as an operand",
            },
        },
    )?;
    Ok(match section {
        geom_brep::PlaneConeSection::ApexLinePair { l1, l2 } => ConeCapSection::Generators(l1, l2),
        geom_brep::PlaneConeSection::OpenConic(section) => ConeCapSection::Conic(section),
        _ => ConeCapSection::Neither,
    })
}

/// A circle centre's distance from the tube-centre circle `(ρ, h) =
/// (R, h_c)` in the meridian half-plane — the comparand a torus seam's
/// meridian posture is decided on (`OffsetAxialRead::SeamMeridian`).
fn tube_centre_offset<T: Real>(
    frame: &Frame<T>,
    centre: Point3<T>,
    tube_centre: Point3<T>,
    major_radius: T,
) -> T {
    Vec3::new(
        frame.radial(centre).norm() - major_radius,
        frame.station(centre) - frame.station(tube_centre),
        T::zero(),
    )
    .norm()
}

/// A ring torus's centre, the point its section's datum is read at:
/// its axis line's origin.
fn torus_centre<T: Real>(torus: &Surface<T>) -> Point3<T> {
    torus
        .axis_line()
        .unwrap_or_else(|| unreachable!("the rim's wall was read a ring torus"))
        .origin
}

/// **Whether a profile line `n·(ρ, h) = c` crosses the axis at a
/// height**: its axial component `n.1` decided nonzero, levered at the
/// scope's reach from the frame's axis point, where the profile's
/// coordinates are read. A Positive is divided by (`h = c / n.1`), so
/// the reach is read from below.
fn pole_station<T: Decide>(n1: T, frame: &Frame<T>, band: Band) -> Result<Sign, Indeterminate> {
    let lever = frame.region.reach_from(frame.axis.origin).below();
    decide(
        OffsetAxialRead::PoleStation,
        Margin::levered(n1.abs(), lever),
        band,
    )
    .map_err(Escalation::erased)
}

/// **Does `p` stand on the axis?** The one door for that question —
/// a surface's centre, origin or apex at classification, a circle's
/// centre at the carrier mint — so it has one predicate name and one
/// distribution. The quantity is `p`'s distance from the axis, a
/// LENGTH in metres, and it is metered as one: the frame's extent
/// levers the dimensionless sines here (a normal's misalignment), not
/// a length that already carries its own scale.
fn centre_on_axis<T: Decide>(
    frame: &Frame<T>,
    p: Point3<T>,
    band: Band,
) -> Result<bool, Indeterminate> {
    Ok(matches!(
        decide(
            OffsetAxialRead::Centre,
            Margin::of(frame.radial(p).norm()),
            band
        )
        .map_err(Escalation::erased)?,
        Sign::Zero
    ))
}

/// **Is a circle in the LATITUDE posture** — centred on the axis, in a
/// plane normal to it? `None` when it is; otherwise the predicate that
/// failed, in the words a carrier refusal uses. A sphere's great-circle
/// seam is centred on the axis too, and it is the plane that tells
/// the two apart.
fn latitude_posture<T: Decide>(
    frame: &Frame<T>,
    axis: geom::Line<T>,
    band: Band,
) -> Result<Option<&'static str>, ReplaceFaceError<T>> {
    let geom::Line {
        origin: center,
        dir: axis,
    } = axis;
    let escalated = |source| ReplaceFaceError::Escalated { source };
    if !centre_on_axis(frame, center, band).map_err(escalated)? {
        return Ok(Some(
            "a circular edge between two charts whose centre is off the axis",
        ));
    }
    // The tilt is levered by the scope's reach from the circle's centre.
    // A Zero names the posture held. Any other sign is acted on as well:
    // the rim reader refuses it, and the seam reader goes on to the seams
    // that are not latitudes, where a sphere's mints a great circle. So
    // the reach is read at both bounds and acted on where they agree, a
    // straddle escalating under `OffsetAxialRead::LatitudeTiltStraddle`.
    let tilt = axis.get().normalize().cross(frame.axis.dir.get()).norm();
    match crate::validate::decide_levered(
        (
            OffsetAxialRead::LatitudeTilt,
            OffsetAxialRead::LatitudeTiltStraddle,
        ),
        tilt,
        frame.region.reach_from(center),
        band,
    ) {
        Ok(Sign::Zero) => Ok(None),
        Ok(_) => Ok(Some(
            "a circle centred on the axis whose plane is not normal to it",
        )),
        Err(source) => Err(escalated(source.erased())),
    }
}

/// **The latitude rule**: a circle in the latitude posture keeps its
/// normal's sign and its `u_ref` — conventional data, which keeps the
/// parameterization's sense — and takes the moved corner's own station
/// and radius. The posture is [`latitude_posture`]'s to decide; this
/// is only the mint.
///
/// The radius is a norm, minted ([`geom_core::Size::new`]): a corner on
/// the axis is a circle collapsed to a point
/// ([`ReplaceFaceError::MovedCircleCollapses`]), and a corner with no
/// finite station is past the range
/// ([`ReplaceFaceError::MovedCircleBeyondRange`]), each at the move
/// `distance`. A corner whose station is not a number has a radius of no
/// sign, which escalates as a moved circle's radius does
/// ([`crate::replace_face::moved_radius`], `ReplaceFaceRead::MovedRadius`), and
/// is never told as past the range.
fn latitude_circle<T: Decide>(
    (edge, distance): (EdgeKey, T),
    frame: &Frame<T>,
    p_start: Point3<T>,
    seam: &geom::Circle<T>,
    band: Band,
) -> Result<Curve3<T>, ReplaceFaceError<T>> {
    let norm = frame.radial(p_start).norm();
    let radius = geom_core::Size::new(norm).map_err(|refusal| match refusal {
        geom_core::SizeRefusal::Zero { .. } => {
            ReplaceFaceError::MovedCircleCollapses { edge, distance }
        }
        // Poison decides no sign: the moved radius's own decision reads
        // it, and escalates.
        geom_core::SizeRefusal::NaN => match crate::replace_face::moved_radius(norm, band) {
            Err(unmoved) => unmoved.refused(edge, distance),
            Ok(_) => unreachable!("a radius of poison decides no sign"),
        },
        refusal => ReplaceFaceError::MovedCircleBeyondRange {
            edge,
            distance,
            refusal,
        },
    })?;
    Ok(Curve3::Circle(
        seam.centred_at(frame.axis.foot(p_start)).concentric(radius),
    ))
}

/// The seam circle concentric with `seam` at its moved `radius`
/// ([`geom::Circle::concentric`]), the radius decided first
/// ([`crate::replace_face::moved_radius`]); [`Unmoved::Collapses`] where
/// it is decided not positive.
fn moved_seam<T: Decide>(
    seam: &geom::Circle<T>,
    radius: T,
    band: Band,
) -> Result<Curve3<T>, Unmoved> {
    let radius = crate::replace_face::moved_radius(radius, band)?;
    Ok(Curve3::Circle(seam.concentric(radius)))
}

/// The parameter `t` of an end of `carrier`, metered against the
/// moved corner `p` it was minted to: [`param_on`]'s agreement read on
/// an end that needs no reading.
fn end_agrees<T: Decide>(
    carrier: &Curve3<T>,
    t: T,
    p: Point3<T>,
    edge: EdgeKey,
    band: Band,
) -> Result<T, ReplaceFaceError<T>> {
    let gap = carrier.eval(t).distance(p);
    match decide(OffsetAxialRead::EdgeAgreement, Margin::of(gap), band) {
        Ok(Sign::Zero) => Ok(t),
        Ok(_) => Err(ReplaceFaceError::TogetherEdgeDisagreement { edge, gap }),
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: source.erased(),
        }),
    }
}

/// The moved endpoint's parameter on the moved carrier, with the point
/// VERIFIED onto it — the check that two independent corner solves
/// agree about the edge between them.
///
/// **One rule for every carrier kind**, keyed on the NEW carrier alone.
/// The old point `q` is read onto the new carrier first, near its old
/// parameter — on a carrier whose frame the door carried (a line, a
/// latitude circle, a seam) that is the old parameter itself, turn and
/// all, and on one minted afresh (a section curve, which may change
/// kind) it is the old point's own place in the new parameter. The
/// moved point `p` is then read from that anchor — on a circle as the
/// angle between the two points' rays about its centre, on a spiric
/// within a half turn of it — so what is re-derived is only the
/// motion; which way round the two ends make a window is
/// [`forward_window`]'s.
///
/// **The first read starts on the near half of the turn.** A periodic
/// read is an `atan2` about a guess, cut opposite it, and a fresh
/// carrier's frame can put the old parameter's point opposite `q` —
/// where an interval read straddles the cut and is poison. So the
/// guess is the old parameter or the one a half turn on, whichever
/// names the point nearer `q` (`OffsetAxialRead::EdgeAnchor`, a difference
/// of metre distances). An equal pair keeps the old parameter, as `q`
/// then stands a quarter turn from both and neither read is near its
/// cut; an undecided one escalates.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn param_on<T: Decide>(
    carrier: &Curve3<T>,
    t_old: T,
    q: Point3<T>,
    p: Point3<T>,
    edge: EdgeKey,
    band: Band,
) -> Result<T, ReplaceFaceError<T>> {
    let unread = || ReplaceFaceError::TogetherAxialEdge {
        edge,
        what: "its kind of curve has no exact offset here",
    };
    let guess = match carrier {
        Curve3::Circle(..) | Curve3::Spiric { .. } => {
            let across = t_old + T::pi();
            let lead = carrier.eval(across).distance(q) - carrier.eval(t_old).distance(q);
            match decide(OffsetAxialRead::EdgeAnchor, Margin::of(lead), band) {
                Ok(Sign::Negative) => across,
                Ok(Sign::Zero | Sign::Positive) => t_old,
                Err(source) => {
                    return Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    });
                }
            }
        }
        Curve3::Line(_) | Curve3::Ellipse(..) | Curve3::Nurbs(_) | Curve3::Periodic(_) => t_old,
    };
    let read = carrier.param_near(q, guess).ok_or_else(unread)?;
    // On a carried frame the read IS the old parameter, and a second
    // evaluation at it would only add the carrier's own rounding (a
    // circle's `sin π`), so a read decided equal to it is it — metered
    // at the speed's ceiling, so the two are one point in metres.
    let anchor = match param_speeds(carrier) {
        Some((_, ceiling)) => match decide(
            OffsetAxialRead::EdgeCarried,
            Margin::metered_sup(read - t_old, ceiling),
            band,
        ) {
            Ok(Sign::Zero) => t_old,
            Ok(_) => read,
            Err(source) => {
                return Err(ReplaceFaceError::Escalated {
                    source: source.erased(),
                });
            }
        },
        None => read,
    };
    let t = match carrier {
        // A circle's motion is the angle between the two points' rays
        // about its own centre, read off the points themselves.
        Curve3::Circle(the_circle @ geom::Circle { .. }) => {
            let frame = the_circle.frame();
            let (center, axis) = (frame.origin(), frame.axis());
            let n = UnitVec3::squared(axis);
            let axis_line = geom::Line {
                origin: center,
                dir: n,
            };
            let ray = |x: Point3<T>| axis_line.offset(x);
            let (a, b) = (ray(q), ray(p));
            // atan2: turn — the angle between two directions, atan2(cross, dot)
            anchor + a.cross(b).dot(n.get()).atan2(a.dot(b))
        }
        _ => carrier.param_near(p, anchor).ok_or_else(unread)?,
    };
    let gap = carrier.eval(t).distance(p);
    match decide(OffsetAxialRead::EdgeAgreement, Margin::of(gap), band) {
        Ok(Sign::Zero) => Ok(t),
        Ok(_) => Err(ReplaceFaceError::TogetherEdgeDisagreement { edge, gap }),
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: source.erased(),
        }),
    }
}

/// The end of a moved edge's window, on the turn nearest the old one.
///
/// [`param_on`] reads each end within a half turn of its own anchor, so
/// on a periodic carrier the two reads can land a period apart — a rim
/// between a torus's two equators has one end on the inner equator,
/// where a spiric's minor angle is `±π` by the sign of a zero. The
/// carrier runs the old one's way (the door carries the frame, or the
/// rim mint decides the sense), so the window keeps the old one's turn:
/// its span is taken a whole number of periods from the read one,
/// nearest the old span ([`keep_turn`], the rule an arc's re-authored
/// sweep keeps in [`reauthor`]). A read span already nearest the old
/// one is returned as read. The span is then DECIDED forward — an arc
/// of the carrier in metres, metered at the speed's floor, so a span
/// decided forward is one in metres — and one that cannot be told from
/// zero is no edge.
fn forward_window<T: Decide>(
    carrier: &Curve3<T>,
    old_span: (T, T),
    t0: T,
    t1: T,
    edge: EdgeKey,
    band: Band,
) -> Result<T, ReplaceFaceError<T>> {
    let speeds = param_speeds(carrier);
    let t1 = match speeds {
        Some((floor, ceiling)) => {
            let old = old_span.1 - old_span.0;
            let kept = keep_turn(old, t1 - t0, floor, edge, band)?;
            // Zero or a whole number of turns, so never near the band.
            match decide(
                OffsetAxialRead::EdgeTurn,
                Margin::metered_sup(kept - (t1 - t0), ceiling),
                band,
            ) {
                Ok(Sign::Zero) => t1,
                Ok(_) => t0 + kept,
                Err(source) => {
                    return Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    });
                }
            }
        }
        None => t1,
    };
    let span = t1 - t0;
    let margin = match speeds {
        Some((floor, _)) => Margin::metered(span, floor),
        None => Margin::of(span),
    };
    match decide(OffsetAxialRead::EdgeWindow, margin, band) {
        Ok(Sign::Positive) => Ok(t1),
        Ok(Sign::Zero | Sign::Negative) => Err(ReplaceFaceError::MovedCornersPass {
            edge,
            used_up: None,
        }),
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: source.erased(),
        }),
    }
}

/// A periodic carrier's speed bounds `(floor, ceiling)` in metres per
/// radian, [`geom::carrier_speed::speed_range`]'s on the kinds the axial
/// offset moves an arc of: a circle's radius both ways, a spiric's minor
/// radius to its whole-period bound. A decision whose Zero admits — two
/// reads are one point — levers at the ceiling; one whose Positive
/// admits — a span is forward — at the floor, so each errs
/// conservative. `None` for a line, whose parameter is a length, and for
/// an ellipse or a spline, whose windows here decide unlevered.
fn param_speeds<T: SpanLocate>(carrier: &Curve3<T>) -> Option<(InfSpeed<T>, SupSpeed<T>)> {
    match carrier {
        Curve3::Circle(..) | Curve3::Spiric { .. } => {
            Some(geom::carrier_speed::speed_range(carrier))
        }
        Curve3::Line(_) | Curve3::Ellipse(..) | Curve3::Nurbs(_) | Curve3::Periodic(_) => None,
    }
}

/// **The turn-keeping rule**: a re-read sweep `read` of a periodic
/// carrier, taken the whole number of turns from it that lands nearest
/// the `old` sweep it replaces — the moved edge keeps the old one's
/// side of every cut. Shared by [`forward_window`] and an arc's
/// re-authored sweep in [`reauthor`].
///
/// The number of turns is decided as structure
/// ([`geom_brep::Period::decide`]): sign decisions at the half-turn
/// marks of `read − old`, metered at `rate` ([`Margin::metered`]), so
/// it is a literal at every scalar, and [`forward_window`]'s
/// `OffsetAxialRead::EdgeTurn` reads `kept − read` as the constant it is. A mark decided either way admits
/// a turn, so the rate is the carrier's speed FLOOR ([`param_speeds`]'
/// rule for a decision whose sign admits); an arc's re-authored sweep
/// meters at its circle's radius.
///
/// **Why a miss refuses rather than reading both branches** (as
/// `chart_region`'s fold and `solid_contain`'s torus walk do): the two
/// branches astride a mark keep two forward spans a whole turn apart,
/// two different moved edges, so no answer is shared to keep.
///
/// # Errors
///
/// - [`ReplaceFaceError::Escalated`] where a mark is in band.
/// - [`ReplaceFaceError::TogetherAxialEdge`] where a mark decides Zero.
///   A mark decides Zero where
///   `read` sits half a turn from `old`, and everywhere on a carrier
///   whose slowest speed is under the band per half turn: there no turn
///   is told from the next.
fn keep_turn<T: Decide>(
    old: T,
    read: T,
    rate: InfSpeed<T>,
    edge: EdgeKey,
    band: Band,
) -> Result<T, ReplaceFaceError<T>> {
    let (gap, period) = (read - old, geom_brep::Period::angle());
    match period
        .decide(
            OffsetAxialRead::KeepTurn,
            gap,
            |g| Margin::metered(g, rate),
            band,
        )
        .map_err(|stop| stop.miss)
    {
        Ok(k) => Ok(old + (gap - period.times(k))),
        Err(geom_brep::BranchMiss::Undecided(source)) => {
            Err(ReplaceFaceError::Escalated { source })
        }
        Err(geom_brep::BranchMiss::OnMark(_)) => Err(ReplaceFaceError::TogetherAxialEdge {
            edge,
            what: "a moved edge's re-read sweep cannot be told a turn of its carrier from the \
                       old one: it sits half a turn out, or the carrier is too slow for half a \
                       turn to clear the band",
        }),
    }
}

/// A point's signed distance to a moved surface, in meters — the
/// residual every surface verification here reads. Each arm is a
/// projection of a metre vector onto a unit direction, or a Euclidean
/// norm minus a radius.
fn surface_residual<T: Real>(surface: &Surface<T>, p: Point3<T>, frame: &Frame<T>) -> T {
    match surface {
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            geom::plane_offset(origin, normal, p)
        }
        Surface::Cylinder { radius, .. } => frame.radial(p).norm() - radius.get(),
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            p.distance(center) - radius.get()
        }
        // The double cone's elevation about the frame's own axis line
        // (`frame.axis.dir` is the cone's axis up to sign, and the
        // double-cone reading is symmetric in it).
        Surface::Cone {
            frame: carrier_frame,
            half_angle,
            ..
        } => {
            let apex = carrier_frame.origin();
            geom_brep::cone_elevation(
                geom::Line {
                    origin: apex,
                    dir: frame.axis.dir,
                },
                half_angle.get(),
                None,
                p,
            )
        }
        // The torus's own meridian distance, in the same `(ρ, h)`
        // half-plane the corner solve works in. Without it the
        // edge-on-surface meter would read `zero` on every torus chart
        // and certify an edge it never measured.
        Surface::Torus {
            frame: carrier_frame,
            ring,
            ..
        } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let center = carrier_frame.origin();
            let rho = frame.radial(p).norm();
            let h = frame.station(p) - frame.station(center);
            Vec3::new(rho - major_radius, h, T::zero()).norm() - minor_radius
        }
        // No edge is moved with a spindle sheet (the offset door mints
        // none), and the meter answers poison rather than a zero that
        // would certify an edge it never measured.
        Surface::Spindle { .. } => geom_core::poison(),
        _ => T::zero(),
    }
}

/// A mapped description re-authored in its own sketch plane from the
/// endpoints the corner solves put it between.
///
/// A SEGMENT is written afresh, whole, between the two points: a LINE
/// takes them, and an ARC takes them, the moved carrier itself (its
/// centre and radius), and the included angle the points subtend at
/// that centre — the offset of a meridian arc is concentric, so the
/// centre is the datum that does not move and the sweep is what the
/// endpoints say it is, on the turn of the edge it replaces: the
/// subtended angle is read nearest the turn that edge covers (the
/// segment's sweep times its range's span), so a half turn (a
/// pole-to-pole meridian) keeps its side of the atan2 cut. A POINT's
/// trajectory — extruded along a vector, or revolved about an axis —
/// is the same trajectory of the moved point: the vector and the axis
/// are the operand's own conventional data and are carried. A revolved
/// point's axis is this door's axis, so its rotation of the moved
/// corner IS the moved latitude circle; what an offset can move is
/// where on that circle each end stands. A moved meridian cap stops
/// containing the axis and turns the corner on it out of its old
/// sketch plane, so each end's out-of-plane coordinate — a length — is
/// decided: an end still in its plane keeps its azimuth, and an end
/// turned out of it moves its end of the sweep range by the turn over
/// the angle, the placement staying as built. A start turned onto its
/// own azimuth and still out of the plane — a sketch plane that does
/// not contain the axis — refuses typed. Refuses also an arc
/// whose moved carrier is no circle to subtend at, and an ellipse arc,
/// whose offset is no ellipse.
fn reauthor<T: Decide>(
    mapped: geom_brep::MappedCurve<T>,
    carrier: &Curve3<T>,
    ends: (Point3<T>, Point3<T>),
    edge: EdgeKey,
    band: Band,
) -> Result<geom_brep::MappedCurve<T>, ReplaceFaceError<T>> {
    let refuse = |what: &'static str| ReplaceFaceError::TogetherAxialEdge { edge, what };
    let (p_start, p_end) = ends;
    let range = mapped.range;
    Ok(match mapped.source {
        geom_brep::MappedSource::PlacedSegment { segment, place } => {
            let inv = place.inverse();
            let flat = |p: Point3<T>| {
                let q = inv.transform_point(p);
                geom_core::Point2::new(q.x, q.y)
            };
            let (a, b) = (flat(p_start), flat(p_end));
            geom_brep::MappedCurve::whole(geom_brep::MappedSource::PlacedSegment {
                segment: match segment {
                    geom_brep::SketchSegment::Line(_) => geom_brep::SketchSegment::Line(
                        geom_brep::SketchLine::through(a, b)
                            .map_err(|r| ReplaceFaceError::declared_line(r, edge))?,
                    ),
                    // The curve a fixed distance from an ellipse is no
                    // ellipse, so no moved carrier can be one.
                    geom_brep::SketchSegment::Ellipse { .. } => {
                        return Err(refuse("a sketch ellipse arc, whose offset is no ellipse"));
                    }
                    geom_brep::SketchSegment::Arc { arc: was, .. } => {
                        let Curve3::Circle(circle) = carrier else {
                            return Err(refuse(
                                "a sketch arc with no moved circle to be redrawn about",
                            ));
                        };
                        let radius = circle.radius();
                        #[expect(
                            clippy::disallowed_methods,
                            reason = "a reporter into a centre-form format: a sketch arc written back is an `Arc2` about its centre"
                        )]
                        let centre = flat(circle.centre().coordinates());
                        #[expect(
                            clippy::disallowed_methods,
                            reason = "a decision on the circle's stored centre (the turn the arc keeps, `keep_turn`), owed a reading through the position (work/conic/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
                        )]
                        let about = flat(circle.frame().origin());
                        let (u, v) = (a - about, b - about);
                        let covered = range.span().map_or(was.sweep, |span| was.sweep * span);
                        geom_brep::SketchSegment::Arc {
                            a,
                            b,
                            arc: Arc2 {
                                // atan2: turn — the angle between two directions, atan2(cross, dot)
                                centre,
                                radius,
                                sweep: keep_turn(
                                    covered,
                                    u.perp_dot(v).atan2(u.dot(v)),
                                    InfSpeed::new(radius),
                                    edge,
                                    band,
                                )?,
                            },
                        }
                    }
                },
                place,
            })
        }
        geom_brep::MappedSource::ExtrudedPoint { place, vec, .. } => {
            // Each moved end's station `u` along the whole strut, `p =
            // place(point) + vec·u`: its height off the sketch plane
            // over the vector's own. An end still at its station keeps
            // it, decided on the height it would be off by — a length;
            // a moved one shifts its end of the range by that height
            // over the rise.
            let inv = place.inverse();
            let rise = inv.transform_vec(vec).z;
            match decide(OffsetAxialRead::ReauthorRise, Margin::of(rise), band) {
                Ok(Sign::Positive | Sign::Negative) => {}
                Ok(Sign::Zero) => {
                    return Err(refuse(
                        "an extruded point whose extrusion vector lies in its own sketch \
                         plane, so no station along it is read",
                    ));
                }
                Err(source) => {
                    return Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    });
                }
            }
            let shift_as = |name: OffsetAxialRead, p: Point3<T>, station: Option<T>| {
                let height = inv.transform_point(p).z;
                let off = match station {
                    None => height,
                    Some(u) => height - rise * u,
                };
                match decide(name, Margin::of(off), band) {
                    Ok(Sign::Zero) => Ok(None),
                    Ok(_) => Ok(Some(off / rise)),
                    Err(source) => Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    }),
                }
            };
            let range = range.moved(
                shift_as(
                    OffsetAxialRead::ReauthorExtrudeStart,
                    p_start,
                    range.start(),
                )?,
                shift_as(
                    OffsetAxialRead::ReauthorExtrudeEnd,
                    p_end,
                    Some(range.at(T::one())),
                )?,
            );
            let q = inv.transform_point(match range.start() {
                None => p_start,
                Some(u) => p_start - vec * u,
            });
            geom_brep::MappedCurve {
                source: geom_brep::MappedSource::ExtrudedPoint {
                    point: geom_core::Point2::new(q.x, q.y),
                    place,
                    vec,
                },
                range,
            }
        }
        geom_brep::MappedSource::RevolvedPoint {
            place, axis, angle, ..
        } => {
            // A corner read on the sketch plane turned `theta` about
            // the axis: turned back on its offset from the axis, then
            // through `place⁻¹` — `place` itself at a whole sweep's
            // exact start. A moved start is read on its own plane
            // turned by the measured turn, and its range moves by that
            // turn over the angle.
            let inv = place.inverse();
            let read = |theta: Option<T>, p: Point3<T>| {
                inv.transform_point(match theta {
                    None => p,
                    Some(theta) => geom_core::Affine3::rotate_point_about_axis(
                        axis.origin,
                        axis.dir.get(),
                        -theta,
                        p,
                    ),
                })
            };
            let turn_as = |name, theta: Option<T>, s: T, moved: Point3<T>| {
                azimuth_turn_as(
                    name,
                    read(theta, moved).z,
                    axis,
                    mapped.eval(s),
                    moved,
                    band,
                )
            };
            let start = range.start().map(|u| u * angle);
            let start_turn = turn_as(OffsetAxialRead::ReauthorPlane, start, T::zero(), p_start)?;
            let end_turn = turn_as(
                OffsetAxialRead::ReauthorEnd,
                Some(range.at(T::one()) * angle),
                T::one(),
                p_end,
            )?;
            let read_at = match (start, start_turn) {
                (start, None) => start,
                (None, Some(phi)) => Some(phi),
                (Some(start), Some(phi)) => Some(start + phi),
            };
            let range = range.moved(
                start_turn.map(|phi| phi / angle),
                end_turn.map(|phi| phi / angle),
            );
            let q = read(read_at, p_start);
            if start_turn.is_some() {
                match decide(OffsetAxialRead::ReauthorAzimuth, Margin::of(q.z), band) {
                    Ok(Sign::Zero) => {}
                    Ok(_) => {
                        return Err(refuse(
                            "a revolved point's moved corner stands out of its family's sketch \
                             plane even turned to its own azimuth, so no rotation of the sketch \
                             point passes through it",
                        ));
                    }
                    Err(source) => {
                        return Err(ReplaceFaceError::Escalated {
                            source: source.erased(),
                        });
                    }
                }
            }
            geom_brep::MappedCurve {
                source: geom_brep::MappedSource::RevolvedPoint {
                    point: geom_core::Point2::new(q.x, q.y),
                    place,
                    axis,
                    angle,
                },
                range,
            }
        }
    })
}

/// How far about the axis a revolved point's end moved: `None` when the
/// moved corner still stands in that end's own sketch plane (`off`, its
/// out-of-plane coordinate there, a length, decided under `name`), and
/// otherwise the signed turn about `axis` from the old corner's
/// azimuth to the moved one's.
fn azimuth_turn_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    off: T,
    geom::Line { origin, dir }: geom::Line<T>,
    old: Point3<T>,
    moved: Point3<T>,
    band: Band,
) -> Result<Option<T>, ReplaceFaceError<T>> {
    match decide(name, Margin::of(off), band) {
        Ok(Sign::Zero) => Ok(None),
        Ok(_) => {
            let a = UnitVec3::squared(dir.get());
            let axis_line = geom::Line { origin, dir: a };
            let radial = |p: Point3<T>| axis_line.offset(p);
            let (from, to) = (radial(old), radial(moved));
            // atan2: turn — the angle between two directions, atan2(cross, dot)
            Ok(Some(a.get().dot(from.cross(to)).atan2(from.dot(to))))
        }
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: N::erase(source),
        }),
    }
}

/// A point read as the vector from the origin — the form `n̂·x` needs.
fn vec_of<T: Real>(p: Point3<T>) -> Vec3<T> {
    Vec3::new(p.x, p.y, p.z)
}

/// A plane surface's stored normal and origin.
fn plane_of<T: Real>(s: &Surface<T>) -> Option<(Vec3<T>, Point3<T>)> {
    match s {
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            Some((normal, origin))
        }
        _ => None,
    }
}

/// Which side of a station a corner stands on, DECIDED: a corner
/// exactly at a cone's apex station or a sphere's equator has no side,
/// and answering one anyway is how a branch gets guessed.
fn side_of<T: Decide>(
    x: T,
    vertex: VertexKey,
    what: &'static str,
    band: Band,
) -> Result<T, ReplaceFaceError<T>> {
    match decide(OffsetAxialRead::Side, Margin::of(x), band).map(Sign::nonzero) {
        Ok(Some(side)) => Ok(side.unit()),
        Ok(None) => Err(ReplaceFaceError::TogetherAxialCorner {
            vertex,
            surfaces: 0,
            what,
        }),
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: source.erased(),
        }),
    }
}

/// `x` clamped into `[-1, 1]` — the guard on a cosine the caller's own
/// separation meter has already certified.
fn clamp_unit<T: Real>(x: T) -> T {
    x.max(-T::one()).min(T::one())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::test_support_fixtures::geometric_cube;

    /// **A cone arc's tube refusal reads as the door's own only where the
    /// tube could not certify the arc** ([`tube_failed`]): each refusal
    /// handed to [`uncertified_arc`] on an edge the door minted, which
    /// becomes [`ReplaceFaceError::TogetherConicArc`] or stands as handed.
    /// Red if a band escalation, an empty or silent-unrefused ladder, or
    /// a degenerate tube is folded into the conic arc's not-yet, or if a
    /// refused tube, a decided sliver or an escalation on an enclosure
    /// that holds zero is not; and the edge must be one the
    /// door minted.
    #[test]
    fn a_cone_arcs_tube_refusal_is_the_doors_own_only_where_the_tube_failed() {
        use geom_brep::AnalyticRung3Refusal as A;
        use geom_brep::edge_nurbs::TubeRefusal;
        use geom_brep::recourse::Refused;
        use geom_brep::ssi::OneArcRefusal;
        use geom_core::{Indeterminate, MarginDiag};
        let undecided = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: Some(geom_brep::SectionLimbRead::TubeOneArc.erased()),
            terminal_sliver: false,
        };
        let straddle = Refused::Negative {
            margin: MarginDiag::value(-1e-3),
        };
        let rows = [
            (
                "no enclosure",
                A::NoTubeEnclosure {
                    operand: SurfaceKind::Cone,
                },
                true,
            ),
            (
                "every rung refused",
                A::Tube(TubeRefusal::ProbeSilent {
                    rungs: 3,
                    refused: 3,
                }),
                true,
            ),
            (
                "a decided sliver",
                A::TubeStraddles {
                    verdict: straddle,
                    boxes: 4,
                    stop: None,
                },
                true,
            ),
            (
                "a decided one-arc shortfall",
                A::TubeNotOneArc {
                    rungs: 1,
                    cause: OneArcRefusal::Short,
                },
                true,
            ),
            (
                "an undecided one-arc proof",
                A::TubeNotOneArc {
                    rungs: 1,
                    cause: OneArcRefusal::Undecided(undecided),
                },
                false,
            ),
            (
                "an undecided one-arc end",
                A::TubeNotOneArc {
                    rungs: 1,
                    cause: OneArcRefusal::EndUndecided {
                        end: 0,
                        cause: undecided,
                    },
                },
                false,
            ),
            (
                "a tube escalation",
                A::Escalated {
                    operand: None,
                    limb: geom_brep::Rung3Limb::Tube,
                    cause: undecided,
                },
                false,
            ),
            (
                "a tube escalation on an enclosure that holds zero",
                A::Escalated {
                    operand: None,
                    limb: geom_brep::Rung3Limb::Tube,
                    cause: Indeterminate {
                        margin: MarginDiag::enclosure(-1e-3, 1e-3),
                        predicate: Some(
                            geom_brep::SectionLimbRead::TubeTransversalityStraddle.erased(),
                        ),
                        ..undecided
                    },
                },
                true,
            ),
            (
                "a tube escalation on an undecided end of its enclosure",
                A::Escalated {
                    operand: None,
                    limb: geom_brep::Rung3Limb::Tube,
                    cause: Indeterminate {
                        predicate: Some(
                            geom_brep::SectionLimbRead::TubeTransversalityStraddleEnd.erased(),
                        ),
                        ..undecided
                    },
                },
                true,
            ),
            (
                "an in-band clearance's escalation",
                A::Escalated {
                    operand: None,
                    limb: geom_brep::Rung3Limb::Tube,
                    cause: Indeterminate {
                        predicate: Some(geom_brep::SectionLimbRead::TubeTransversality.erased()),
                        ..undecided
                    },
                },
                false,
            ),
            (
                "an empty ladder",
                A::Tube(TubeRefusal::LadderEmpty {
                    extent: 1e-9,
                    floor: 1e-8,
                }),
                false,
            ),
            (
                "a silent ladder with nothing refused",
                A::Tube(TubeRefusal::ProbeSilent {
                    rungs: 3,
                    refused: 0,
                }),
                false,
            ),
        ];
        let arc = EdgeKey::default();
        let arcs = [(arc, geom_brep::OpenConic::Hyperbola)];
        for (name, refusal, conic) in rows {
            let refused = |edge| ReplaceFaceError::<f64>::Op {
                edge: None,
                error: crate::EulerOpError::DescriptionUncertified {
                    edge: crate::EdgeSubject::Keyed(edge),
                    error: geom_brep::CertifyError::AnalyticRung3(refusal),
                },
            };
            let got = uncertified_arc(refused(arc), &arcs);
            assert_eq!(
                matches!(got, ReplaceFaceError::TogetherConicArc { .. }),
                conic,
                "{name}: {got:?}"
            );
        }
        let other = uncertified_arc(
            ReplaceFaceError::<f64>::Op {
                edge: None,
                error: crate::EulerOpError::DescriptionUncertified {
                    edge: crate::EdgeSubject::Keyed(EdgeKey::default()),
                    error: geom_brep::CertifyError::AnalyticRung3(A::NoTubeEnclosure {
                        operand: SurfaceKind::Cone,
                    }),
                },
            },
            &[],
        );
        assert!(
            matches!(other, ReplaceFaceError::Op { .. }),
            "an edge the door did not mint stands: {other:?}"
        );
    }

    /// The unit cube re-charted as a quarter-revolve wedge about `z`:
    /// `x = 0` and `y = 0` contain the axis, the caps are normal to it,
    /// and the `x = 1` and `y = 1` walls sit on one coaxial cylinder.
    fn quarter_wedge() -> Body<f64> {
        let cube = geometric_cube::<f64>(Tol::witness());
        let mut body = cube.body;
        let wall = body.add_surface(Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        });
        for side in [cube.mefs[2].face, cube.mefs[3].face] {
            body.get_face_mut(side).expect("a cube wall").surface = wall;
        }
        body
    }

    /// [`solve_pairs`] over synthetic profiles about a circle of radius 1
    /// centred at `(ρ, h) = (10, 0)`, one arm of `arm`.
    fn pairs(
        profiles: &[Profile<f64>],
        arm: f64,
    ) -> Result<Option<(f64, f64)>, ReplaceFaceError<f64>> {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let arms = [LeverBounds::Exact(geom_core::test_support::fixture_lever(
            arm,
        ))];
        solve_pairs(profiles, &arms, (10.0, 0.0), VertexKey::default(), band)
    }

    /// **A half-turn rim's arms are its reach from the corner.** At a
    /// half-disc cap's corner (radius 1) the arc reaches the diameter 2
    /// from its own end, and so does the chord the line edge runs: the
    /// arc length (`π`) is no read of either. Red where the circle arm
    /// reads its arc length or its chord from anywhere but the corner.
    #[test]
    fn a_half_turn_rims_corner_arms_are_its_reach_from_the_corner() {
        let (body, _, end) = crate::test_support_fixtures::half_disc_cap(0.0, Tol::witness());
        let vertex = body
            .vertices
            .keys()
            .find(|&v| {
                body.resolve_vertex_point(v, crate::live::Proven)
                    .distance(end)
                    < 1e-12
            })
            .expect("the cap's corner at the arc's end");
        let arms: Vec<(f64, f64)> = corner_arms(&body, vertex)
            .unwrap()
            .into_iter()
            .map(|arm| (arm.below().length(), arm.above().length()))
            .collect();
        assert_eq!(arms.len(), 2, "the corner's two edges: {arms:?}");
        for arm in arms {
            assert!(
                (arm.0 - 2.0).abs() < 1e-12 && (arm.1 - 2.0).abs() < 1e-12,
                "an arm off the reach 2 from either side: {arm:?}"
            );
        }
    }

    /// **An ellipse rim's corner arms are produced between two bounds**,
    /// which the Between rows below hand the consumers directly: the
    /// oblique wall's rim (`oblique_rim_wall`, `φ = 0.5`) is a closed
    /// ellipse on one vertex, its major end, whose cover is not its own,
    /// so each arm is `Between`. From below, the samples' reach takes
    /// in the far major end, `2/cos φ` away; from above, the cover's far
    /// distance is no shorter. Red where `corner_arms` reads an inexact
    /// cover as `Exact`, or loses either bound.
    #[test]
    fn an_ellipse_rims_corner_arms_are_known_between_two_bounds() {
        let phi: f64 = 0.5;
        let (body, _, vertex) = crate::test_support_fixtures::oblique_rim_wall(phi);
        let arms = corner_arms(&body, vertex).unwrap();
        assert!(!arms.is_empty(), "the rim's vertex has its arms");
        let reach = 2.0 / phi.cos();
        for arm in arms {
            let LeverBounds::Between { below, above } = arm else {
                panic!("an ellipse arm read exact: {arm:?}");
            };
            let (below, above) = (below.length(), above.length());
            assert!(
                (below - reach).abs() < 1e-9 && above >= below,
                "the arm between {below} and {above}, its reach {reach}"
            );
        }
    }

    /// **The corner's transversality acts on its Zero** (the review of the
    /// arc-length arm): a station line `ρ = 11 − δ` against the unit
    /// profile circle, `δ = 8·10⁻¹²`, its transversality `4·10⁻⁶`, under
    /// the band `(10⁻⁵, 10⁻⁴)`. Levered at the half-turn rim's reach from
    /// its corner (2, [`corner_arms`]) it reads Zero, and the pair answers
    /// its tangent foot; levered at the rim's arc length (`π`) it reads in
    /// band and the solve escalates. So the lever is the reach, read from
    /// both sides (exact on a circle), not a bound from one. Red where the
    /// arm is the arc length.
    #[test]
    fn a_tangent_corner_answers_its_foot_at_the_rims_reach() {
        let band = Band::new(1e-5, 1e-4).unwrap();
        let delta = 8e-12;
        let pair = [station(11.0 - delta), CIRCLE];
        let (body, _, end) = crate::test_support_fixtures::half_disc_cap(0.0, Tol::witness());
        let vertex = body
            .vertices
            .keys()
            .find(|&v| {
                body.resolve_vertex_point(v, crate::live::Proven)
                    .distance(end)
                    < 1e-12
            })
            .expect("the cap's corner at the arc's end");
        let arms = corner_arms(&body, vertex).unwrap();
        let foot = solve_pairs(&pair, &arms, (11.0, 4e-6), VertexKey::default(), band)
            .unwrap()
            .expect("the tangent pair answers its foot");
        assert!(
            (foot.0 - (11.0 - delta)).abs() < 1e-9 && foot.1.abs() < 1e-9,
            "the foot on the station line: {foot:?}"
        );
        let arc_length = [LeverBounds::Exact(geom_core::test_support::fixture_lever(
            core::f64::consts::PI,
        ))];
        assert!(
            matches!(
                solve_pairs(&pair, &arc_length, (11.0, 4e-6), VertexKey::default(), band),
                Err(ReplaceFaceError::Escalated { .. })
            ),
            "at the arc length the transversality is in band"
        );
    }

    /// **Where the profile curve is wider than the edges, the tangent
    /// foot answers a corner four zero bands off both roots**
    /// (`axial-corner-tangent-foot-answers-several-bands-off-its-roots`,
    /// the review's band). The station line `ρ = 11 − δ`, `δ = 8·10⁻¹²`,
    /// against the unit profile circle, at an arm of `0.2` under the band
    /// `(10⁻⁶, 10⁻⁵)`: the transversality `4·10⁻⁶` reads Zero over the
    /// arm, and the pair answers its foot `(11 − δ, 0)`. The true roots
    /// are `(11 − δ, ±√(2δ − δ²))`, each `4·10⁻⁶ = 4ε` from the foot. The
    /// foot lies on the station line and `δ` off the circle, inside the
    /// band of both curves. The row pins what is served; the issue holds
    /// what is owed.
    #[test]
    fn a_wide_profiles_tangent_foot_stands_four_bands_off_its_roots() {
        let band = Band::new(1e-6, 1e-5).unwrap();
        let delta: f64 = 8e-12;
        let pair = [station(11.0 - delta), CIRCLE];
        let arm = [LeverBounds::Exact(geom_core::test_support::fixture_lever(
            0.2,
        ))];
        let foot = solve_pairs(&pair, &arm, (11.0, 4e-6), VertexKey::default(), band)
            .unwrap()
            .expect("the tangent pair answers its foot");
        let h = (2.0 * delta - delta * delta).sqrt();
        let off = |root: (f64, f64)| (foot.0 - root.0).hypot(foot.1 - root.1) / band.zero();
        let (up, down) = (off((11.0 - delta, h)), off((11.0 - delta, -h)));
        assert!(
            (3.9..4.1).contains(&up) && (3.9..4.1).contains(&down),
            "the foot {foot:?} stands {up}ε and {down}ε off the roots"
        );
        let off_circle = ((foot.0 - 10.0).hypot(foot.1) - 1.0).abs();
        assert!(
            (foot.0 - (11.0 - delta)).abs() < 1e-12 && off_circle < band.zero(),
            "the foot within the band of both curves: {foot:?}, {off_circle} off the circle"
        );
    }

    const CIRCLE: Profile<f64> = Profile::Circle {
        rho_c: 10.0,
        h_c: 0.0,
        r: 1.0,
    };

    /// A station line `ρ = c`.
    const fn station(c: f64) -> Profile<f64> {
        Profile::Line { n: (1.0, 0.0), c }
    }

    /// An arm known only between `below` and `above`, as a corner edge
    /// whose cover is not its own (an ellipse, a spiric, a spline) reads.
    fn between(below: f64, above: f64) -> LeverBounds<f64> {
        LeverBounds::Between {
            below: geom_core::test_support::fixture_lever(below),
            above: geom_core::test_support::fixture_lever(above),
        }
    }

    /// **A corner whose arm is known only between two bounds decides
    /// its transversality at both, and escalates where they disagree.**
    /// The station line `ρ = 11 − 8·10⁻¹²` against the unit profile
    /// circle has transversality `4·10⁻⁶`; under the band `(10⁻⁵, 10⁻⁴)`
    /// an arm between 2 and 50 reads it Zero from below and definite
    /// from above. Acting on either alone answers (the foot, or the
    /// branch root); together they straddle the band
    /// (`OffsetAxialRead::CornerStraddle`). Red where the corner reads one
    /// bound.
    #[test]
    fn a_corner_arm_between_two_bounds_straddles_where_they_disagree() {
        let band = Band::new(1e-5, 1e-4).unwrap();
        let pair = [station(11.0 - 8e-12), CIRCLE];
        let got = solve_pairs(
            &pair,
            &[between(2.0, 50.0)],
            (11.0, 4e-6),
            VertexKey::default(),
            band,
        );
        assert!(
            matches!(&got, Err(ReplaceFaceError::Escalated { source })
                if source.predicate == Some(OffsetAxialRead::CornerStraddle.erased())),
            "the two bounds straddle the band: {got:?}"
        );
    }

    /// **The cap pair's typed refusal is a claim of Zero, read from
    /// above.** Two meridian caps whose cross-section normals stand
    /// `5·10⁻¹⁰` apart, under the band `(10⁻⁹, 10⁻⁸)`, with an arm
    /// between 1 and 100: Zero from below, definite from above. The
    /// refusal ("their planes are parallel") is owed only where the arm
    /// from above reads Zero too; here the two straddle and the sine
    /// escalates. Red where the cap pair reads one bound.
    #[test]
    fn a_cap_pairs_refusal_is_read_at_both_bounds() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let s: f64 = 5e-10;
        let frame = Frame {
            axis: geom::Line {
                origin: Point3::origin(),
                dir: geom_core::UnitVec3::exact_z(),
            },
            region: ScopeRegion {
                cover: geom::cover::Cover::segment(
                    Point3::new(-1.0, 0.0, 0.0),
                    Point3::new(1.0, 0.0, 0.0),
                ),
                vertices: vec![Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
            },
        };
        let caps = (
            (Vec3::new(1.0, 0.0, 0.0), 0.0),
            (Vec3::new(s.cos(), s.sin(), 0.0), 0.0),
        );
        let got = cap_pair_corner(
            VertexKey::default(),
            2,
            (10.0, 0.0),
            &CIRCLE,
            caps,
            &[between(1.0, 100.0)],
            &frame,
            band,
        );
        assert!(
            matches!(&got, Err(ReplaceFaceError::Escalated { source })
                if source.predicate == Some(OffsetAxialRead::CapPairStraddle.erased())),
            "the cap pair's sine straddles the band: {got:?}"
        );
    }

    /// **The planar door takes each arm from below.** Three planes whose
    /// normals' triple product is `5·10⁻¹⁰`, under the band
    /// `(10⁻⁹, 10⁻⁸)`, with an arm between 1 and 100: the planar solve
    /// claims a corner only on a definite transversality, which the arm
    /// from below does not read, so it refuses. Red where the planar
    /// door is handed the arm from above.
    #[test]
    fn the_planar_corner_takes_each_arm_from_below() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let s: f64 = 5e-10;
        let plane = |n: Vec3<f64>, u: Vec3<f64>| Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), n, u),
        };
        let chart = |surface: Surface<f64>| MovedChart {
            old_key: SurfaceKey::default(),
            old: surface.clone(),
            new: surface,
            distance: 0.0,
            constraint: Constraint::Station(0.0),
            rigid: None,
        };
        let charts = [
            chart(plane(Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0))),
            chart(plane(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0))),
            chart(plane(
                Vec3::new(s.cos(), 0.0, s.sin()),
                Vec3::new(0.0, 1.0, 0.0),
            )),
        ];
        let at: Vec<&MovedChart<f64>> = charts.iter().collect();
        let frame = Frame {
            axis: geom::Line {
                origin: Point3::origin(),
                dir: geom_core::UnitVec3::exact_z(),
            },
            region: ScopeRegion {
                cover: geom::cover::Cover::segment(
                    Point3::new(-1.0, 0.0, 0.0),
                    Point3::new(1.0, 0.0, 0.0),
                ),
                vertices: vec![Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
            },
        };
        let got = solve_corner(
            VertexKey::default(),
            Point3::origin(),
            &at,
            (&[between(1.0, 100.0)], &[]),
            &frame,
            band,
        );
        assert!(
            matches!(&got, Err(ReplaceFaceError::TogetherCorner { .. })),
            "no triple resolves the corner at the arm from below: {got:?}"
        );
    }

    /// **Only a stated touch keeps its azimuth.** A plane that cuts a unit
    /// cylinder at a shallow angle stands half an `ε` off the old corner,
    /// so it reads zero at the old azimuth while its ruling on the wall
    /// stands five `ε` round. The corner belongs on that ruling. Red where
    /// the azimuth is carried wherever it reads zero.
    #[test]
    fn a_shallow_cut_is_not_carried_at_its_old_azimuth() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (angle, off): (f64, f64) = (0.1, 0.5e-9);
        let here = Point3::new(1.0, 0.0, 0.0);
        let m = Vec3::new(angle.cos(), angle.sin(), 0.0);
        let chart = |surface: Surface<f64>, constraint| MovedChart {
            old_key: SurfaceKey::default(),
            old: surface.clone(),
            new: surface,
            distance: 0.0,
            constraint,
            rigid: None,
        };
        let plane = |n: Vec3<f64>, u: Vec3<f64>| Surface::Plane {
            frame: geom::Frame::new(here, n, u),
        };
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let charts = [
            chart(wall, Constraint::Wall(1.0)),
            chart(
                plane(Vec3::unit_z(), Vec3::unit_x()),
                Constraint::Station(0.0),
            ),
            chart(
                plane(m, Vec3::unit_z()),
                Constraint::AxisParallel {
                    m,
                    c: angle.cos() - off,
                },
            ),
        ];
        let at: Vec<&MovedChart<f64>> = charts.iter().collect();
        let frame = Frame {
            axis: geom::Line {
                origin: Point3::origin(),
                dir: geom_core::UnitVec3::exact_z(),
            },
            region: ScopeRegion {
                cover: geom::cover::Cover::segment(Point3::origin(), here),
                vertices: vec![Point3::origin(), here],
            },
        };
        let arms = [between(1.0, 1.0)];
        let p = solve_corner(VertexKey::default(), here, &at, (&arms, &[]), &frame, band).unwrap();
        // The plane falls `sin(angle)` per unit of azimuth there.
        assert!((p.y + off / angle.sin()).abs() < 1e-14, "{:e}", p.y);
    }

    /// **The pair ladders' order** (the ladder's rule over the fan):
    /// - a tangent foot later in the fan answers past an earlier tangency
    ///   in band (red under a rule that kept the first of either);
    /// - a pair whose conditioning is in band refuses ahead of any foot;
    /// - and a later pair that resolves answers past it (red under a
    ///   rule that returned on the first conditioning in band).
    #[test]
    fn the_corner_pairs_climb_the_ladder() {
        // `ρ = 11 − 5e-9` grazes the circle in band, `ρ = 11` touches it.
        let grazing = [station(11.0 - 5e-9), CIRCLE, station(11.0)];
        assert_eq!(
            pairs(&grazing, 1e-6).map_err(|e| format!("{e:?}")),
            Ok(Some((11.0, 0.0))),
            "the later foot answers past the tangency in band"
        );
        // `ρ = 10` crosses the circle square, its conditioning in band at
        // an arm of 5e-9; `ρ = 11` touches it.
        let kept = [station(10.0), CIRCLE, station(11.0)];
        assert!(
            matches!(pairs(&kept, 5e-9), Err(ReplaceFaceError::Escalated { .. })),
            "a conditioning in band refuses ahead of the foot: {:?}",
            pairs(&kept, 5e-9)
        );
        // `ρ = 10` against a line crossing it at a sine of 0.05 is in band
        // at an arm of 1e-7; against `h = 0`, square, it resolves.
        let (s, c) = (0.05_f64, (1.0 - 0.05_f64 * 0.05).sqrt());
        let resolving = [
            station(10.0),
            Profile::Line {
                n: (c, s),
                c: 10.0 * c,
            },
            Profile::Line {
                n: (0.0, 1.0),
                c: 0.0,
            },
        ];
        assert_eq!(
            pairs(&resolving, 1e-7).map_err(|e| format!("{e:?}")),
            Ok(Some((10.0, 0.0))),
            "a later pair resolves past the conditioning in band"
        );
    }

    /// A torn record is not a verdict: a dangling point or surface on a
    /// face in scope panics naming the record, rather than reading as a
    /// silent `false` that would pick `shell`'s general branch.
    #[test]
    fn is_axial_panics_on_a_torn_record_rather_than_answering_not_axial() {
        use crate::entity::GeomRef;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let wedge = quarter_wedge();
        assert!(
            matches!(is_axial(&wedge, band), Ok(true)),
            "the untorn wedge is axial"
        );

        let mut body = wedge.clone();
        let (vertex, _) = body.vertices().next().expect("a vertex");
        let dead = body.add_point(Point3::new(0.0, 0.0, 0.0));
        body.points.remove(dead);
        body.get_vertex_mut(vertex).unwrap().point = dead;
        let report = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
            let _ = is_axial(&body, band);
        }));
        let premise = format!(
            "{}'s point names {}, which does not resolve",
            EntityId::Vertex(vertex),
            GeomRef::Point(dead)
        );
        assert!(report.contains(&premise), "a torn point: {report}");

        // The first curved chart is the seed, so tearing it is the case
        // a skip would answer from the next chart or as all-planar.
        let mut body = wedge;
        let (face, f) = body
            .faces()
            .find(|(_, f)| matches!(body.get_surface(f.surface), Ok(Surface::Cylinder { .. })))
            .map(|(k, f)| (k, f.surface))
            .expect("a wall on the cylinder");
        let dead = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        });
        body.surfaces.remove(dead);
        body.get_face_mut(face).unwrap().surface = dead;
        assert_ne!(f, dead);
        let report = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
            let _ = is_axial(&body, band);
        }));
        let premise = format!(
            "{}'s surface names {}, which does not resolve",
            EntityId::Face(face),
            GeomRef::Surface(dead)
        );
        assert!(
            report.contains(&premise) && report.contains(crate::live::NAMES_ONLY_LIVE),
            "a torn surface: {report}"
        );
    }

    /// A body with no face names nothing that revolves: a definite
    /// `false`, not a refusal.
    #[test]
    fn is_axial_answers_false_on_a_faceless_body() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        assert!(matches!(is_axial(&Body::<f64>::new(), band), Ok(false)));
    }

    use geom_core::test_support::RawEnds as _;
    use geom_core::{Affine3, Interval};

    /// A revolve rim at `at` over a whole turn — the placed point
    /// `at + (2, 2, 0)`, one metre off a `+z` axis through `at + (1, 2, 0)`
    /// — at the scalar `lift` builds.
    fn rim<T: Decide>(at: [f64; 3], lift: impl Fn(f64) -> T) -> geom_brep::MappedCurve<T> {
        let [x, y, z] = at;
        geom_brep::MappedCurve::whole(geom_brep::MappedSource::RevolvedPoint {
            point: geom_core::Point2::new(lift(2.0), lift(2.0)),
            place: Affine3::translation(Vec3::new(lift(x), lift(y), lift(z))),
            axis: geom::Line {
                origin: Point3::new(lift(1.0 + x), lift(2.0 + y), lift(z)),
                dir: geom_core::UnitVec3::exact_z(),
            },
            angle: lift(core::f64::consts::TAU),
        })
    }

    /// A rim on a tilted placement: the sketch plane shifted to `at`
    /// and then turned 0.7 rad about `(0.2, 1, −0.4)` through the
    /// origin, so its frame is no coordinate frame; the axis runs
    /// through the sketch point `(0.5, 1)` along the in-plane `(1, 0.4)`,
    /// and the rim sweeps 1.9 rad about it.
    fn tilted_rim<T: Decide>(at: [f64; 3], lift: impl Fn(f64) -> T) -> geom_brep::MappedCurve<T> {
        let place = Affine3::rotation_about_axis(
            Point3::new(lift(0.0), lift(0.0), lift(0.0)),
            Vec3::new(lift(0.2), lift(1.0), lift(-0.4)),
            lift(0.7),
        ) * Affine3::translation(Vec3::new(lift(at[0]), lift(at[1]), lift(at[2])));
        geom_brep::MappedCurve::whole(geom_brep::MappedSource::RevolvedPoint {
            point: geom_core::Point2::new(lift(2.0), lift(2.0)),
            place,
            axis: geom::Line {
                origin: place.transform_point(Point3::new(lift(0.5), lift(1.0), lift(0.0))),
                // `(1, 0.4, 0)` over its length, lifted, then turned by the
                // rigid `place`.
                dir: {
                    let len = 1.16_f64.sqrt();
                    geom_core::UnitVec3::checked(Vec3::new(1.0 / len, 0.4 / len, 0.0))
                        .fixture_at(&lift)
                        .through_isometry(place.linear)
                        .0
                },
            },
            angle: lift(1.9),
        })
    }

    /// An `f64` rim lifted to `Interval` scalar by scalar, so every
    /// input is an exact point and the widths a row reads are the
    /// arithmetic's own.
    fn lifted(mapped: geom_brep::MappedCurve<f64>) -> geom_brep::MappedCurve<Interval> {
        let geom_brep::MappedCurve {
            source:
                geom_brep::MappedSource::RevolvedPoint {
                    point,
                    place,
                    axis,
                    angle,
                    ..
                },
            ..
        } = mapped
        else {
            panic!("a revolved point");
        };
        let iv = Interval::from_f64;
        let p3 = |p: Point3<f64>| Point3::new(iv(p.x), iv(p.y), iv(p.z));
        let v3 = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
        geom_brep::MappedCurve::whole(geom_brep::MappedSource::RevolvedPoint {
            point: geom_core::Point2::new(iv(point.x), iv(point.y)),
            place: Affine3::from_parts(
                geom_core::Mat3::from_cols(
                    v3(place.linear.c0),
                    v3(place.linear.c1),
                    v3(place.linear.c2),
                ),
                v3(place.translation),
            ),
            axis: geom::Line {
                origin: p3(axis.origin),
                dir: axis.dir.fixture_at(iv),
            },
            angle: iv(angle),
        })
    }

    /// The parts of a revolved point, for the rows to rebuild main's
    /// composed reading from.
    struct Rim<T: Real> {
        point: geom_core::Point2<T>,
        place: Affine3<T>,
        axis: geom::Line<T>,
        angle: T,
    }

    fn parts<T: Decide>(mapped: geom_brep::MappedCurve<T>) -> Rim<T> {
        let geom_brep::MappedCurve {
            source:
                geom_brep::MappedSource::RevolvedPoint {
                    point,
                    place,
                    axis,
                    angle,
                    ..
                },
            ..
        } = mapped
        else {
            panic!("a revolved point");
        };
        Rim {
            point,
            place,
            axis,
            angle,
        }
    }

    /// The placed sketch point, read straight off the placement.
    fn placed<T: Decide>(rim: &Rim<T>) -> Point3<T> {
        rim.place
            .transform_point(Point3::new(rim.point.x, rim.point.y, T::zero()))
    }

    /// `mapped` re-authored between `p_start` and its own unmoved end
    /// sample.
    fn reauthored<T: Decide>(
        mapped: geom_brep::MappedCurve<T>,
        p_start: Point3<T>,
        band: Band,
    ) -> geom_brep::MappedCurve<T> {
        let carrier = Curve3::line(
            Point3::new(T::zero(), T::zero(), T::zero()),
            geom_core::UnitVec3::exact_x(),
        );
        reauthor(
            mapped,
            &carrier,
            (p_start, mapped.eval(T::one())),
            EdgeKey::default(),
            band,
        )
        .expect("the rim re-authors")
    }

    /// `rim`'s placed point turned `theta` about its own axis — a start
    /// corner an offset moved round the axis.
    fn turned<T: Decide>(rim: &Rim<T>, theta: T) -> Point3<T> {
        Affine3::rotate_point_about_axis(rim.axis.origin, rim.axis.dir.get(), theta, placed(rim))
    }

    /// The turn main read off a moved start: the azimuth about the axis
    /// from the radial of its start sample — the placed point under the
    /// rotation by `0·angle` — to the corner's.
    fn main_turn<T: Decide>(rim: &Rim<T>, corner: Point3<T>) -> T {
        let a = rim.axis.dir.get().normalize();
        let radial = |p: Point3<T>| {
            let v = p - rim.axis.origin;
            v - a * v.dot(a)
        };
        let start = Affine3::rotation_about_axis(
            rim.axis.origin,
            rim.axis.dir.get(),
            T::zero() * rim.angle,
        )
        .transform_point(placed(rim));
        let (from, to) = (radial(start), radial(corner));
        a.dot(from.cross(to)).atan2(from.dot(to))
    }

    /// Main's reading of a start turned by `phi`: the turn composed into
    /// the placement and the corner read back through that composite.
    fn composed_reading<T: Decide>(rim: &Rim<T>, phi: T, p: Point3<T>) -> (Point3<T>, Affine3<T>) {
        let plane =
            Affine3::rotation_about_axis(rim.axis.origin, rim.axis.dir.get(), phi) * rim.place;
        (plane.inverse().transform_point(p), plane)
    }

    fn width(e: Interval) -> f64 {
        e.hi() - e.lo()
    }

    /// The band the f64 and exact-corner rows decide at.
    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }
    const NEAR: [f64; 3] = [0.0, 0.0, 3.0];
    const FAR: [f64; 3] = [1000.0, -700.0, 300.0];
    const FARTHER: [f64; 3] = [1.0e5, 3.0e4, -2.0e4];

    /// **An unmoved start stores what its placement reads, and nothing
    /// else.** A rim whose start corner did not move keeps its whole
    /// range, and its sketch point is `place⁻¹` of the corner — at
    /// `Interval` bit for bit what that one map gives, so an exact
    /// corner on a translated placement stores width 0, near and a
    /// thousand metres out, and a tilted placement's corner pays only
    /// its own inverse. Turning the corner back through `I − R(−0)`
    /// first stored an ulp of the coordinates each side (6.7e-16 near,
    /// 2.3e-13 far), and through `R(0)·place` the rotation's diagonal
    /// enclosure (3.1e-14 near, 1.1e-11 far).
    #[test]
    fn an_unmoved_revolved_point_stores_what_its_placement_reads() {
        for at in [NEAR, FAR] {
            for (shape, mapped) in [
                ("translated", rim(at, Interval::from_f64)),
                ("tilted", tilted_rim(at, Interval::from_f64)),
            ] {
                let rim = parts(mapped);
                let corner = placed(&rim);
                let geom_brep::MappedCurve {
                    source: geom_brep::MappedSource::RevolvedPoint { point, angle, .. },
                    range,
                } = reauthored(mapped, corner, band())
                else {
                    panic!("a revolved point re-authors as one");
                };
                let read = rim.place.inverse().transform_point(corner);
                let bits = |e: Interval| (e.lo().to_bits(), e.hi().to_bits());
                assert_eq!(
                    (bits(point.x), bits(point.y)),
                    (bits(read.x), bits(read.y)),
                    "{shape} at {at:?}: the unmoved start stored {point:?}, not place⁻¹ of \
                     its corner {read:?}"
                );
                assert!(
                    range.start().is_none() && range.span().is_none(),
                    "{shape} at {at:?}: an unmoved rim's range moved: {range:?}"
                );
                assert_eq!(
                    bits(angle),
                    bits(Interval::from_f64(if shape == "tilted" {
                        1.9
                    } else {
                        core::f64::consts::TAU
                    })),
                    "{shape} at {at:?}: an unmoved rim's angle moved"
                );
                if shape == "translated" {
                    let stored = width(point.x).max(width(point.y));
                    assert!(
                        stored == 0.0,
                        "at {at:?} the exact corner re-authored to a sketch point {stored:e} wide"
                    );
                }
            }
        }
    }

    /// At `f64` an unmoved rim re-authors to its own data bit for bit:
    /// the whole range, the angle, and the point read straight off the
    /// placement.
    #[test]
    fn an_unmoved_revolved_point_reauthors_bit_for_bit_at_f64() {
        for at in [NEAR, FAR] {
            let mapped = rim(at, |x| x);
            let geom_brep::MappedCurve {
                source: geom_brep::MappedSource::RevolvedPoint { point, angle, .. },
                range,
            } = reauthored(mapped, placed(&parts(mapped)), band())
            else {
                panic!("a revolved point re-authors as one");
            };
            assert_eq!(
                (point.x.to_bits(), point.y.to_bits()),
                (2.0f64.to_bits(), 2.0f64.to_bits()),
                "at {at:?} the re-authored point moved: {point:?}"
            );
            assert_eq!(
                (angle.to_bits(), range.start(), range.span()),
                (core::f64::consts::TAU.to_bits(), None, None),
                "at {at:?} the re-authored sweep moved: {angle:e} over {range:?}"
            );
        }
    }

    /// **A turned start on a tilted far placement stores its sketch
    /// point within a few ulps of the coordinates of exact.** At `f64`,
    /// over 200 turns in `[−3, 3]`, the stored point is carried forward
    /// at `Interval` — placed, then turned by the `φ` re-authoring read,
    /// from the same `f64` data — and that enclosure's far endpoint
    /// bounds its distance from the corner, which is exact data. The
    /// placement is rigid, so that distance is the stored point's
    /// error. The turn is checked against the stored range's start over
    /// the angle, to a few ulps of the turn. Measured (an upper bound,
    /// the reference's own width included): 4.5e-13 at 1e3 and
    /// 4.4e-11 at 1e5, four and three ulps of the coordinates, under a
    /// five-ulp bar. A corner read back through the composite
    /// `(R(φ)·place)⁻¹` stores a point 9 and 6 ulps off, past it at both.
    #[test]
    fn a_turned_start_on_a_tilted_far_placement_stores_within_ulps_of_the_exact_read_back() {
        let iv = Interval::from_f64;
        for at in [FAR, FARTHER] {
            let mapped = tilted_rim(at, |x| x);
            let rim = parts(mapped);
            let lift = |p: Point3<f64>| Point3::new(iv(p.x), iv(p.y), iv(p.z));
            let place = rim.place;
            let place_iv = Affine3::from_parts(
                place.linear.map(iv),
                Vec3::new(
                    iv(place.translation.x),
                    iv(place.translation.y),
                    iv(place.translation.z),
                ),
            );
            let (q, n) = (rim.axis.origin, rim.axis.dir);
            let (mut ours, mut composite) = (0.0f64, 0.0f64);
            for k in 0..200 {
                let theta = -3.0 + 6.0 * f64::from(k) / 199.0;
                let corner = turned(&rim, theta);
                let a = n.get().normalize();
                let radial = |p: Point3<f64>| {
                    let v = p - q;
                    v - a * v.dot(a)
                };
                let (from, to) = (radial(mapped.eval(0.0)), radial(corner));
                let phi = a.dot(from.cross(to)).atan2(from.dot(to));
                let geom_brep::MappedCurve {
                    source: geom_brep::MappedSource::RevolvedPoint { point, angle, .. },
                    range,
                } = reauthored(mapped, corner, band())
                else {
                    panic!("a revolved point re-authors as one");
                };
                let read = range.start().expect("a turned start moves its range") * angle;
                assert!(
                    (read - phi).abs() <= 4.0 * f64::EPSILON * phi.abs().max(1.0),
                    "at {at:?}, turn {theta}: re-authoring read the turn {read}, not {phi}"
                );
                // The stored point carried forward exactly, enclosed:
                // placed, then turned by `φ`, at `Interval` from the
                // same `f64` data. The placement is rigid, so its
                // distance from the corner is the stored point's error.
                let off = |x: f64, y: f64| {
                    let f = Affine3::rotate_point_about_axis(
                        lift(q),
                        Vec3::new(iv(n.get().x), iv(n.get().y), iv(n.get().z)),
                        iv(phi),
                        place_iv.transform_point(Point3::new(iv(x), iv(y), iv(0.0))),
                    );
                    [(corner.x, f.x), (corner.y, f.y), (corner.z, f.z)]
                        .into_iter()
                        .map(|(c, r)| (c - r.lo()).abs().max((r.hi() - c).abs()))
                        .fold(0.0, f64::max)
                };
                ours = ours.max(off(point.x, point.y));
                let (main, _) = composed_reading(&rim, phi, corner);
                composite = composite.max(off(main.x, main.y));
            }
            let scale = at.iter().fold(0.0f64, |m, c| m.max(c.abs()));
            let ulp = scale.next_up() - scale;
            println!(
                "at {at:?}: stored point within {ours:e} of exact ({:.1} ulps), composite \
                 read-back {composite:e} ({:.1} ulps)",
                ours / ulp,
                composite / ulp
            );
            assert!(
                ours <= 5.0 * ulp,
                "at {at:?} a turned start stored a point {ours:e} from the exact read-back, \
                 over five ulps of the coordinates ({ulp:e} each; the composite read-back \
                 is {composite:e} off)"
            );
        }
    }

    /// **At `Interval` a turned start stores a thousand times tighter
    /// than composing the turn into the placement.** On the tilted far
    /// placement, at four turns, the stored sketch point is 2.3e-11 to
    /// 3.9e-11 wide, the turn's width times the radius, where the
    /// composite `(R(φ)·place)⁻¹` reads the same corner 3.5e-7 to
    /// 5.2e-7 wide, the turn's width times the coordinates. The corner
    /// is read at the ordinary band: its out-of-plane coordinate, read
    /// on the turned offset, fits inside it, where the composite's does
    /// not and the re-authoring escalates.
    #[test]
    fn a_turned_start_on_a_tilted_far_placement_stores_far_tighter_than_composing() {
        let iv = Interval::from_f64;
        for at in [FAR] {
            let mapped = lifted(tilted_rim(at, |x| x));
            let rim = parts(mapped);
            for theta in [0.3, 1.7, -1.1, -2.9] {
                let corner = turned(&rim, iv(theta));
                let geom_brep::MappedCurve {
                    source: geom_brep::MappedSource::RevolvedPoint { point, .. },
                    ..
                } = reauthored(mapped, corner, band())
                else {
                    panic!("a revolved point re-authors as one");
                };
                let (q, _) = composed_reading(&rim, main_turn(&rim, corner), corner);
                let ours = width(point.x).max(width(point.y));
                let main = width(q.x).max(width(q.y));
                println!("at {at:?}, turn {theta}: stored width {ours:e}, composed {main:e}");
                assert!(
                    ours <= 1e-3 * main,
                    "at {at:?} a start turned {theta} stored a point {ours:e} wide, over a \
                     thousandth of the composed placement's {main:e}"
                );
            }
        }
    }

    /// **A sketch line re-authored between two ends that coincide is
    /// refused, typed** ([`ReplaceFaceError::DeclaredLineCollapses`]):
    /// the line between them has no direction; between two ends whose
    /// difference overflows too
    /// ([`ReplaceFaceError::DeclaredLineBeyondRange`]). An end that is
    /// not finite reaches the sketch plane as NaN through the
    /// placement's inverse (`0·∞`), and refuses as not apart. Two ends apart re-author
    /// a whole line through them, the start verbatim.
    #[test]
    fn a_line_re_authored_onto_one_point_is_refused() {
        let line = geom_brep::MappedCurve::whole(geom_brep::MappedSource::PlacedSegment {
            segment: geom_brep::SketchSegment::Line(
                geom_brep::SketchLine::through(
                    geom_core::Point2::new(1.0, 0.0),
                    geom_core::Point2::new(1.0, 2.0),
                )
                .expect("two distinct points"),
            ),
            place: Affine3::identity(),
        });
        let carrier = Curve3::line(Point3::new(1.5, 0.0, 0.0), geom_core::UnitVec3::exact_y());
        let p = Point3::new(1.5, 1.0, 0.0);
        let edge = EdgeKey::default();
        assert!(
            matches!(
                reauthor(line, &carrier, (p, p), edge, band()),
                Err(ReplaceFaceError::DeclaredLineCollapses { .. })
            ),
            "both ends on one point"
        );
        assert!(
            matches!(
                reauthor(
                    line,
                    &carrier,
                    (Point3::new(1.5, -1e308, 0.0), Point3::new(1.5, 1e308, 0.0)),
                    edge,
                    band()
                ),
                Err(ReplaceFaceError::DeclaredLineBeyondRange { .. })
            ),
            "two ends whose difference overflows"
        );
        let q = Point3::new(1.5, 2.5, 0.0);
        let moved = reauthor(line, &carrier, (p, q), edge, band())
            .expect("two ends apart re-author a line");
        let start = moved.eval(0.0);
        assert_eq!(
            [start.x, start.y, start.z],
            [p.x, p.y, p.z],
            "the start, verbatim"
        );
        assert!(
            moved.eval(1.0).distance(q) <= 4.0 * f64::EPSILON * 2.5,
            "the end, to its rounding"
        );
    }

    /// **A restricted arc re-authors on the turn its edge covers.** A
    /// 1.9π sketch arc restricted to `[0.1, 0.35]` covers 0.475π; offset
    /// concentrically, its moved ends subtend that same 0.475π at the
    /// centre. The re-authored segment is whole and turns 0.475π, the
    /// subtended angle read nearest the covered turn. Read nearest the
    /// whole 1.9π instead, it would turn 2.475π — more than a full turn,
    /// and off the moved end.
    #[test]
    fn a_restricted_arc_re_authors_on_its_covered_turn() {
        use core::f64::consts::PI;
        let on = |r: f64, theta: f64| geom_core::Point2::new(r * theta.cos(), r * theta.sin());
        let sweep = 1.9 * PI;
        let whole = geom_brep::MappedCurve::whole(geom_brep::MappedSource::PlacedSegment {
            segment: geom_brep::SketchSegment::Arc {
                a: on(1.0, 0.0),
                b: on(1.0, sweep),
                arc: Arc2 {
                    centre: geom_core::Point2::new(0.0, 0.0),
                    radius: 1.0,
                    sweep,
                },
            },
            place: Affine3::identity(),
        });
        let edge = whole.restrict(0.1, 0.35);
        let (t0, t1) = (0.1 * sweep, 0.35 * sweep);
        let lift = |p: geom_core::Point2<f64>| Point3::new(p.x, p.y, 0.0);
        let (p_start, p_end) = (lift(on(1.5, t0)), lift(on(1.5, t1)));
        let carrier = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.5),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let moved = reauthor(edge, &carrier, (p_start, p_end), EdgeKey::default(), band())
            .expect("a concentric offset of a sketch arc re-authors");
        assert!(moved.range.is_whole(), "the re-authored segment is whole");
        let geom_brep::MappedSource::PlacedSegment {
            segment: geom_brep::SketchSegment::Arc { arc, .. },
            ..
        } = moved.source
        else {
            panic!("a placed arc re-authors as one");
        };
        let covered = 0.25 * sweep;
        assert!(
            (arc.sweep - covered).abs() < 1e-12,
            "the re-authored sweep is {} rad, not the covered {covered} rad",
            arc.sweep
        );
        for (s, want) in [
            (0.0, p_start),
            (0.5, lift(on(1.5, 0.5 * (t0 + t1)))),
            (1.0, p_end),
        ] {
            let got = moved.eval(s);
            assert!(
                got.distance(want) < 1e-12,
                "the re-authored arc at s = {s} is {got:?}, off the moved edge's {want:?}"
            );
        }
    }
}

/// **A re-read sweep keeps a literal turn.** Over a box, a read `k`
/// turns from the old sweep as polynomials that are not constants, at
/// `k` either side of zero: the kept sweep less the old one is the zero
/// polynomial. At `f64`, a read half a turn from the old one names no
/// nearer turn and refuses typed, and one in the band of that half turn
/// escalates.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod keep_turn_rows {
    use super::*;
    use geom_core::Sym;

    #[test]
    fn a_kept_turn_is_a_literal_over_a_box() {
        let band = Band::linear(Tol::witness()).unwrap();
        for k in [-7.0, -1.0, 0.0, 1.0, 2.0, 5.0] {
            let (out, counts) =
                crate::test_support_fixtures::whole_period_gap_over_a_box(k, |read, old| {
                    let kept = keep_turn(
                        old,
                        read,
                        InfSpeed::new(Sym::from_f64(2.0)),
                        EdgeKey::default(),
                        band,
                    )
                    .unwrap();
                    decide(
                        geom_core::test_support::StandIn::Reading,
                        Margin::of(kept - old),
                        band,
                    )
                });
            assert!(
                matches!(out, Ok(Sign::Zero)),
                "k = {k}: the kept sweep is the old one: {out:?}"
            );
            assert_eq!(
                counts.symbolic, 1,
                "k = {k}: the kept sweep less the old one is the zero polynomial"
            );
        }
    }

    /// The window `forward_window` keeps, over a box: a read `k` turns
    /// from the old span lands on the old span, as the zero polynomial,
    /// at `k` either side of zero — `OffsetAxialRead::EdgeTurn` reading
    /// `kept − read` as the constant it is.
    #[test]
    fn a_moved_window_keeps_the_old_turn_as_a_theorem_over_a_box() {
        use geom_core::{Interval, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        for k in [-7.0, -1.0, 0.0, 1.0, 2.0, 5.0] {
            let (out, counts) =
                crate::test_support_fixtures::whole_period_gap_over_a_box(k, |read, old| {
                    let f = Sym::<Interval>::from_f64;
                    let carrier = Curve3::circle(
                        Point3::new(f(0.0), f(0.0), f(0.0)),
                        Vec3::new(f(0.0), f(0.0), f(1.0)),
                        geom_core::Size::fixture(f(2.0)),
                        Vec3::new(f(1.0), f(0.0), f(0.0)),
                    );
                    // A unit added to both spans keeps the forward decision
                    // clear of zero over the box.
                    let (old, read) = (old + f(1.0), read + f(1.0));
                    let t1 = forward_window(
                        &carrier,
                        (f(0.0), old),
                        f(0.0),
                        read,
                        EdgeKey::default(),
                        band,
                    )
                    .unwrap();
                    decide(
                        geom_core::test_support::StandIn::Reading,
                        Margin::of(t1 - old),
                        band,
                    )
                });
            assert!(
                matches!(out, Ok(Sign::Zero)),
                "k = {k}: the window keeps the old span: {out:?}"
            );
            // At `k = 0` the turn decision reads `kept − read` Zero as a
            // theorem too; elsewhere it is the definite constant `−kτ`.
            let want = if k == 0.0 { 2 } else { 1 };
            assert_eq!(
                counts.symbolic, want,
                "k = {k}: the kept window less the old span is the zero polynomial"
            );
        }
    }

    /// A spiric's marks lever at its speed FLOOR, its minor radius: a gap
    /// in the band of the half-turn mark at the floor escalates, though
    /// at its ceiling (`r(R − r)/√((R − r)² − d²)`, larger) the mark
    /// would decide.
    #[test]
    fn a_spiric_window_levers_its_turn_at_the_speed_floor() {
        use geom_core::Vec3;
        let band = Band::linear(Tol::witness()).unwrap();
        let carrier = Curve3::Spiric {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
            offset: 0.5,
        };
        let (floor, ceiling) = param_speeds(&carrier)
            .map(|(floor, ceiling)| (floor.get(), ceiling.get()))
            .unwrap();
        assert!(
            ceiling > 1.1 * floor,
            "the floor and ceiling part: {floor} against {ceiling}"
        );
        // In the band at the floor, past it at the ceiling.
        let off = 0.95 * band.escalate() / floor;
        assert!(off * ceiling > band.escalate() && off * floor > band.zero());
        let old = 0.3;
        let got = forward_window(
            &carrier,
            (0.0, old),
            0.0,
            old + core::f64::consts::PI + off,
            EdgeKey::default(),
            band,
        );
        assert!(
            matches!(got, Err(ReplaceFaceError::Escalated { .. })),
            "a mark in band at the floor escalates: {got:?}"
        );
    }

    #[test]
    fn a_read_half_a_turn_out_refuses_and_one_in_band_escalates() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (old, pi) = (0.3, core::f64::consts::PI);
        assert!(
            matches!(
                keep_turn(old, old + pi, InfSpeed::new(2.0), EdgeKey::default(), band),
                Err(ReplaceFaceError::TogetherAxialEdge { .. })
            ),
            "half a turn out names no nearer turn"
        );
        // Midway through the band from the half-turn mark, levered at 2.
        let in_band = old + pi + 0.5 * (band.zero() + band.escalate()) / 2.0;
        assert!(
            matches!(
                keep_turn(old, in_band, InfSpeed::new(2.0), EdgeKey::default(), band),
                Err(ReplaceFaceError::Escalated { .. })
            ),
            "a read in the band of the half-turn mark escalates"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod frame_extent_rows {
    use super::*;
    use crate::entity::SolidKey;

    /// The outer quarter of the ring torus `R = 2`, `r = 0.5` about `z`,
    /// bounded by the parallels at `±π/4` (`boxes::tests::torus_wall`),
    /// its complement on the same torus: its corners stand
    /// `√((R + r·cos π/4)² + (r·sin π/4)²) ≈ 2.380` from the centre, its
    /// outer equator `R + r = 2.5`. Beside it in the same body, a second
    /// solid: one face on `sphere`, its lone vertex at the sphere's top.
    /// The torus's solid, then the sphere's.
    fn torus_and_sphere(sphere: Surface<f64>) -> (Body<f64>, [SolidKey; 2]) {
        let a = core::f64::consts::FRAC_PI_4;
        let (mut body, patch) = crate::boxes::tests::torus_wall(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            2.0,
            0.5,
            (0.0, core::f64::consts::FRAC_PI_2),
            (-a, a),
        );
        let key = body.get_face(patch).unwrap().surface;
        let rest: Vec<_> = body
            .faces()
            .map(|(k, _)| k)
            .filter(|&k| k != patch)
            .collect();
        for face in rest {
            body.set_face_surface(
                face,
                crate::construction::FaceSurface::Shared {
                    key,
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        }
        let torus = body.solids().map(|(k, _)| k).next().unwrap();
        let top = match sphere {
            Surface::Sphere { frame, radius } => frame.origin() + Vec3::unit_z() * radius.get(),
            _ => unreachable!("the second solid is a sphere"),
        };
        let seed = body.mvfs(top, geom_brep::FaceSense::ALONG).unwrap();
        body.set_face_surface(
            seed.face,
            crate::construction::FaceSurface::New {
                surface: sphere,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let ball = body.solids().map(|(k, _)| k).find(|&k| k != torus).unwrap();
        (body, [torus, ball])
    }

    fn sphere(center: Point3<f64>, radius: f64) -> Surface<f64> {
        Surface::Sphere {
            frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        }
    }

    /// The frame of `solids` of `body`, and its region's reach from the
    /// axis point, below and above.
    fn reach(body: &Body<f64>, solids: &[SolidKey]) -> (f64, f64) {
        let band = Band::linear(Tol::witness()).unwrap();
        let scope = crate::offset_together::Scope::of_solids(body, solids);
        let frame = axial_frame(body, &scope, band).unwrap();
        let bounds = frame.region.reach_from(frame.axis.origin);
        (bounds.below().length(), bounds.above().length())
    }

    /// **The frame's region holds what bulges past the scope's vertices,
    /// and nothing outside the scope.** With the torus's solid alone in
    /// scope, the region reaches the outer equator, 2.5, from above and
    /// the corners, 2.380, from below; the sphere's solid standing 10 m
    /// up the axis is not read.
    #[test]
    fn the_axial_frame_reaches_past_its_scopes_vertices_and_no_further() {
        let (body, [torus, _]) = torus_and_sphere(sphere(Point3::new(0.0, 0.0, 10.0), 1.0));
        let (below, above) = reach(&body, &[torus]);
        let corner = ((2.0 + 0.5 * core::f64::consts::FRAC_1_SQRT_2).powi(2) + 0.125).sqrt();
        assert!(
            (2.5..=2.5 + 1e-9).contains(&above),
            "from above, the torus band's outer equator, 2.5 from the centre, got {above}"
        );
        assert!(
            (below - corner).abs() < 1e-12,
            "from below, the torus band's corners, {corner} from the centre, got {below}"
        );
    }

    /// **The frame's region reads every face in scope.** With both
    /// solids in scope, the region reaches the sphere's top, 11 m up the
    /// axis, from either side: the torus's faces come first, so a read
    /// of them alone stops at 2.5.
    #[test]
    fn the_axial_frame_reads_every_scoped_face() {
        let (body, solids) = torus_and_sphere(sphere(Point3::new(0.0, 0.0, 10.0), 1.0));
        let (below, above) = reach(&body, &solids);
        assert!(
            (11.0..=11.0 + 1e-9).contains(&above),
            "from above, the sphere's top, 11 from the centre, got {above}"
        );
        assert!(
            (below - 11.0).abs() < 1e-12,
            "from below, the sphere's lone vertex at its top, got {below}"
        );
    }

    /// **A face with no cover poisons the region's bound from above.** The
    /// sphere's centre is no finite point, so its face has no cover and
    /// the region reads poison from above, which every margin levered at
    /// it escalates; skipping the face would read the torus's
    /// 2.5.
    #[test]
    fn a_scoped_face_with_no_cover_poisons_the_frame() {
        let (body, solids) = torus_and_sphere(sphere(Point3::new(0.0, 0.0, f64::NAN), 1.0));
        let band = Band::linear(Tol::witness()).unwrap();
        let scope = crate::offset_together::Scope::of_solids(&body, &solids);
        let frame = axial_frame(&body, &scope, band).unwrap();
        let above = frame.region.reach_from(frame.axis.origin).above().length();
        assert!(
            above.is_nan(),
            "the region reads poison from above, got {above}"
        );
    }

    /// A frame about `z` through the origin whose region's vertices stand
    /// 1 m from the origin and whose cover reaches 100 m along `x`.
    fn short_vertices_long_cover() -> Frame<f64> {
        Frame {
            axis: geom::Line {
                origin: Point3::origin(),
                dir: geom_core::UnitVec3::exact_z(),
            },
            region: ScopeRegion {
                cover: geom::cover::Cover::segment(
                    Point3::new(-1.0, 0.0, 0.0),
                    Point3::new(100.0, 0.0, 0.0),
                ),
                vertices: vec![Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
            },
        }
    }

    /// **A pole station is divided by only where it is decided from
    /// below.** A profile line whose axial component is half the band's
    /// zero: levered
    /// at the vertices' 1 m it reads Zero and refuses, where the cover's
    /// 100 m would read it Positive and divide by it.
    #[test]
    fn a_pole_station_is_decided_at_the_scopes_reach_from_below() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let got = pole_station(0.5 * band.zero(), &short_vertices_long_cover(), band).unwrap();
        assert_eq!(
            got,
            Sign::Zero,
            "the station's axial component reads Zero from below"
        );
    }

    /// **A chart's alignment is read at both bounds of the scope's
    /// reach.** A cylinder on the frame's axis at the origin, tilted by
    /// `sin θ = 0.5·ε`: levered at the vertices' 1 m it reads aligned, and
    /// at the cover's 100 m off the axis. The door would build it on the
    /// first and the gate would send the body to the general door on the
    /// second, so the two disagreeing is a straddle, and it escalates.
    #[test]
    fn a_charts_alignment_straddling_its_reach_escalates() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let theta = 0.5 * band.zero();
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(theta, 0.0, (1.0 - theta * theta).sqrt()),
                Vec3::unit_y(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let got = classify(
            FaceKey::default(),
            &wall,
            &short_vertices_long_cover(),
            band,
        );
        assert!(
            matches!(got, Err(ReplaceFaceError::Escalated { .. })),
            "the tilted wall straddles its reach and escalates"
        );
    }

    /// **A plane standing along the axis is read at both bounds.** A plane
    /// through the origin whose normal is perpendicular to the axis but
    /// for `sin θ = 0.5·ε`: its alignment reads tilted at both bounds, so
    /// it goes on to the axis-parallel read, which reads parallel at the
    /// vertices' 1 m and tilted at the cover's 100 m. It escalates.
    #[test]
    fn an_axis_parallel_plane_straddling_its_reach_escalates() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let theta = 0.5 * band.zero();
        let side = Surface::Plane {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new((1.0 - theta * theta).sqrt(), 0.0, theta),
                Vec3::unit_y(),
            ),
        };
        let got = classify(
            FaceKey::default(),
            &side,
            &short_vertices_long_cover(),
            band,
        );
        assert!(
            matches!(got, Err(ReplaceFaceError::Escalated { .. })),
            "the plane along the axis straddles its reach and escalates"
        );
    }

    /// The axis line through `center` tilted by `sin θ` from `z` in the
    /// `xz` plane: a circle's.
    fn tilted_axis(center: Point3<f64>, theta: f64) -> geom::Line<f64> {
        geom::Line {
            origin: center,
            dir: geom_core::UnitVec3::checked(Vec3::new(theta, 0.0, (1.0 - theta * theta).sqrt())),
        }
    }

    /// **A latitude's posture is read at both bounds.** A circle centred
    /// on the axis at the origin whose plane is tilted by
    /// `sin θ = 0.5·ε`: at the vertices' 1 m it holds the posture and at
    /// the cover's 100 m it does not. The seam reader would mint a latitude
    /// on the first and go on to the non-latitude seams on the second, so
    /// it escalates.
    #[test]
    fn a_latitudes_posture_straddling_its_reach_escalates() {
        let band = Band::linear(Tol::witness()).unwrap();
        let axis = tilted_axis(Point3::origin(), 0.5 * band.zero());
        let got = latitude_posture(&short_vertices_long_cover(), axis, band);
        assert!(
            matches!(got, Err(ReplaceFaceError::Escalated { .. })),
            "the tilted circle straddles its reach and escalates"
        );
    }

    /// **A latitude's tilt is levered about the circle's centre.** A scope
    /// 1 m about the frame's axis point, and a circle centred on the axis
    /// 100 m up it, tilted by `sin θ = 0.5·ε`: from its centre the scope
    /// reaches about 100 m, so the tilt reads off the posture. Levered from
    /// the frame's axis point it would read 1 m, and the posture held.
    #[test]
    fn a_latitudes_tilt_is_levered_about_its_centre() {
        let band = Band::linear(Tol::witness()).unwrap();
        let axis = tilted_axis(Point3::new(0.0, 0.0, 100.0), 0.5 * band.zero());
        let frame = Frame {
            axis: geom::Line {
                origin: Point3::origin(),
                dir: geom_core::UnitVec3::exact_z(),
            },
            region: ScopeRegion {
                cover: geom::cover::Cover::segment(
                    Point3::new(-1.0, 0.0, 0.0),
                    Point3::new(1.0, 0.0, 0.0),
                ),
                vertices: vec![Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
            },
        };
        let got = latitude_posture(&frame, axis, band);
        assert!(
            matches!(got, Ok(Some(_))),
            "the circle 100 m off the scope is out of the posture"
        );
    }

    /// **A pole station is levered about the frame's axis point**, where
    /// the profile's coordinates are read. A frame whose axis point stands
    /// 100 m up `z`, its scope 1 m about it, and an axial component of
    /// half the band's zero: from the axis point it reads Zero. Levered
    /// from the world's origin, 100 m off, it would read Positive.
    #[test]
    fn a_pole_station_is_levered_about_the_frames_axis_point() {
        let band = Band::linear(Tol::witness()).unwrap();
        let up = Point3::new(0.0, 0.0, 100.0);
        let frame = Frame {
            axis: geom::Line {
                origin: up,
                dir: geom_core::UnitVec3::exact_z(),
            },
            region: ScopeRegion {
                cover: geom::cover::Cover::segment(
                    up + Vec3::new(-1.0, 0.0, 0.0),
                    up + Vec3::new(1.0, 0.0, 0.0),
                ),
                vertices: vec![
                    up + Vec3::new(-1.0, 0.0, 0.0),
                    up + Vec3::new(1.0, 0.0, 0.0),
                ],
            },
        };
        let got = pole_station(0.5 * band.zero(), &frame, band).unwrap();
        assert_eq!(
            got,
            Sign::Zero,
            "read from the axis point, the component is Zero"
        );
    }

    /// **A plane's alignment acts on every sign, so it is read at both
    /// bounds.** A cap plane through the origin whose normal is tilted by
    /// `sin θ = 0.5·ε` from the axis: levered at the vertices' 1 m it reads
    /// aligned, a station, and at the cover's 100 m it reads tilted and
    /// goes on to the axis-parallel read, which refuses. The two disagree,
    /// so the reading straddles and escalates.
    #[test]
    fn a_planes_alignment_straddling_its_reach_escalates() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let theta = 0.5 * band.zero();
        let cap = Surface::Plane {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(theta, 0.0, (1.0 - theta * theta).sqrt()),
                Vec3::unit_y(),
            ),
        };
        let got = classify(FaceKey::default(), &cap, &short_vertices_long_cover(), band);
        assert!(
            matches!(got, Err(ReplaceFaceError::Escalated { .. })),
            "the tilted cap straddles its reach and escalates"
        );
    }

    /// **A chart's alignment is levered about the point its datum is read
    /// at.** A scope 1 m about the frame's axis point, and a cylinder whose
    /// stored origin lies on the frame's axis 100 m up it, its axis tilted
    /// by `sin θ = 0.5·ε`: where the scope is, the wall's axis stands
    /// `100·θ = 50·ε` off the frame's. Levered about the stored origin the
    /// tilt reads that far and the wall is not coaxial; levered about the
    /// frame's axis point it would read `0.5·ε`, coaxial.
    #[test]
    fn a_charts_alignment_is_levered_about_its_datum() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let theta = 0.5 * band.zero();
        let frame = Frame {
            axis: geom::Line {
                origin: Point3::origin(),
                dir: geom_core::UnitVec3::exact_z(),
            },
            region: ScopeRegion {
                cover: geom::cover::Cover::segment(
                    Point3::new(-1.0, 0.0, 0.0),
                    Point3::new(1.0, 0.0, 0.0),
                ),
                vertices: vec![Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
            },
        };
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 100.0),
                Vec3::new(theta, 0.0, (1.0 - theta * theta).sqrt()),
                Vec3::unit_y(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let got = classify(FaceKey::default(), &wall, &frame, band);
        assert!(
            matches!(got, Err(ReplaceFaceError::TogetherNotAxial { .. })),
            "the wall whose axis stands 50·ε off the frame's at the scope is not coaxial"
        );
    }
}

/// **A latitude's radius is minted** ([`latitude_circle`]): past the
/// float range it refuses as a limit at every scalar (at `Interval` the
/// norm of a corner at `(MAX, MAX)` is `[1.3e154, ∞]`, whose own width is
/// not poison), and through a corner on the axis it collapses.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod latitude_radius_rows {
    use super::*;
    use crate::replace_face::ReplaceFaceRead;

    fn latitude_at<T: Decide>(x: f64) -> Result<Curve3<T>, ReplaceFaceError<T>> {
        let (zero, one) = (T::zero(), T::one());
        let frame = Frame {
            axis: geom::Line {
                origin: Point3::new(zero, zero, zero),
                dir: geom_core::UnitVec3::exact_z(),
            },
            region: ScopeRegion {
                cover: None,
                vertices: Vec::new(),
            },
        };
        let x = T::from_f64(x);
        latitude_circle(
            (EdgeKey::default(), one),
            &frame,
            Point3::new(x, x, one),
            &geom::Circle::new(
                geom::Frame::of_motion(&geom_core::RigidMotion::world()),
                geom_core::Size::one(),
            ),
            Band::linear(Tol::witness()).expect("the witness band"),
        )
    }

    /// **A latitude past the float range refuses as one, typed**: its
    /// radius, the corner's distance from the axis, is no size, a limit
    /// beside the collapse (`MovedCircleBeyondRange`), at `f64` and at
    /// `Interval` (`[MAX, ∞]`). Mutant: the mint skipped (the radius
    /// stored raw) cannot compile; the refusal mapped to `Escalated`
    /// reads red here.
    #[test]
    fn a_latitude_past_the_float_range_refuses_beyond_the_range() {
        let max = f64::MAX;
        let got = latitude_at::<f64>(max);
        assert!(
            matches!(
                got,
                Err(ReplaceFaceError::MovedCircleBeyondRange {
                    refusal: geom_core::SizeRefusal::Unbounded { .. },
                    ..
                })
            ),
            "f64: {got:?}"
        );
        let got = latitude_at::<geom_core::Interval>(max);
        assert!(
            matches!(
                got,
                Err(ReplaceFaceError::MovedCircleBeyondRange {
                    refusal: geom_core::SizeRefusal::Unbounded { .. },
                    ..
                })
            ),
            "Interval: {got:?}"
        );
        let control = latitude_at::<geom_core::Interval>(0.5);
        assert!(
            matches!(control, Ok(Curve3::Circle(_))),
            "the control: {control:?}"
        );
    }
    /// **A latitude through a corner of no number escalates**: its radius
    /// is poison, which decides no sign, so the moved radius's decision
    /// escalates (`ReplaceFaceRead::MovedRadius`), as `moved_radius` does, and is
    /// not told as past the range. Red with poison mapped to
    /// `MovedCircleBeyondRange`.
    #[test]
    fn a_latitude_through_a_corner_of_no_number_escalates() {
        let escalates = |predicate: Option<geom_core::Predicate>| {
            predicate == Some(ReplaceFaceRead::MovedRadius.erased())
        };
        let got = latitude_at::<f64>(f64::NAN);
        assert!(
            matches!(&got, Err(ReplaceFaceError::Escalated { source }) if escalates(source.predicate)),
            "f64: {got:?}"
        );
        let got = latitude_at::<geom_core::Interval>(f64::NAN);
        assert!(
            matches!(&got, Err(ReplaceFaceError::Escalated { source }) if escalates(source.predicate)),
            "Interval: {got:?}"
        );
    }

    /// **A latitude through a corner on the axis collapses** (claim 3's
    /// zero): its radius is zero, which the mint refuses, and the circle
    /// is a point, `MovedCircleCollapses`. It stored a radius-zero circle
    /// before the mint closed the zero end.
    #[test]
    fn a_latitude_through_a_corner_on_the_axis_collapses() {
        let got = latitude_at::<f64>(0.0);
        assert!(
            matches!(got, Err(ReplaceFaceError::MovedCircleCollapses { .. })),
            "f64: {got:?}"
        );
        let got = latitude_at::<geom_core::Interval>(0.0);
        assert!(
            matches!(got, Err(ReplaceFaceError::MovedCircleCollapses { .. })),
            "Interval: {got:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod frame_route_rows {
    use super::*;

    /// **A moved rim's frame escalation is the edge's escalation**
    /// ([`rim_section_refused`]): an ellipse's or a spiric's frame whose
    /// length the band left open escalates, carrying its margin, where it
    /// fell to "no longer a ring torus"; a frame decided degenerate is
    /// that typed refusal. Red against the route reading the section's and
    /// the spiric's `Escalated` alone.
    #[test]
    fn a_moved_rims_frame_escalation_is_the_edges_escalation() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let diag = geom_core::k_stats::decide(
            geom::SpiricFrame::Basis,
            geom_core::Margin::of(5e-9_f64),
            band,
        )
        .unwrap_err();
        let frame = |error| geom_core::OrthonormalizeError {
            axis: geom_core::OrthoAxis::V,
            error,
        };
        for escalated in [
            geom_brep::SectionError::Carrier(geom::EllipseInvalid::Frame(frame(
                geom_core::UnitVec3Error::Escalated(diag.erased()),
            ))),
            geom_brep::SectionError::Spiric(geom::SpiricInvalid::Frame(frame(
                geom_core::UnitVec3Error::Escalated(diag.erased()),
            ))),
        ] {
            match rim_section_refused::<f64>(EdgeKey::default(), escalated) {
                ReplaceFaceError::Escalated { source } => {
                    assert_eq!(source.predicate, Some(geom::SpiricFrame::Basis.erased()));
                }
                other => panic!("a frame escalation escalates: {other:?}"),
            }
        }
        assert!(matches!(
            rim_section_refused::<f64>(
                EdgeKey::default(),
                geom_brep::SectionError::Spiric(geom::SpiricInvalid::Frame(frame(
                    geom_core::UnitVec3Error::Degenerate
                )))
            ),
            ReplaceFaceError::TogetherAxialEdge { .. }
        ));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod support_rows {
    use super::supports_scope;
    use crate::test_support_fixtures::sphere_cap;
    use geom::Surface;
    use geom_core::{Band, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **A curved face's crest decides the support.** The unit ball
    /// below `z = 0.6`: its rim disc reaches `0.8` along `x`, its sphere
    /// cap `1`, at the equator inside the cap. The plane `x = 1` supports
    /// it; `x = 0.9` does not, though the disc alone would say it does;
    /// and a plane between the two in the band's indeterminate zone is
    /// not proven to.
    #[test]
    fn a_sphere_caps_crest_decides_which_planes_support_it() {
        let (body, _) = sphere_cap(0.6, Tol::witness());
        let faces = || body.faces().map(|(k, _)| k).collect::<Vec<_>>();
        let x = Vec3::unit_x();
        assert!(
            supports_scope(&body, faces(), (x, 1.0), band()),
            "x = 1 is the ball's support along x"
        );
        assert!(
            !supports_scope(&body, faces(), (x, 0.9), band()),
            "x = 0.9 cuts the cap's equator, yet reads a support"
        );
        let between = 1.0 - 0.5 * (band().zero() + band().escalate());
        assert!(
            !supports_scope(&body, faces(), (x, between), band()),
            "x = {between}, in the band's indeterminate zone of the crest, reads a support"
        );
    }

    /// **A face whose support is not read proves nothing.** The unit
    /// cylinder about `z` through a lone vertex reaches past any plane
    /// along `y`; even `y = 100` is not proven to support it.
    #[test]
    fn a_face_whose_support_is_not_read_supports_nothing() {
        let (body, face) = crate::cover::face_support_rows::lone_vertex_face(Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        });
        assert!(
            !supports_scope(&body, [face], (Vec3::unit_y(), 100.0), band()),
            "a lone-vertex cylinder reads supported by y = 100"
        );
    }
}
