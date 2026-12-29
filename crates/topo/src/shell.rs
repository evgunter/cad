//! `shell` — hollowing, sealed and opened.
//!
//! **Shelling** turns a solid into a thin-walled one: the boundary is
//! offset inward by the wall thickness, and the hollow is either kept
//! closed (a cavity) or opened by designating faces whose material is
//! removed, leaving annular rims where the wall's thickness shows
//! (`crates/geom-brep/README.md`'s vocabulary, unchanged).
//!
//! # The operand is at rest
//!
//! Both doors take a finished body ([`AtRestBody`](crate::AtRestBody)), the Boolean's and
//! the split's operand type: tier 3 passed on these bits. The verb
//! answers for the material the operand bounds, so what tier 3 decides
//! is what the construction reads: an inside-out solid (check 7,
//! [`ValidationError::NegativeVolume`](crate::ValidationError::NegativeVolume)) or an inside-out shell (check
//! 10) would be hollowed as its complement, and a stale or missing
//! pcurve row would reach the finish as the verb's own. Neither
//! reaches the verb, because neither is an [`AtRestBody`](crate::AtRestBody).
//!
//! The door reads no second gate: what it takes is the scalar's finished
//! body ([`crate::AtRestPolicy::Finished`]), and it is bounded on the
//! certification right a dual does not hold.
//!
//! **The offset doors this verb steps through take construction state.**
//! A door whose argument means something about material — this verb's
//! thickness, into the solid — takes a finished body; a door whose
//! argument is stated against charts alone takes a [`Body`], tier 2 in
//! and tier 2 out. [`crate::offset_surfaces_together`],
//! [`crate::offset_planes_together`] and
//! [`crate::offset_charts_together`] are the second kind: each reads
//! `d` along a chart's stored normal, no face's sense deciding the
//! move, and this verb runs
//! them over a clone that is mid-construction between charts, where no
//! verdict can be read. What turns a face's material side into that
//! chart-normal number is `inward`, here; what finishes the result is
//! the closing validation below.
//!
//! # The sealed arm, and what it deliberately does not run
//!
//! **Shelling is a PER-SOLID verb, and it applies to every solid the
//! operand has.** `S − offset_inward(S, t)` is defined solid by solid,
//! so on a body of `N` solids each `Sᵢ` becomes its own thin solids —
//! one per boundary shell of `Sᵢ` — and the result body holds all of
//! them. Nothing crosses between solids: a solid's cavity is inside
//! its own material, its clearance is its own, its offset door is its
//! own, and a designation names faces on any solid. An operand with no
//! solid at all has nothing to thicken ([`ShellError::NoSolid`]).
//! Everything below is stated for one solid and runs once per solid.
//!
//! `shell(body, t)` is `body − offset_inward(body, t)` BY DEFINITION,
//! and that definition is boolean-family. Its EXECUTION is not: when
//! every face's offset certifies, the two boundaries provably do not
//! cross, so the crossing census and the classification walk have
//! nothing to do — and worse, the general path's containment
//! examination is extent-box coarse, so routing through it would refuse
//! bodies the construction has already proven nested. The sealed shell
//! therefore executes as the boolean's DEGENERATE NO-CROSSING ARM:
//!
//! 1. one clone, every boundary face moved to its inward offset, less a
//!    designated face, which stays where it is — the result is the
//!    material to remove, a positively oriented closed body. **Three doors do that, and which one runs is decided by the
//!    SOLID** (`offset_door`) — a vessel beside a box tilted off its
//!    axis is neither all-planar nor axial while each of the two is one
//!    of those, so a whole-body reading would refuse the vessel's
//!    corners it solves alone: an ALL-PLANAR solid goes through
//!    [`crate::offset_planes_together`], which moves every chart at
//!    once and solves each corner against all the moved planes meeting
//!    it; a body of revolution goes through
//!    [`crate::offset_charts_together`], which solves each corner in
//!    the meridian half-plane; anything else goes through
//!    [`crate::offset_surfaces_together`], which moves every chart at
//!    once too, derives each edge as the section of its two moved
//!    surfaces and solves each corner as a root of the moved surfaces
//!    meeting it. The first two are that door's closed forms;
//! 2. that body inserted through the shared void-insertion door
//!    ([`crate::voids::insert_hollow_voids`]) with carried evidence —
//!    every shell of it, grafted under the operand solid its own solid
//!    was cloned from, one destination per cavity solid;
//! 3. **one thin solid per operand shell.** A hollow operand's clone
//!    has a shell per operand shell, and once the door has reverted it
//!    the outer shell's eroded twin faces inward — a cavity of the outer
//!    wall — while each void's DILATED twin faces outward: it is the
//!    outer boundary of the thin wall around that void. Each operand
//!    void and its twin therefore move out of the operand's solid into
//!    a solid of their own ([`Body::move_shells_to_new_solid`](crate::construction::Construct::move_shells_to_new_solid)), paired
//!    off the graft map — structurally, never by a containment probe.
//!    For `k` voids the result holds `k + 1` solids and `2(k + 1)`
//!    shells, and every operand shell survives under its key. A
//!    single-shell operand takes this step vacuously;
//! 4. the cavity's pcurve rows completed by the finish, then one
//!    validation (below).
//!
//! **Which way a void moves is not a special case.** `inward` reads a
//! face's `sense` to move it into the material, and a void's faces are
//! wound with their material side outward, so the same signed distance
//! that erodes the outer shell dilates a void: `shell(S, t)` on a hollow
//! `S` thickens EVERY boundary, outer inward and each void outward, with
//! no void-specific sign anywhere in the construction.
//!
//! Cost is offset mint + certification + a reading of each moved face's
//! edges against each other + one structural insertion. The
//! boolean's machinery does not run, and that is pinned structurally
//! rather than asserted in prose (`shell_runs_no_intersection_machinery`,
//! which reads the verdict log for the crossing pipeline's own
//! vocabulary). **The section march does run** where two moved walls meet
//! in no closed form, as two crossing cylinders do: the edge between them
//! is their section, and [`crate::offset_surfaces_together`] marches it.
//! It is one edge's carrier, never a crossing of the two boundaries.
//!
//! # The evidence, and where it comes from
//!
//! The void door never derives containment. What this verb carries to
//! it is the offset construction's OWN decides: a face's inward offset
//! mints only when its d-vs-reach margin is certifiably positive (the
//! realized radius for a cylinder, sphere or torus tube; the
//! apex-window margin for a cone; unbounded for a plane), and those are
//! exactly the margins that say the offset surface has not reached the
//! spine it would fold on. Every face minting is therefore the
//! construction's own strict-inside claim, and it is passed verbatim as
//! [`VoidContainment::Carried`] with [`Sign::Positive`] — the RING
//! pattern, one dimension up from a profile's hole-inside-outer margin.
//! A shell with a designated face is not strictly inside: its counterpart
//! of that face lies on it. It is carried as touching, [`Sign::Zero`],
//! and the rim stage makes the two one before the body leaves this verb.
//!
//! **What that carries, stated exactly.** It is a per-face (LOCAL)
//! reach claim, made once per CLONE SHELL — the eroded outer shell and
//! every dilated void alike, since each of them is every one of its
//! faces' own margin — and on a PLANE it is vacuous: a plane's reach is
//! unbounded, so no per-face decide can see two walls marching through
//! each other. That collision class is gated separately and in closed
//! form by [`wall_clearance`], which walks every planar face of every
//! shell OF ONE SOLID — a void wall facing the outer wall, or two
//! voids facing each other, across less than `2t` refuses exactly as
//! two outer walls do, while two faces of DIFFERENT solids never gate
//! at any separation or overlap, because each piece is shelled as its
//! own (`shell(p ⊔ q)` is `shell(p) ⊔ shell(q)`) —
//! with each face's footprint grown by `t` before the separation test,
//! because an inward offset reaches past every concave edge by `t`: a
//! pair whose operand footprints are disjoint by less than `2t` across
//! a gap under `2t` (an S-bend's risers, two voids offset diagonally)
//! refuses too. **What the gate decides** is that no two antiparallel
//! PLANAR faces — to within a drift of `t` across the pair, or a
//! cosine antiparallel to the band — have offsets whose projected boxes
//! meet across less than `2t`. A designated face is no wall and does not
//! move, so a wall opposite one needs `t` alone: a tray's floor may be
//! nearly as thick as the tray is deep. **A planar pair tilted further** has no
//! single gap, and is read after the offset doors run, on the cavity
//! they built ([`moved_walls_cross`]): two planar faces of one solid in
//! transversal planes must not overlap along the line their moved
//! planes share, except along a moved common edge or at a shared
//! vertex. **What the two still cannot see** is a
//! curved wall (below) and the corner solves' own refusals, which are
//! the offset doors'.
//!
//! **The curved residue: closed where the gate asks, open at `f64`.**
//! A curved thin neck — two facing cylinder or spline walls closer than
//! `2t`, or a void dilated through a curved wall — moves to a
//! self-intersecting cavity that no per-face margin and no planar read
//! sees, and **tier 3 does NOT catch it**: every per-face loop stays
//! simple and consistently wound while the walls cross, so the body
//! validates and its volume is wrong. A box-based curved gate is not the
//! answer — a shelled tube's concentric walls overlap boxes by
//! construction. What closes it is E7's self-intersection question,
//! asked of the moved clone through the verdict door over each solid's
//! faces, every pair across that solid's shells, before the void door
//! grafts it
//! ([`cavity_embedded`]): a crossing refuses
//! [`ShellError::CavityCrosses`] with its witness, and a cavity the
//! engine cannot certify refuses [`ShellError::CavityUncertified`]. The
//! planar gates above run first, as the closed-form refusal.
//!
//! The shell asks it at `Interval` and `Sym` over it. At `f64`, `Probe`
//! and `Sym<f64>` it does not yet ([`CavityGate`]), and there **a curved
//! crossing shells silently wrong**.
//!
//! **Where the loud cases actually refuse.** A wall past a curved
//! face's own reach refuses at the offset door's realized-radius floor,
//! during CONSTRUCTION. A cavity whose walls invert refuses at the
//! attach layer's certification — the interval-forward and zero-span
//! checks on a re-attached edge — also during construction, on the very
//! `set_edge_curve` call that would have stored it. Neither is tier 3:
//! the verb's closing `validate_geometric` has never been the thing
//! that catches a bad wall, and saying otherwise misattributes the
//! net that is doing the work.
//!
//! # Pcurve rows
//!
//! The void door's posture is `Transfers` (the `// pcurve-posture:`
//! marker on `insert_voids`): `Body::revert` carries the cavity's rows
//! key for key (the plane faces' rows re-stated with their frames, the
//! curved faces' untouched), the graft copies them verbatim onto fresh
//! keys, and the finish completes what the void door leaves rowless.
//!
//! # The record
//!
//! Both doors return [`Shelled`]: the thin solid and the
//! [`ShellNaming`] its consumers name entities through, written by the
//! construction's own steps as they run.
//!
//! **Two key spaces meet in it, and every row says which is which.**
//! SOURCE keys are the operand's; RESULT keys are the returned body's.
//! The result is a clone of the operand with the moved clone grafted
//! in, so every surviving operand entity — on the outer shell or on a
//! void; the operand's shells are never regrafted — keeps its operand
//! key and its row's two columns are equal; the row states the
//! correspondence anyway, so no consumer leans on the identity. Cavity
//! entities are born in the cavity clone, whose keys are the operand's
//! for the same reason, and cross into the result through
//! [`crate::voids::insert_hollow_voids`]'s graft map — the only
//! bridge, read at insertion time. [`ShellNaming::thickened`] says
//! which result SOLID each operand shell's wall became: the operand's
//! own solid for its outer shell, a minted one per void. On a
//! multi-solid operand every solid contributes its own rows, in
//! shell-arena order.
//!
//! **The rows are HISTORICAL.** A result key a row names may have died
//! in a LATER step: a designated face's inner twin is recorded when the
//! cavity is grafted and is then killed by the rim surgery's `kfmrh`.
//! Every such death is listed in [`ShellRetired`] — in every arena the
//! record names and in the two it only implies, so its faces, edges,
//! vertices, loops, surfaces and shells together are exactly what the
//! construction retired — and a consumer reads `live = recorded − dead`
//! rather than assuming every row resolves.
//!
//! **Loops are handles, not emitter targets.** [`RimNaming::ring`] and
//! [`HoleRim::ring`] are RESULT loop keys, and the document layer mints
//! no `StableName` for a loop; a rim's anchor is its `ring_edges` /
//! `ring_vertices`, whose source columns are operand edges and vertices.
//! A hole's loop in particular is a result key on every operand and an
//! operand key on only some — an extruded holed slab's mouth or a
//! revolve's annular cap carries its ring already, while a cap whose
//! hole is joined to its outer cycle by a slit has none until `kemr`
//! mints one during the chart reduction.
//!
//! # The opened arm
//!
//! `shell_open(body, t, open_faces)` is the sealed construction plus
//! rim surgery, and it composes rather than inventing:
//!
//! 1. the sealed shell as above, each designated CHART staying where it
//!    is: it is no wall. The doors find every edge and corner of the cavity
//!    where the moved walls meet it, so the walls run up to the designated
//!    face and the cavity's counterpart of it lies on it;
//! 2. the clearance and crossing gates, which therefore read the walls as
//!    the result has them;
//! 3. both charts reduced to ONE face carrying disjoint cycles
//!    ([`canonicalize_chart`]) — except the surviving side of a
//!    periodic chart, which keeps its faces (below, "A curved
//!    designated face");
//! 4. `kfmrh` on the pair: the cavity counterpart dies, its outer loop
//!    becomes a RING of the designated face, and the cavity shell fuses
//!    into the outer one. A counterpart HOLE is promoted to its own rim
//!    face first (`mfkrh`) and collects the designated face's matching
//!    hole after (`ring_move`).
//!
//! The result is CLOSED, and the thin solid that carries the
//! designation has one shell: the designated face is now annular — the
//! rim, where the wall thickness shows. (Every other thin solid, of
//! this operand solid or of any other, keeps its two.)
//!
//! A designation names a face on ANY solid, and each opens the thin
//! solid that face's wall became. Which solid the surgery runs in is
//! read off the RESULT — the thin solids are partitioned before it —
//! so a void designation's face and its counterpart are found in the
//! minted solid they moved to.
//!
//! **A designation on a VOID face** of a hollow operand runs the same
//! four steps one solid over — the sealed construction has already put
//! the void and its dilated twin in a solid of their own — with the
//! glue's ROLES swapped: the counterpart's boundary ENCLOSES the
//! designated face's (its walls were dilated), so
//! the counterpart survives as the rim, facing the gap between the
//! eroded outer wall and itself, and the designated face dies with its
//! outer loop becoming the ring. The wall around that void becomes a
//! cup opening into the gap; every other solid is untouched. Which
//! shell a designation is on is read off the roles the sealed arm
//! decided, never off the result's geometry.
//! **Nothing opens** — that is the load-bearing half, and D1's
//! manifold-first stance is untouched. Genus does not necessarily rise:
//! one opening gives a cup, which is genus 0 (the cavity shell fuses
//! into the boundary and the two Euler contributions cancel); a second
//! opening gives a tube, genus 1. The invariant is closure, not genus.
//! The surgery is the ring-topology
//! band precedent verbatim; no new machinery, and in particular no
//! ladder of quads (which would chamfer the opening rather than rim
//! it).
//!
//! # A curved designated face
//!
//! No surface kind is refused: the rim takes its chart's own form.
//! On a PERIODIC chart:
//!
//! - **A chart that wraps its period** — a cycle of its surviving
//!   side's boundary winds the chart's `u` once ([`wraps_its_period`])
//!   — becomes a SEAMED BAND, the shape the full revolve mints.
//!   The surviving side is not reduced: the glue makes the dying side's
//!   boundary a ring of its first face, and each seam's pole end is then
//!   re-anchored on the ring corner that stands for its boundary end
//!   ([`seamed_band`]), so every face and seam of the operand's chart
//!   survives under its key and no face carries a ring. Built through a
//!   POLE: one face whose seam ends there, its wrap tip (the cap a full
//!   revolve mints), or two branches whose seams meet there (a cap cut
//!   along a meridian). Built between two boundaries (one face
//!   walking one seam, the band a full revolve mints): that chart's rim
//!   is TWO bands, one at each boundary, the second a face of its own
//!   recorded as the rim's [`HoleRim`] row ([`band_between_boundaries`]).
//!   A band of several branches between two boundaries refuses
//!   [`ShellError::OpenFaceRimNotExpressible`].
//! - **A window that does not wrap** is a ring, exactly as on a plane.
//!   What its readers cannot yet read is theirs and refuses where they
//!   read it: a ringed sphere face at tier 3's check 7
//!   ([`ValidationError::VolumeUncomputable`](crate::ValidationError::VolumeUncomputable)), through
//!   [`ShellError::NotValid`] as the boolean's does, and a ringed cone
//!   or cylinder wall — which props reads — at the mesh.
//!
//! Every concentric pair the rim stage orders is read in the chart
//! ([`is_inner_of_concentric_pair`]); check 9's contact arm reads only planes, so a curved
//! ring's contact with its outer loop is not decided here.
//!
//! # Why step 3 exists, and what the arm is expressible over
//!
//! The glue's only output shape is "one region per face, an outer loop
//! plus rings", so a designated face is safe exactly when its cavity
//! counterpart's boundary can become an INTERIOR-DISJOINT ring of it.
//! A chart need not arrive that way: it may be several faces meeting
//! along edges only they share — two half-discs meeting at an apex —
//! or one face SLIT, its loop walking one edge both ways to join a hole
//! to its outer cycle. A full revolve's plane walls are neither (each is
//! one face, a disc or an annulus carrying its hole as a ring), but the
//! glue's hypothesis does not name where the operand came from. Gluing
//! onto either the apex or the slit puts the counterpart's boundary ON
//! the designated face's own — sharing the apex, running back along the
//! slit — and the result is a body every structural tier blesses and no
//! triangulator accepts.
//!
//! Both are facts about how the operand was built rather than about
//! the region, and step 3 removes them through the Euler doors alone
//! (`kef`, `kev`, `kemr`). A full revolve's curved cap walks its seam
//! out to the pole and back: on the side that dies in the glue that seam
//! is a spur, which step 3 kills like the apex; on the side that
//! survives it is the band's seam, kept, and [`seamed_band`] collapses
//! its tip onto the ring. What survives step 3 is genuinely about the
//! region and is refused typed
//! ([`ShellError::OpenFaceRimNotExpressible`]): a chart whose faces are
//! not one region, a counterpart boundary that still meets the
//! designated face's, a promoted rim face whose own boundary meets the
//! hole it would carry, or more than one hole to pair. The invariant is
//! stated once more at rest by tier 3's check 9
//! ([`ValidationError::RingMeetsOuter`](crate::ValidationError::RingMeetsOuter)), so a ring standing on its own
//! outer loop is loud wherever it is minted and not only here.
//!
//! **Check 9 has a second half now, and it states the other half of
//! the same sentence**: a ring must lie strictly INSIDE its face's
//! outer loop, not merely stand clear of it
//! ([`ValidationError::RingOutsideOuter`](crate::ValidationError::RingOutsideOuter), with
//! [`ValidationError::RingNestingUndecided`](crate::ValidationError::RingNestingUndecided) for the pair it cannot
//! certify). That is the statement an inverted host/guest pick at the
//! rim glue below falsifies, and it reaches every planar face whose
//! outer loop carries lines, circle arcs or ellipse arcs; check 9's own
//! banner enumerates what it leaves out.
//!
//! **An UNDECIDABLE separation refuses too** and never proceeds to
//! build ([`ShellError::Escalated`]) — the glue is a write, and
//! building on a gap the predicate layer could not certify is the
//! guess D4 forbids. Through THIS verb that arm is door-shielded:
//! `ShellRead::Thickness` has already decided the wall certifiably
//! positive and every rim the arm below builds is that wall wide, so
//! no fixture of this verb reaches it. It is there for the at-rest
//! bodies OTHER producers hand the same predicate, which is where
//! check 9 does its work.

use geom_core::UnitVec3;
use geom_core::decision::Escalation;
use geom_core::k_stats::{decide, gate_measured};
use geom_core::ladder::{
    Answering, Climb, FreeOf, Refusal, Rung, Undecided, argmin_decided, climb, climb_any,
};
use geom_core::{
    Band, BandError, Decide, Indeterminate, KERNEL_DEFECT_ENDING, Margin, NOT_YET_ENDING, Real,
    Sign, Tol, WorkAllowance, WorkNeed,
};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::chart_groups::ChartGroups;
use crate::entity::{
    EdgeKey, EntityId, FaceKey, HalfEdgeKey as HeKey, LoopBoundary, LoopKey, ShellKey, SolidKey,
    VertexKey,
};
use crate::euler::EulerOpError;
use crate::face_normal::plane_outward_normal;
use crate::live::{BoundaryMember, NAMES_ONLY_LIVE, proven};
use crate::moved_cells::{EdgeOrigin, MovedCells, VertexOrigin};
use crate::props::ShellRole;
use crate::replace_face::ReplaceFaceError;
use crate::voids::{VoidContainment, VoidEvidence, VoidInsertError, insert_hollow_voids};

geom_core::decisions! {
    /// What a shelling reads of its opened faces.
    pub enum ShellRead {
        /// A chart has a lever.
        ChartLever,
        /// A boundary winds once round the chart.
        ChartWinds,
        /// How a slit's two sides turn about the chart's axis, asked of
        /// both together: Positive where each winds once, Negative where
        /// either comes back, Zero where one has no turn.
        SidesTurn,
        /// Some vertex of a cycle is on the chart's axis.
        MeetsAxis,
        /// A band's two boundaries are in order.
        BandCornersOrdered,
        /// A seam has a length.
        SeamStretch,
        /// The wall has a thickness.
        Thickness,
        /// One rim is inside the other.
        RimNesting,
        /// Two walls' footprints are apart.
        FootprintSeparation,
        /// Two splits of a moved wall's arc are in order.
        WallArcSplit,
        /// An arc leaves its corner on the line for good.
        WallArcLeaves,
        /// A piece's ball misses the line.
        WallBallMisses,
        /// A piece meets the line at its corner at most.
        WallPieceClear,
        /// A piece's ball is wide.
        WallBallRadius,
        /// Two moved walls' boxes are apart.
        MovedWallsApart,
        /// Two walls have an extent.
        WallsExtent,
        /// Two walls drift apart by less than the thickness.
        WallsAntiparallel,
        /// Two walls' normals are opposed.
        WallsAntiparallelCosine,
        /// Two walls leave room between their offsets.
        WallClearance,
        /// Two moved walls have an extent.
        MovedWallsExtent,
        /// Two moved walls' planes cross.
        MovedWallsTransversal,
        /// A piece is left beside a joint.
        MovedWallsBesideJoint,
        /// Two moved walls overlap along their line.
        MovedWallsOverlap,
        /// Which side of the line a point is on.
        MovedWallSide,
        /// Which of two crossings comes first along the line.
        MovedWallOrder,
    }
}

/// **Why a wall thickness builds no thin solid**: the one mint's refusal,
/// or the band's verdict on a size.
#[derive(Clone, Debug, PartialEq)]
pub enum ThicknessRefusal {
    /// The thickness is no size ([`geom_core::Size::given`]): a zero,
    /// a negative, NaN or an unbounded value, told as given.
    Size(geom_core::SizeRefusal),
    /// The thickness is a size the band does not decide positive
    /// (`ShellRead::Thickness`).
    Band(ThicknessVerdict),
}

/// **The band's verdict on a minted thickness, when not positive.** A
/// minted size is above zero somewhere, so `ShellRead::Thickness` never
/// decides it negative: what is left is zero or no decision.
#[derive(Clone, Debug, PartialEq)]
pub enum ThicknessVerdict {
    /// Decided zero: under the band's zero.
    Zero,
    /// Undecided: in the band, or an enclosure the band cannot sign.
    Undecided(geom_core::Indeterminate),
}

/// Typed refusal of the shell verb (closed enum, D4 ¶3).
#[derive(Clone, Debug)]
pub enum ShellError<T: Real> {
    /// The committed tolerance admits no ambiguity band, so no
    /// margined predicate in this verb has a verdict to give. The
    /// band is derived at the door from the tolerance witness alone;
    /// this is that derivation's own refusal, carried verbatim.
    Band {
        /// The band constructor's typed refusal.
        error: BandError,
    },
    /// The wall thickness is no size, or a size the band does not
    /// certify positive (`ShellRead::Thickness`): a zero or negative wall is
    /// not a thin solid, an unbounded one moves no face, and the
    /// ambiguity band escalates rather than guessing.
    Thickness {
        /// The thickness as given, echoed as data.
        thickness: T,
        /// Which read refused it.
        refusal: ThicknessRefusal,
    },
    /// The body carries no solid, so there is nothing to thicken.
    /// This is an EMPTY operand, not an unsupported arity: shelling is
    /// a per-solid verb and applies to every solid a body has, so any
    /// positive count builds and only zero has no construction to run.
    NoSolid,
    /// A solid's shells could not be told apart into one outer
    /// boundary and its voids: a solid stores no such designation, so
    /// the roles are read off the shells' faces
    /// ([`crate::props::shell_role`]), and that reading refused. Read
    /// once per HOLLOW solid, over that solid's own shells only.
    Roles {
        /// The classifier's typed refusal, verbatim.
        error: crate::props::ShellClassifyError,
    },
    /// The re-partition of an operand void and its dilated twin into a
    /// solid of their own refused. The keys are the shell op's own —
    /// the void is one of the sealed arm's decided void list, its twin
    /// is the graft map's answer for it — so the ownership door's
    /// refusal is an operation refusal, never an argument miss
    /// ([`EulerOpError::from_driver`]).
    Partition {
        /// The operand void whose thin solid could not be minted.
        shell: ShellKey,
        /// The ownership door's typed refusal.
        error: EulerOpError,
    },
    /// **The closed-form wall-clearance gate.** Two planar faces of the
    /// operand face each other across material thinner than the walls that
    /// stand there (`2t`, or `t` where one of the two is designated open),
    /// so their inward offsets cross and the cavity self-intersects. This
    /// is the collision class no per-face margin can see: a plane's
    /// reach is unbounded, so every per-face decide is vacuous while
    /// the walls march through each other.
    ///
    /// The gate is CONSERVATIVE by construction (footprint overlap is
    /// tested in projection, which can report an overlap that the true
    /// footprints do not have), so it may refuse a body that would
    /// have shelled — never the reverse.
    WallClearance {
        /// One of the two facing planar faces.
        face: FaceKey,
        /// The other.
        other: FaceKey,
        /// The measured distance between their planes, in meters.
        gap: T,
        /// What the walls need between them: `2t`, or `t` where one of the
        /// two faces is designated open.
        needed: T,
    },
    /// **Two moved walls meeting at an angle cross.** Two planar faces
    /// of one solid that are not parallel have inward offsets whose
    /// regions overlap along the line their moved planes share
    /// ([`moved_walls_cross`]), away from any moved edge the two share:
    /// somewhere between the two faces the material is thinner than the
    /// two walls, so the cavity would self-intersect. A touch there,
    /// other than at a shared vertex, refuses too.
    /// [`ShellError::WallClearance`] is the same collision on a pair
    /// that faces squarely; this is the pair at an angle, which has no
    /// single gap to report.
    ///
    /// Lines, circles and ellipses are cut exactly, a conic at its
    /// roots. A spiric or spline edge is cut on its carrier, never short
    /// of the arc: to within a few bands while its split budget lasts,
    /// and wider past it, so the read may refuse a pair whose walls
    /// clear by less than that, never the reverse.
    OffsetsCross {
        /// One of the two planar faces.
        face: FaceKey,
        /// The other.
        other: FaceKey,
        /// How far, along the line the two moved planes share, the two
        /// moved faces overlap, in meters: zero when they only touch.
        overlap: T,
        /// The wall thickness the shell was asked for.
        thickness: T,
    },
    /// **The cavity crosses itself.** Where the shell asks
    /// ([`CavityGate`]), the moved clone is asked E7's self-intersection
    /// question over each operand solid's faces before it is inserted
    /// ([`cavity_embedded`]), and two points of one solid's faces that
    /// are not one point of its boundary were found coincident: somewhere
    /// the material is thinner than the two walls, on any carrier and
    /// at any angle. [`ShellError::WallClearance`] and
    /// [`ShellError::OffsetsCross`] are the closed-form planar readings
    /// of the same collision, which carry a measured gap; this one
    /// carries the witness instead.
    CavityCrosses {
        /// The operand face whose moved wall holds the first point.
        face: FaceKey,
        /// The operand face whose moved wall holds the second; `face`
        /// itself when one wall folds through itself.
        other: FaceKey,
        /// The witness, its charts the moved faces': two points of
        /// pieces that do not meet decided coincident, or a path of one
        /// wall shown to pass through the other
        /// ([`crate::clearance::Crossing`]).
        crossing: crate::clearance::Crossing,
    },
    /// **The cavity's self-intersection question refused**: the engine
    /// could not certify the moved clone embedded, so it is not
    /// inserted ([`cavity_embedded`]). The engine's refusal, verbatim;
    /// its face keys are the operand's, which the clone keeps.
    CavityUncertified {
        /// The clearance engine's typed refusal.
        refusal: crate::clearance::EngineRefusal,
    },
    /// A chart worn by several faces of ONE solid has faces with
    /// DIFFERENT orientation bits, so "inward" is not one direction for
    /// it. A solid moves its wearers of a chart as one; a mixed-sense
    /// group has no single inward to move them by. Wearers on different
    /// solids are different groups, so two solids resting on one chart
    /// with opposed senses shell independently.
    ChartSenseMixed {
        /// A face of the chart.
        face: FaceKey,
        /// A face of the same chart and solid with the opposite sense.
        other: FaceKey,
    },
    /// A face's inward offset refused. This is the validity gate AND
    /// the evidence in one: the margin that says the offset has not
    /// reached its own reach is the margin that says the cavity is
    /// strictly inside.
    Face {
        /// The face whose offset refused.
        face: FaceKey,
        /// The face-replacement door's typed refusal, verbatim.
        error: Box<ReplaceFaceError<T>>,
    },
    /// A designated open face does not resolve in the operand.
    OpenFaceStale {
        /// The unresolvable designation.
        face: FaceKey,
    },
    /// A face was designated open twice.
    OpenFaceRepeated {
        /// The repeated designation.
        face: FaceKey,
    },
    /// Every face of a shell was designated open: there would be no
    /// wall left to show a thickness, and no boundary to rim.
    OpenFacesExhaustShell {
        /// The shell whose faces were all designated.
        shell: ShellKey,
    },
    /// Removing the designated faces disconnects a shell's boundary:
    /// the remaining faces fall into more than one component, so the
    /// rims would bound separate pieces rather than one thin solid.
    OpenFacesDisconnect {
        /// The shell the designation cut in two.
        shell: ShellKey,
        /// How many components the remainder falls into.
        components: usize,
    },
    /// A designated face shares its chart with faces of its own solid
    /// that were NOT designated. The offset doors move a solid's wearers
    /// of a chart as one — the group door's own contract — so a chart
    /// cannot stay for one face and go in for another.
    OpenFaceChartPartial {
        /// The designated face.
        face: FaceKey,
        /// A face of the same chart and solid that was not designated.
        other: FaceKey,
    },
    /// The void-insertion door refused.
    Insert {
        /// The door's typed refusal, verbatim.
        error: VoidInsertError,
    },
    /// **The rim the designation asks for is not expressible.** The
    /// surgery builds three output shapes: on a chart that does not
    /// wrap its period, one rim face bounded by the designated face's
    /// boundary with the counterpart's as a disjoint ring (and one more
    /// per hole); on a chart that wraps through a pole, a seamed band
    /// keeping the chart's branches and seams; on a chart that wraps
    /// between two boundaries, two seamed bands, one at each. The rim of
    /// this designated face is none of them: the chart could not be
    /// reduced to the face the glue needs (its faces do not merge into
    /// one region, or a slit is neither a hole's nor a band's seam); the
    /// cavity counterpart's boundary meets the designated face's own
    /// boundary rather than sitting strictly inside it; the two
    /// boundaries' holes do not correspond; or a wrapping chart is not
    /// the band its surgery cuts (neither one face whose seam ends at a
    /// pole nor two branches whose seams meet at one, not one face
    /// walking one seam, or the counterpart's corners not
    /// projecting onto the seam strictly inside it, in order). `what`
    /// names which.
    ///
    /// Refused rather than answered wrongly — a body whose face
    /// carries a ring standing on its own outer loop passes every
    /// structural tier and then refuses to tessellate, which is the
    /// class this refusal closes at the door.
    OpenFaceRimNotExpressible {
        /// The designated face.
        face: FaceKey,
        /// Which of the shapes above it is.
        what: &'static str,
    },
    /// The rim surgery's Euler step refused.
    Rim {
        /// The designated face whose rim could not be minted.
        face: FaceKey,
        /// The operator's typed refusal.
        error: EulerOpError,
    },
    /// A margined predicate escalated: the margin landed in the
    /// ambiguity band or was poisoned (escalate-never-guess, D4 ¶3).
    Escalated {
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// A wall seam the rim surgery shortens to the cavity's corner,
    /// stored as the pair its two faces under-determine, reads mixed
    /// over its kept stretch when the must-carry rule is asked again
    /// ([`geom_brep::reask_pair`]): a corner at one station and smooth
    /// at its neighbour, or readings of the seam that disagree.
    RimSeamMixed {
        /// The seam.
        edge: EdgeKey,
        /// The readings that disagree.
        stations: geom_brep::MixedStations,
    },
    /// The join the shell ends with ([`crate::Body::join_edges`](crate::construction::Construct::join_edges))
    /// refused on the assembled body.
    Join {
        /// Why the join refused, typed and keyless.
        refusal: crate::JoinRefusal,
    },
    /// A contact record of the operand does not carry onto the thin
    /// solid through the shell's lineage
    /// ([`crate::ContactRecords::carried_through`]).
    Carry {
        /// The carry's refusal.
        refusal: crate::CarryRefusal,
    },
    /// The assembled result is not a finished body
    /// ([`crate::AtRestPolicy::finish`]), or the moved cavity's rows do
    /// not complete before its walls are asked, so it is discarded: every
    /// finding, each read through its family. Also the cavity where
    /// tier 3's local battery refuses it before it is inserted
    /// ([`cavity_embedded`]).
    NotValid {
        /// The finish's findings.
        findings: crate::NotFinished,
    },
}

impl<T: Real> ShellError<T> {
    /// **The cap this refusal reached**, or `None` where more work is
    /// not what it lacks: a wall's fit, at the cavity or at a rim's lift
    /// ([`ReplaceFaceError::capped`]), and the one question under this
    /// verb that spends an allowance.
    #[must_use]
    pub fn capped(&self) -> Option<geom_core::descent::Capped> {
        match self {
            Self::Face { error, .. } => error.capped(),
            Self::Band { .. }
            | Self::Thickness { .. }
            | Self::NoSolid
            | Self::Roles { .. }
            | Self::Partition { .. }
            | Self::WallClearance { .. }
            | Self::OffsetsCross { .. }
            | Self::CavityCrosses { .. }
            | Self::CavityUncertified { .. }
            | Self::ChartSenseMixed { .. }
            | Self::OpenFaceStale { .. }
            | Self::OpenFaceRepeated { .. }
            | Self::OpenFacesExhaustShell { .. }
            | Self::OpenFacesDisconnect { .. }
            | Self::OpenFaceChartPartial { .. }
            | Self::Insert { .. }
            | Self::OpenFaceRimNotExpressible { .. }
            | Self::Rim { .. }
            | Self::Escalated { .. }
            | Self::RimSeamMixed { .. }
            | Self::Join { .. }
            | Self::Carry { .. } => None,
            Self::NotValid { findings } => findings.capped(),
        }
    }

    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use geom_brep::recourse::read_at;
        match self {
            Self::Band { error } => write!(f, "{error}"),
            Self::Thickness {
                thickness,
                refusal: ThicknessRefusal::Band(_),
            } => write!(
                f,
                "the wall thickness ({thickness}) is not certifiably positive. Recourse: \
                 supply a positive thickness",
                thickness = geom_core::prose::computed(thickness, geom_core::Dimension::Length)
            ),
            Self::Thickness {
                refusal: ThicknessRefusal::Size(refusal),
                ..
            } => write!(
                f,
                "the wall thickness is no size: {refusal}. Recourse: supply a {supply} \
                 thickness",
                supply = refusal.wanted(),
            ),
            Self::NoSolid => write!(
                f,
                "the body carries no solid, so there is no material to thicken. Recourse: shell \
                 a body that has a solid"
            ),
            Self::Roles { error } => write!(
                f,
                "the body's shells could not be sorted into one outer boundary and its \
                 voids: {}",
                read_at(error, at)
            ),
            Self::Partition { shell, error } => write!(
                f,
                "the thin solid around void {shell} could not be partitioned out: {}",
                read_at(error, at)
            ),
            Self::WallClearance { gap, needed, .. } => write!(
                f,
                "two faces face each other across {gap} of material and the walls between them \
                 need {needed}, so no room is left for a hollow. Recourse: \
                 {THINNER_WALL}",
                gap = geom_core::prose::computed(gap, geom_core::Dimension::Length),
                needed = geom_core::prose::computed(needed, geom_core::Dimension::Length)
            ),
            Self::OffsetsCross { .. } => write!(
                f,
                "two faces that meet at an angle have less material between them than two \
                 walls somewhere along their overlap, so their inward offsets cross and the \
                 cavity would self-intersect. Recourse: {THINNER_WALL}"
            ),
            Self::CavityCrosses { .. } => write!(
                f,
                "two of the thin solid's inner walls meet where the material is thinner than \
                 two walls, so the cavity would self-intersect. Recourse: {THINNER_WALL}"
            ),
            Self::CavityUncertified { refusal } => write!(
                f,
                "whether the thin solid's inner walls stay clear of each other could not be \
                 certified: {}. {}",
                embedding_refusal_said(refusal),
                embedding_refusal_ending(refusal, WALL_OR_GEOMETRY)
            ),
            Self::ChartSenseMixed { .. } => write!(
                f,
                "two faces share a surface but not an orientation, so \"inward\" is not one \
                 direction for it. {NOT_YET_ENDING}"
            ),
            Self::OpenFaceChartPartial { .. } => write!(
                f,
                "a face was designated open but another face on its chart was not, and a \
                 chart opens as one. Recourse: designate every face of that chart, or none"
            ),
            Self::OpenFaceRimNotExpressible { what, .. } => write!(
                f,
                "the rim of an open face is not a shape the shell op can build: {what}. \
                 {NOT_YET_ENDING}"
            ),
            Self::Face { error, .. } => {
                write!(
                    f,
                    "a face could not be offset inward: {}",
                    core::fmt::from_fn(|f| AsShelled(error, at).write(f))
                )
            }
            Self::OpenFaceStale { .. } => {
                write!(
                    f,
                    "a designated open face is not in the body. Recourse: designate a face of \
                     this body"
                )
            }
            Self::OpenFaceRepeated { .. } => write!(
                f,
                "a face was designated open twice. Recourse: designate each face once"
            ),
            Self::OpenFacesExhaustShell { .. } => write!(
                f,
                "every face of a shell was designated open, leaving nothing to carry a wall. \
                 Recourse: leave at least one face closed"
            ),
            Self::OpenFacesDisconnect { components, .. } => write!(
                f,
                "removing the designated faces splits a shell's boundary into {components} \
                 pieces, which would not make one thin solid. Recourse: designate faces whose \
                 removal leaves one connected boundary"
            ),
            // The shell op certifies its own cavities, so the door
            // refusing one is the op's defect.
            Self::Insert { error } => write!(
                f,
                "the cavity could not be inserted: {error}. {KERNEL_DEFECT_ENDING}"
            ),
            Self::Rim { face, error } => {
                write!(
                    f,
                    "the rim surgery on face {face} refused: {}",
                    read_at(error, at)
                )
            }
            // The shell op takes no declaration: its levers are the
            // wall and the geometry.
            Self::Escalated { source } => write!(
                f,
                "{}",
                source.undecided(
                    "whether the thin solid's walls and rims stay clear of each other",
                    source.ending(WALL_OR_GEOMETRY),
                )
            ),
            Self::RimSeamMixed { stations, .. } => write!(
                f,
                "a wall seam the rim shortens, {stations}. {}",
                stations.ending(
                    format_args!("Recourse: {WALL_OR_GEOMETRY}"),
                    geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
                )
            ),
            Self::Join { refusal } => {
                write!(f, "the assembled thin solid: {}", read_at(refusal, at))
            }
            Self::Carry { refusal } => refusal.write_at_a_door(f),
            Self::NotValid { findings } => write!(
                f,
                "the assembled thin solid is not a finished body, so it is discarded: {}",
                read_at(findings, at)
            ),
        }
    }
}

geom_brep::ended_by_write!([T: Real] ShellError<T>);

impl<T: Real> std::error::Error for ShellError<T> {}

/// **A face-replacement refusal as the shell op's user reads it.** The
/// shell op makes every offset-door call itself, so an arm that asks
/// the caller to fix the call is the op's own defect here; and it
/// moves each face by the wall thickness, signed by the face's sense,
/// so an arm about the offset's length speaks of the wall. Every other
/// arm reads as the door's own refusal.
struct AsShelled<'a, T: Real>(&'a ReplaceFaceError<T>, Option<geom_brep::recourse::ReadAt>);

/// The lever of every refusal a thinner wall answers.
const THINNER_WALL: &str = "use a thinner wall";

/// The lever of every refusal the wall or the geometry answers.
const WALL_OR_GEOMETRY: &str = "change the wall thickness, or move the geometry";

/// A refusal of an op's embedding question over the walls it moved (the
/// cavity's here, a drafted wall's in [`crate::draft`]) in words, its
/// faces unnamed: the payload names them, and they are keys the user
/// never saw.
pub(crate) fn embedding_refusal_said(
    refusal: &crate::clearance::EngineRefusal,
) -> std::borrow::Cow<'static, str> {
    use crate::clearance::EngineRefusal as R;
    match refusal {
        R::Sliver { near: None, .. } => "a separation sits wholly inside the ambiguity band".into(),
        R::Sliver { near: Some(_), .. } => {
            "a part of a wall's boundary was found within the band of a wall it meets".into()
        }
        R::BandGap { near: None, .. } => {
            "two walls that share nothing may stand within the ambiguity band's width: \
             the least their distance can be is inside it"
                .into()
        }
        R::BandGap { near: Some(_), .. } => {
            "a part of a wall's boundary may stand within the ambiguity band's width of a wall \
             it meets: the least its distance can be is inside it"
                .into()
        }
        R::Budget { .. } => {
            "the search spent its budget with pairs of walls still undecided".into()
        }
        R::Floor { .. } => {
            "the search could cut no finer, at the resolution of a coordinate, with a pair of \
             walls still undecided"
                .into()
        }
        R::BracketBudget { near: Some(_), .. } => {
            "a part of a wall's boundary may stand within the ambiguity band's width of a wall \
             it meets, undecided when the search for its distance spent its budget"
                .into()
        }
        R::BracketBudget { near: None, .. } => {
            "two walls that share nothing may stand within the ambiguity band's width, \
             undecided when the search for their distance spent its budget"
                .into()
        }
        R::Unsupported { carrier, .. } => {
            format!("a wall is {carrier}, which the certificate does not read").into()
        }
        R::PoisonEnclosure { .. } => "a separation between two walls did not evaluate".into(),
        R::WitnessUnverified { .. } => {
            "a crossing the interval pass found was not confirmed".into()
        }
        R::Uncertified { arm, spent, .. } => format!(
            "two walls touch where the {} certificate does not discharge them{}",
            arm.name(),
            spent.map_or("", |_| ", with the search's budget spent")
        )
        .into(),
        R::TangentContact { radius, failed, .. } => format!(
            "two walls leave what they share along one tangent ray, and at a point of it {}",
            failed.clause(*radius)
        )
        .into(),
        R::CollapsedChart { .. } => {
            "a wall's chart collapses a side to a point the certificate does not read there".into()
        }
        R::TurnContradicted { .. } => {
            "two walls leave an edge they share the other way than the validity check read \
             there"
                .into()
        }
        R::EmptyScope { .. } => "no wall was put to it".into(),
        R::BoxDependent { .. } => {
            "an upper bound's pair was confirmed at one point only, which this question \
             never asks"
                .into()
        }
        R::MaterialUnread { .. } => {
            "a part of one side was not read against the other's material, which this \
             question never asks"
                .into()
        }
    }
}

/// The ending of a refusal of an op's embedding question over
/// faces it moved (the cavity's here, a drafted wall's in
/// [`crate::draft`]): a refinement the band, a budget or the `f64` grid
/// stopped is ended by the op's own `lever`, a carrier or touching pair no
/// certificate reads yet is not yet built,
/// and a scope with no face or a chart that did not evaluate is the
/// op's defect, since the op built every chart it hands the engine.
pub(crate) fn embedding_refusal_ending(
    refusal: &crate::clearance::EngineRefusal,
    lever: &str,
) -> std::borrow::Cow<'static, str> {
    use crate::clearance::EngineRefusal as R;
    match refusal {
        R::Sliver { .. }
        | R::BandGap { .. }
        | R::BracketBudget { .. }
        | R::Budget { .. }
        | R::Floor { .. }
        | R::WitnessUnverified { .. }
        | R::TangentContact { .. }
        | R::Uncertified { spent: Some(_), .. } => format!("Recourse: {lever}").into(),
        R::Unsupported { .. } | R::Uncertified { spent: None, .. } | R::CollapsedChart { .. } => {
            NOT_YET_ENDING.into()
        }
        // An embedding is the strict question, which has no upper bound
        // to prove, so a pointwise-only proof is the engine's defect.
        R::PoisonEnclosure { .. }
        | R::EmptyScope { .. }
        | R::BoxDependent { .. }
        | R::MaterialUnread { .. }
        | R::TurnContradicted { .. } => KERNEL_DEFECT_ENDING.into(),
    }
}

/// `". {ending}"`, or nothing for a payload read at no door.
fn ended(ending: Option<impl core::fmt::Display>) -> impl core::fmt::Display {
    core::fmt::from_fn(move |f| match &ending {
        Some(ending) => write!(f, ". {ending}"),
        None => Ok(()),
    })
}

impl<T: Real> AsShelled<'_, T> {
    /// The face-replacement refusal as the shell op's user reads it,
    /// ended at the door it carries, or its payload alone at none.
    fn write(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use ReplaceFaceError as R;
        use geom_brep::offset_meters::{Meter, MeterError as M};
        use geom_brep::recourse::{Refused, read_at};
        let at = self.1;
        use geom_brep::{OffsetError as O, OffsetFitError as F};
        let asked = match self.0 {
            R::StaleFace { .. } => Some("a face that is not in the body"),
            R::EmptyGroup => Some("no face"),
            R::GroupChartsDiffer { .. } | R::TogetherChartMixed { .. } => {
                Some("faces of different surfaces as one")
            }
            R::SharedSurfaceKey { .. } => Some("part of one surface's faces"),
            R::TogetherFaceRepeated { .. } => Some("one face twice"),
            R::TogetherPartialSet { .. } => Some("part of a solid's faces"),
            _ => None,
        };
        if let Some(asked) = asked {
            return write!(
                f,
                "the shell op asked to offset {asked}, which it never does. \
                 {KERNEL_DEFECT_ENDING}"
            );
        }
        match self.0 {
            R::ReanchorCollapse { offset, .. } => write!(
                f,
                "a wall {} thick reaches or passes the far end of an edge beside the face, \
                 which would leave that edge no length. Recourse: use a wall thinner than that \
                 edge is long",
                geom_core::prose::computed(&offset.abs(), geom_core::Dimension::Length)
            ),
            R::MovedEdgesMeet { .. } => write!(
                f,
                "a wall this thick carries an edge of a face into another edge of that face, \
                 where the two share no corner, and the shell adds none. Recourse: \
                 {THINNER_WALL}, or, where one of them is a round wall's seam, turn that wall \
                 so that the seam stands clear of the other"
            ),
            R::MovedEdgeMeetsItself { .. } => write!(
                f,
                "a wall this thick carries an edge of the face into itself: the face turns too \
                 tightly, or passes too near itself, for it. Recourse: {THINNER_WALL}"
            ),
            R::MovedEdgeItselfUnread { why, .. } => write!(
                f,
                "whether a wall this thick carries an edge of the face into itself{}{}",
                crate::validate::self_meeting_words(why),
                ended(at.map(|at| {
                    crate::validate::moved_onto_itself_end(why, THINNER_WALL).render(at)
                }))
            ),
            R::MovedCornersPass {
                cause: crate::replace_face::PassCause::UsedUp(face),
                ..
            } => write!(
                f,
                "a wall this thick leaves {face} no width: the walls on either side of it meet \
                 across it. Recourse: {THINNER_WALL}"
            ),
            R::MovedCornersPass {
                cause: crate::replace_face::PassCause::Seam,
                ..
            } => write!(
                f,
                "a wall this thick carries two corners of a face past each other along the edge \
                 between them. Recourse: {THINNER_WALL}, or turn a round wall so that its seam \
                 stands farther from the other corner"
            ),
            R::CutNotLaid { why, .. } => why.write(f, "thinner or thicker wall"),
            R::MovedCornersPass {
                cause: crate::replace_face::PassCause::Unnamed,
                ..
            } => write!(
                f,
                "a wall this thick carries two corners of a face past each other along the edge \
                 between them. Recourse: {THINNER_WALL}"
            ),
            R::CornerSection {
                verdict: verdict @ crate::offset_derive::CornerVerdict::NoRoot,
                ..
            } => write!(
                f,
                "a wall this thick leaves a corner of a face no place on an edge beside it: \
                 {verdict}. Recourse: {THINNER_WALL}, or turn a round wall so that its seam \
                 stands clear of the corner"
            ),
            R::CornerSection {
                verdict: crate::offset_derive::CornerVerdict::ComesBack { offset },
                ..
            } => write!(
                f,
                "a wall {} thick leaves a corner of a face no place on an edge beside it: the \
                 edge turns back through the face before it reaches the wall's inner side. \
                 Recourse: {THINNER_WALL}",
                geom_core::prose::computed(&offset.abs(), geom_core::Dimension::Length)
            ),
            R::CornerSection {
                verdict:
                    verdict @ (crate::offset_derive::CornerVerdict::PathUnread { .. }
                    | crate::offset_derive::CornerVerdict::ReturnUnread { .. }),
                ..
            } => write!(
                f,
                "where a wall this thick puts a corner of a face was not settled: {verdict}. \
                 Recourse: {THINNER_WALL}"
            ),
            R::ApexWindow { .. } => write!(
                f,
                "the wall is thick enough to carry part of the cone face to or past the cone's \
                 apex. Recourse: {THINNER_WALL}"
            ),
            R::ApexInsideFace { .. } => write!(
                f,
                "a wall this thick puts the tip of a cone inside the cone's own face, where no \
                 corner stands, and the shell adds none. Recourse: {THINNER_WALL}"
            ),
            R::Offset {
                error: O::RadiusFloor { kind, realized },
                ..
            } => write!(
                f,
                "a wall this thick leaves the {} face a radius of {realized}, at or below \
                 zero. Recourse: use a wall thinner than the face's radius",
                kind.adjective(),
                realized = geom_core::prose::computed(realized, geom_core::Dimension::Length)
            ),
            R::Offset {
                error: O::TorusRing { realized_minor },
                ..
            } => write!(
                f,
                "a wall this thick grows the toroidal face's tube radius to {realized_minor}, \
                 as large as its ring radius, so the face would cross itself. Recourse: \
                 {THINNER_WALL}",
                realized_minor =
                    geom_core::prose::computed(realized_minor, geom_core::Dimension::Length)
            ),
            R::Fit {
                error: fit @ F::Meter(error),
                ..
            } if error.meter() == Meter::CurvatureHeadroom => {
                let ending = ended(at.map(|at| error.ending_with_lever(THINNER_WALL, at)));
                match error {
                    M::CurvatureHeadroom {
                        reach,
                        verdict: verdict @ Refused::Negative { .. },
                        ..
                    } => write!(
                        f,
                        "a wall this thick passes the face's radius of curvature on the wall's \
                         side, {} m (margin {} m), so its offset folds over itself{ending}",
                        geom_core::Readable(*reach),
                        verdict.margin().readable()
                    ),
                    M::CurvatureHeadroom {
                        reach,
                        verdict: verdict @ Refused::Zero(_),
                        ..
                    } => write!(
                        f,
                        "a wall this thick is not shown below the face's radius of curvature on \
                         the wall's side, {} m (margin {} m), so its offset may fold{ending}",
                        geom_core::Readable(*reach),
                        verdict.margin().readable()
                    ),
                    M::Escalated { .. } | M::NormalFloor { .. } => match at {
                        Some(at) => f.write_str(&fit.render_with_lever(THINNER_WALL, at)),
                        None => write!(f, "{fit}"),
                    },
                }
            }
            R::Fit {
                error:
                    F::BoundNotFinite {
                        out,
                        open,
                        d,
                        tolerance,
                        best: None,
                        ..
                    },
                ..
            } => write!(
                f,
                "{}, for a wall {} m thick, so it is not certified to {tolerance} m. Recourse: \
                 use a thicker wall",
                geom_brep::offset_fit::stopped_open(*out, *open),
                d.abs()
            ),
            R::Fit {
                error:
                    F::OpenAtWall {
                        capped,
                        open,
                        d,
                        tolerance,
                        ..
                    },
                ..
            } => write!(
                f,
                "{}, for a wall {} m thick, so it is not certified to {tolerance} m. Recourse: \
                 {}, or use a thicker wall",
                geom_brep::offset_fit::stopped_open(Some(capped.ran_out()), *open),
                d.abs(),
                capped.lever()
            ),
            // The thickness gate passes only a finite, positive wall, and
            // the tolerance is the run's witness.
            R::Fit {
                error: F::InvalidRequest { d, tolerance },
                ..
            } => write!(
                f,
                "the shell op asked to fit an offset of {d} m at a tolerance of {tolerance} m, \
                 which its thickness gate and its tolerance never allow. {KERNEL_DEFECT_ENDING}"
            ),
            error => write!(f, "{}", read_at(error, at)),
        }
    }
}

// ---------------------------------------------------------------------
// The birth record
// ---------------------------------------------------------------------

/// Everything [`shell`] / [`shell_open`] built: the thin solid and the
/// birth record its consumers name entities through.
#[derive(Debug)]
pub struct Shelled<T: crate::props::AtRestPolicy> {
    /// The thin solids, finished — one per operand SHELL of every
    /// operand SOLID, in one body. A plain single-solid operand yields
    /// exactly one; a hollow one yields `k + 1` for its `k` voids; a
    /// multi-solid operand yields every solid's, side by side.
    pub body: T::Finished,
    /// The mint-time naming facts of the construction that built it.
    pub naming: ShellNaming,
    /// The least work factor at which the shell would have been built
    /// ([`WorkNeed`]).
    pub need: WorkNeed,
    /// What the shell's gate decided of the cells the shell made, against
    /// the other solids ([`crate::MadeRead`]). A record of the body cites
    /// its rows by their place here, the shell's only ones.
    pub made: crate::MadeRead,
}

impl<T: crate::props::AtRestPolicy> Shelled<T> {
    /// **What the shell made of each operand cell** (D1), read through
    /// the closing join. The outer walls keep their operand keys and
    /// their places. The rim surgery opens each designated chart: on the
    /// outer shell, every designated face is divided into the rim, the
    /// region at each further boundary ([`RimNaming::holes`]) and the
    /// face itself where it is a branch of a seamed band, the rings'
    /// edges and vertices minted in it; a divided seam
    /// ([`RimNaming::seam_pieces`]) into its pieces and the ring corners
    /// its pieces end on; and an operand seam, slit or apex the chart
    /// reduction retired ([`ShellNaming::dead`]) into the outer rims,
    /// one of which holds what is left of it. The opening is named as
    /// no removed member: a record on a designated face or seam is read
    /// against those cells and lands on them or refuses stale.
    /// On a void, the designated faces are removed, the rim being their
    /// cavity twin's. The cavity twins are new cells and no operand
    /// record names one, so a twin the reduction or the glue retired has
    /// no fate here. Any other operand cell whose geometry the shell
    /// changed under its key is read, not kept: the lineage carries the
    /// operand's geometry ([`crate::Lineage::from_source`]).
    #[must_use]
    pub fn lineage(&self) -> crate::Lineage {
        lineage(&self.body, &self.naming)
    }
}

/// [`Shelled::lineage`] over the thin solid `body` and its birth record,
/// before the door's finish: what the door carries its operand's
/// records through.
fn lineage<T: Real>(body: &Body<T>, naming: &ShellNaming) -> crate::Lineage {
    {
        use crate::Cell;
        use crate::lineage::{Division, Fate};
        let outer: Vec<&RimNaming> = naming
            .rims
            .iter()
            .filter(|rim| rim.side == RimShell::Outer)
            .collect();
        let rims = |rim: &RimNaming| -> Vec<Cell> {
            core::iter::once(rim.rim)
                .chain(rim.holes.iter().map(|h| h.face))
                .map(Cell::Face)
                .collect()
        };
        let ring_vertices = |rim: &RimNaming| -> Vec<VertexKey> {
            rim.ring_vertices
                .iter()
                .chain(rim.holes.iter().flat_map(|h| &h.ring_vertices))
                .map(|row| row.0)
                .collect()
        };
        let rings = |rim: &RimNaming| -> Vec<Cell> {
            rim.ring_edges
                .iter()
                .chain(rim.holes.iter().flat_map(|h| &h.ring_edges))
                .map(|row| Cell::Edge(row.0))
                .chain(ring_vertices(rim).into_iter().map(Cell::Vertex))
                .collect()
        };
        let every_rim: Vec<Cell> = outer.iter().flat_map(|rim| rims(rim)).collect();
        let opened = |pieces: Vec<Cell>, minted: Vec<Cell>| {
            Fate::Divided(Division {
                pieces,
                minted,
                removed: Vec::new(),
            })
        };
        // Every statement divides or removes, and two of one cell merge.
        let remove = |lineage: crate::Lineage, cell: Cell, fate: Fate| {
            lineage
                .with_division(cell, fate)
                .unwrap_or_else(|e| unreachable!("the shell keeps no cell it states: {e:?}"))
        };
        let mut lineage = crate::Lineage::new().through_joins(&naming.edge_joins);
        // `dead` is in result keys, and the reductions and the glue kill
        // cavity twins too, cells the operand never had: a fate is stated
        // only for a retired key the operand carried.
        let (minted_edges, minted_vertices) = naming.row_mints();
        for &e in naming
            .dead
            .edges
            .iter()
            .filter(|e| !minted_edges.contains(e))
        {
            lineage = remove(
                lineage,
                Cell::Edge(e),
                opened(every_rim.clone(), Vec::new()),
            );
        }
        for &v in naming
            .dead
            .vertices
            .iter()
            .filter(|v| !minted_vertices.contains(v))
        {
            lineage = remove(
                lineage,
                Cell::Vertex(v),
                opened(every_rim.clone(), Vec::new()),
            );
        }
        for rim in &naming.rims {
            for &f in &rim.sources {
                let fate = match rim.side {
                    RimShell::Outer => {
                        let mut pieces = rims(rim);
                        if !pieces.contains(&Cell::Face(f)) {
                            pieces.push(Cell::Face(f));
                        }
                        opened(pieces, rings(rim))
                    }
                    RimShell::Void => Fate::Removed,
                };
                lineage = remove(lineage, Cell::Face(f), fate);
            }
            let corners = ring_vertices(rim);
            // `seam_pieces` is a map from each piece to the seam it
            // divides, the outer seam's first piece keeping its key.
            let mut divided: std::collections::BTreeMap<EdgeKey, Vec<EdgeKey>> =
                std::collections::BTreeMap::new();
            for &(piece, seam) in &rim.seam_pieces {
                divided.entry(seam).or_default().push(piece);
            }
            for (seam, mut pieces) in divided {
                pieces.sort_unstable();
                pieces.dedup();
                let mut minted: Vec<Cell> = Vec::new();
                for &e in &pieces {
                    let ends = body.edge_vertices(e).map(|(a, b)| [a, b]);
                    for v in ends.into_iter().flatten() {
                        if corners.contains(&v) && !minted.contains(&Cell::Vertex(v)) {
                            minted.push(Cell::Vertex(v));
                        }
                    }
                }
                lineage = remove(
                    lineage,
                    Cell::Edge(seam),
                    opened(pieces.into_iter().map(Cell::Edge).collect(), minted),
                );
            }
        }
        lineage.from_source(naming.source.clone())
    }
}

/// Mint-time naming facts of one shell (source keys ← the operand,
/// result keys ← the returned body). Rows are written as the doors
/// act, in the deterministic order the construction visits entities
/// (D9); rows are historical — a result key listed here may have
/// died in a LATER step, and every such death is listed in `dead`.
///
/// **Survivors keep their operand keys**, and every one of them still
/// gets a row: the result body is a clone of the operand with the
/// moved clone grafted in, so a wall face, edge or vertex — on the
/// outer shell or on a void, since the operand's own shells are never
/// regrafted — resolves in both bodies under one key. `outer`'s two
/// columns are therefore equal on every operand, and the row shape
/// does not lean on that: a consumer reads the correspondence, never
/// the identity.
///
/// The lookup doors below are the intended reading order; the `Vec`
/// rows are the data, kept public so a consumer can walk the
/// construction's own order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShellNaming {
    /// Wall face (result) ← the source face it is: every source face
    /// that was not designated open, of every shell of every solid —
    /// void faces included, since a void's wall is a wall too —
    /// in face-arena order.
    pub outer: Vec<(FaceKey, FaceKey)>,
    /// Inner (cavity) twin face (result) ← the source face it was
    /// offset from. Every source face, face-arena order — a designated
    /// face's twin is listed too; it dies in the rim surgery and is
    /// then in `dead`.
    pub inner: Vec<(FaceKey, FaceKey)>,
    /// Inner twin edge (result) ← what it is of the source edges
    /// ([`EdgeOrigin`]), edge-arena order: one source edge, but on a round
    /// wall whose cuts the inset carried past what they met.
    pub inner_edges: Vec<(EdgeKey, EdgeOrigin)>,
    /// Inner twin vertex (result) ← what it is of the source
    /// ([`VertexOrigin`]), vertex-arena order, read as `inner_edges` is.
    pub inner_vertices: Vec<(VertexKey, VertexOrigin)>,
    /// One row per designated CHART, in designation order (the order
    /// `open_faces` first names each chart).
    pub rims: Vec<RimNaming>,
    /// Result SOLID ← the operand shell whose thin wall it is, one row
    /// per operand shell in shell-arena order: the operand's own solid
    /// for its outer shell, the minted solid for each void. A
    /// single-shell operand lists one row. Historical, like `inner`: a
    /// void whose face is designated open fuses into its twin in the
    /// rim surgery, so its row then names a shell listed in
    /// `dead.shells` — the solid column stays live; a consumer that
    /// needs a live shell checks `dead` or the body.
    pub thickened: Vec<(SolidKey, ShellKey)>,
    /// What the construction retired, result keys.
    pub dead: ShellRetired,
    /// The joins the shell ended with ([`crate::Body::join_edges`](crate::construction::Construct::join_edges)), in
    /// the order made. Every row above stays as the construction wrote
    /// it, `dead` included: a join's `vertex` and `gone` are then dead
    /// but listed here, not there, and its `kept` covers what `gone` did
    /// besides its own ([`crate::join_covers`]).
    pub edge_joins: Vec<crate::EdgeJoin>,
    /// The operand's geometry before the shell wrote
    /// ([`crate::SourceGeometry`]): a record lands unread only on images
    /// that hold it. Empty on a naming no shell made, and every record is
    /// then read.
    pub source: crate::SourceGeometry,
}

impl ShellNaming {
    /// The cavity twin of a source face, in result keys. `None` for a
    /// key the operand did not hold. A twin that has since died is
    /// still answered — the rows are historical — so a consumer that
    /// needs a LIVE key checks `dead` or the body.
    #[must_use]
    pub fn inner_of(&self, source: FaceKey) -> Option<FaceKey> {
        self.inner
            .iter()
            .find(|(_, s)| *s == source)
            .map(|&(twin, _)| twin)
    }

    /// The rim row of the chart a designated face belongs to. `None`
    /// for a face that was not designated.
    #[must_use]
    pub fn rim_of(&self, designated: FaceKey) -> Option<&RimNaming> {
        self.rims.iter().find(|r| r.sources.contains(&designated))
    }

    /// The edges and vertices a row MINTS: the result half of every row
    /// whose origin is not a plain one under the same key. Survivors keep
    /// their operand keys, so a row naming a key other than its source names
    /// a cell the construction made (a cavity twin, a divided seam's later
    /// piece); one of a plain origin with its own key names one the operand
    /// carried.
    #[must_use]
    pub(crate) fn row_mints(
        &self,
    ) -> (
        std::collections::BTreeSet<EdgeKey>,
        std::collections::BTreeSet<VertexKey>,
    ) {
        let ring_edges = |rim: &RimNaming| -> Vec<(EdgeKey, EdgeOrigin)> {
            rim.ring_edges
                .iter()
                .chain(rim.holes.iter().flat_map(|h| &h.ring_edges))
                .cloned()
                .chain(
                    rim.seam_pieces
                        .iter()
                        .map(|&(p, s)| (p, EdgeOrigin::Edge(s))),
                )
                .collect()
        };
        let ring_vertices = |rim: &RimNaming| -> Vec<(VertexKey, VertexOrigin)> {
            rim.ring_vertices
                .iter()
                .chain(rim.holes.iter().flat_map(|h| &h.ring_vertices))
                .copied()
                .collect()
        };
        let edges = self
            .inner_edges
            .iter()
            .cloned()
            .chain(self.rims.iter().flat_map(ring_edges))
            .filter(|(result, source)| *source != EdgeOrigin::Edge(*result))
            .map(|(result, _)| result)
            .collect();
        let vertices = self
            .inner_vertices
            .iter()
            .copied()
            .chain(self.rims.iter().flat_map(ring_vertices))
            .filter(|(result, source)| *source != VertexOrigin::Vertex(*result))
            .map(|(result, _)| result)
            .collect();
        (edges, vertices)
    }

    /// The cavity twin of a source edge, in result keys: `None` where no
    /// one edge of the cavity is it.
    #[must_use]
    pub fn twin_edge(&self, source: EdgeKey) -> Option<EdgeKey> {
        self.inner_edges
            .iter()
            .find(|(_, s)| *s == EdgeOrigin::Edge(source))
            .map(|row| row.0)
    }

    /// The cavity twin of a source vertex, in result keys: `None` where
    /// the cavity has none.
    #[must_use]
    pub fn twin_vertex(&self, source: VertexKey) -> Option<VertexKey> {
        self.inner_vertices
            .iter()
            .find(|(_, s)| *s == VertexOrigin::Vertex(source))
            .map(|row| row.0)
    }
}

/// Which operand shell a designated chart was on — the reading every
/// other field of [`RimNaming`] takes. Decided once, in the sealed arm
/// (the operand's shell roles), and written from that decision; never
/// inferred from the result's keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RimShell {
    /// The designated chart is on the operand's OUTER shell: the
    /// designated face survives as the rim, its cavity counterpart
    /// dies, and the ring's entities are inward twins (rows verbatim
    /// from the `inner_*` rows).
    Outer,
    /// The designated chart is on an operand VOID: the counterpart's
    /// twin survives as the rim (it faces the gap), the designated
    /// face dies, the operand's void shell fuses away, and the ring's
    /// entities are the designated chart's own (each row is a plain
    /// origin with the same key; no row is an `inner_*` row).
    Void,
}

/// The rim a designated chart became.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RimNaming {
    /// The designated faces of this chart, source keys, in
    /// designation order.
    pub sources: Vec<FaceKey>,
    /// Which shell of the operand the chart was on, and so which
    /// reading `rim`, `ring`, the ring rows and `dead` take.
    pub side: RimShell,
    /// The rim face (result), now annular. With `side` `Outer` it is
    /// **`sources[0]`** — a plane chart's faces merge onto the first one
    /// designated, so a caller that wants a particular face to carry
    /// the rim's identity names it first; a chart that wraps its period
    /// keeps every face as a branch of the seamed band, and `sources[0]`
    /// is the first of them. With `side` `Void` it is the
    /// cavity counterpart's twin (`inner_of(sources[0])`), the face
    /// that survives the glue there (module docs); `sources[0]` is
    /// then in `dead.faces`.
    pub rim: FaceKey,
    /// The rim's RING (a RESULT loop key): the outer loop of the face
    /// the glue killed, as `kfmrh` returned it. The kernel names no
    /// loops to the document layer, so this is a handle into the
    /// result body, not an emitter target; `ring_edges` is the anchor
    /// a `StableName` can be minted from.
    ///
    /// **On a seamed band this key is RETIRED** (it is in `dead.loops`):
    /// the band's seams absorb the ring into its faces' outer loops, so
    /// the band carries no ring and this names the loop the glue made
    /// on the way. `ring_edges` and `ring_vertices` still hold, each row
    /// now on the outer loop of one of the band's faces.
    pub ring: LoopKey,
    /// Ring edge (result) ← the source boundary edge of the designated
    /// chart it stands for; ring cycle order. With `side` `Outer` the
    /// ring is the cavity counterpart's boundary, so each ring edge is
    /// an inward twin and every row appears verbatim in
    /// [`ShellNaming::inner_edges`]; with `side` `Void` the ring is the
    /// designated chart's OWN boundary, so each row is a plain origin
    /// with the same key and no row is an inner-twin row.
    pub ring_edges: Vec<(EdgeKey, EdgeOrigin)>,
    /// Ring vertex (result) ← the source boundary vertex it stands for;
    /// ring cycle order, with the same two readings as `ring_edges`
    /// (twin rows verbatim from [`ShellNaming::inner_vertices`] with
    /// `side` `Outer`, plain origins with the same key with `side` `Void`).
    pub ring_vertices: Vec<(VertexKey, VertexOrigin)>,
    /// One extra rim region per further boundary of the designated
    /// chart: per hole of a designated face, in pairing order; and on a
    /// chart that wraps its period between two boundaries, the band at
    /// the second one.
    pub holes: Vec<HoleRim>,
    /// Seam piece (result) ← the source seam of the designated chart it
    /// is a piece of, where the rim surgery DIVIDED a seam, every piece
    /// listed in seam order — the first keeping the divided edge's key.
    /// A chart that wraps between two boundaries divides its seam into
    /// one piece per band; with `side` `Outer` the divided edge is the
    /// source seam itself, with `side` `Void` its cavity twin (a row of
    /// [`ShellNaming::inner_edges`]). Empty on every other rim: a pole's
    /// seams are cut short, each kept whole under its key.
    ///
    /// Not a checked list of mints ([`crate::lineage::Minted`]): every
    /// row's second column is the source seam, and with `side` `Outer`
    /// the first piece keeps that very key, so its row maps the seam to
    /// itself, which a mint list refuses. The rows are a map from each
    /// piece to the seam it divides, written once per rim from two keys
    /// the surgery holds, and `Shelled::lineage` reads them as that map.
    pub seam_pieces: Vec<(EdgeKey, EdgeKey)>,
}

/// The extra rim region at one more boundary of a designated chart:
/// the region between that boundary and its cavity twin, one row per
/// region whatever its face count.
///
/// At a designated face's HOLE it is an annulus, promoted to its own
/// face (`mfkrh`) before the glue and handed the designated face's own
/// hole after it. On a chart that wraps its period between two
/// boundaries it is the band at the second boundary, which the band's
/// surgery parts off the designated face; it carries no ring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoleRim {
    /// The rim face (result): the promoted face, or the second band.
    pub face: FaceKey,
    /// The loop the promoted face carries as its RING (a RESULT loop
    /// key): the designated face's own hole, as the surgery left it.
    ///
    /// **A result key, not a source key**, and the distinction is not
    /// academic: on an extruded holed slab this key is the operand's
    /// own ring loop, while on a SLIT cap — its hole joined to its outer
    /// cycle by a slit — the designated face carries no ring at all in
    /// the operand and this loop is minted by `kemr` during the chart
    /// reduction. Reading it
    /// as a source key is right on one operand and wrong on the other,
    /// which is why the edge-level rows below exist.
    ///
    /// **On a second band this key is RETIRED** (it is in `dead.loops`),
    /// as [`RimNaming::ring`] is on a seamed band: it is the ring the
    /// cavity counterpart's second boundary became, which the band's
    /// outer loop absorbs. The rows below still hold.
    pub ring: LoopKey,
    /// Ring edge (result) ← the source boundary edge of the designated
    /// chart it stands for; the region's CAVITY-side boundary (the
    /// promoted face's outer loop, the second band's cavity twin) in
    /// cycle order, with [`RimNaming::ring_edges`]' two readings: each
    /// row verbatim from [`ShellNaming::inner_edges`] with `side`
    /// `Outer`, plain origins with the same key with `side` `Void`. This is the region's
    /// anchor in a key space the document layer can name.
    pub ring_edges: Vec<(EdgeKey, EdgeOrigin)>,
    /// Ring vertex (result) ← the source boundary vertex it stands for;
    /// same loop, same order, same two readings.
    pub ring_vertices: Vec<(VertexKey, VertexOrigin)>,
}

/// The result keys the construction retired, in every arena the
/// record names. Scaffolding a rim's surgery mints and kills within
/// itself (a seamed band's struts, its pole's copy, a divided seam's cut
/// points and middle piece) was never in a row and is not listed. Nor
/// are the closing join's kills: each join's `vertex` and `gone` edge
/// are its row in [`ShellNaming::edge_joins`], read there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShellRetired {
    /// Faces that no longer resolve: a designated chart's merged-away
    /// members on both sides, and the face the glue kills — the cavity
    /// counterpart on an outer-shell designation, the designated face
    /// itself on a void's.
    pub faces: Vec<FaceKey>,
    /// Edges that no longer resolve: the seam and slit edges the chart
    /// reduction kills (the closing join's are `edge_joins`' `gone`).
    pub edges: Vec<EdgeKey>,
    /// Vertices that no longer resolve: the apex vertices a spur dies
    /// with (the closing join's are `edge_joins`' `vertex`).
    pub vertices: Vec<VertexKey>,
    /// Loops that no longer resolve: the outer loop of each face a
    /// chart merge kills.
    pub loops: Vec<LoopKey>,
    /// Surfaces reaped when killing their last face orphaned them.
    pub surfaces: Vec<crate::geometry::SurfaceKey>,
    /// The shell the glue fused away: the cavity shell on an
    /// outer-shell designation, the operand's own void shell on a
    /// void's (its dilated twin is the survivor there).
    pub shells: Vec<ShellKey>,
}

// ---------------------------------------------------------------------
// The verb
// ---------------------------------------------------------------------

/// The sealed hollow: every boundary face replaced by its inward
/// offset, the offset boundary inserted as a cavity (module docs).
///
/// `thickness` is the wall thickness in meters and is a MAGNITUDE —
/// each face's own offset direction comes from its orientation, so a
/// reversed face offsets against its chart normal without the caller
/// knowing which faces those are.
///
/// **`tol` is the only tolerance this verb takes**, and it is a
/// witness rather than a value. Where a face's inward offset has no
/// closed form the cavity is a fitted approximation, and what that fit
/// must reach is ε_precision — the same ε tier 3 will re-derive the
/// certificate against — so there is nothing for a caller to choose:
/// the witness travels down the offset chain and the number is read
/// once, at the site that classifies the residual.
///
/// `allowance` is what the call lets such a fit's refinement spend
/// ([`WorkAllowance`]): it decides whether a cavity comes back, and never
/// which.
///
/// The operand is a finished body (module docs, "The operand is at
/// rest"): an inside-out or stale-row body refuses where it is gated,
/// at the scalar's finish ([`crate::finish`](fn@crate::finish)), and never reaches the verb.
///
/// # Errors
///
/// [`ShellError`] — [`ShellError::Band`] when the committed tolerance
/// admits no ambiguity band, the thickness gate, the per-face offset
/// refusals (which are the containment evidence's own decides), the
/// void door's refusals, the cavity's finish findings
/// ([`ShellError::NotValid`]), and a result that does not validate.
/// **The scalar must be able to certify**, because this verb validates
/// what it built: its last act is [`validate_geometric`](crate::validate_geometric), whose +V
/// invariant is a certified claim. A scalar without certification
/// rights cannot form the call — there is no arm and no refusal — and
/// the recourse is not a weaker shell but the ordinary one, built at a
/// certifying scalar.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: the bound of the door the shell
// calls (shell_open_at); reads no bracket
pub fn shell<F: crate::FinishedBody>(
    body: &F,
    thickness: F::Scalar,
    tol: Tol,
    allowance: WorkAllowance,
) -> Result<Shelled<F::Scalar>, ShellError<F::Scalar>>
where
    F::Scalar: crate::props::CertifiedPolicy + geom_core::CertifiedBounds,
{
    shell_open(body, thickness, &[], tol, allowance)
}

/// The opened hollow: [`shell`], then the designated faces re-authored
/// as annular rims (module docs). An empty `open_faces` is exactly
/// [`shell`].
///
/// The result is a CLOSED thin solid in every case — the designated
/// faces do not become holes, they become rims.
///
/// # Panics
///
/// On a kernel bug: an edge the body stores, re-minted or restated on its
/// own carrier and interval, whose span or winding reads certainly
/// refused at the run's band.
///
/// # Errors
///
/// [`ShellError::Band`] when the committed tolerance admits no
/// ambiguity band — this is the door that derives it, for both verbs.
/// Then [`ShellError`] — [`shell`]'s, plus the designation gates (a face
/// must resolve, be named once, leave a nonempty and connected
/// remainder) and the rim surgery's own refusal.
/// The certification bound is [`shell`]'s, for [`shell`]'s reason.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: the bound of the door the shell
// calls (shell_open_at); reads no bracket
pub fn shell_open<F: crate::FinishedBody>(
    body: &F,
    thickness: F::Scalar,
    open_faces: &[FaceKey],
    tol: Tol,
    allowance: WorkAllowance,
) -> Result<Shelled<F::Scalar>, ShellError<F::Scalar>>
where
    F::Scalar: crate::props::CertifiedPolicy + geom_core::CertifiedBounds,
{
    shell_open_at(body, thickness, open_faces, tol, allowance)
}

/// [`shell_open`] at its scalar: the body of the door
/// ([`crate::ShellDoor`] holds it).
// bounds: at-rest — 2026-09-02, the certified at-rest validator: the shell door at the certified
// lanes' bound
pub(crate) fn shell_open_at<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    operand: &T::Finished,
    thickness: T,
    open_faces: &[FaceKey],
    tol: Tol,
    allowance: WorkAllowance,
) -> Result<Shelled<T>, ShellError<T>> {
    let body: &Body<T> = operand;
    let mut naming = ShellNaming::default();
    // `shell` reaches this door, so both verbs derive here, once.
    let band = Band::linear(tol).map_err(|error| ShellError::Band { error })?;

    // ---- Decide: the thickness. ----
    // A size first, through the one mint: an infinite wall would decide
    // positive, and no offset door can move a face by it. Then the band,
    // on the size held. The offset doors below move a face by a signed
    // distance, so the verb carries the number on, not the size.
    let size = geom_core::Size::given(thickness).map_err(|refusal| ShellError::Thickness {
        thickness,
        refusal: ThicknessRefusal::Size(refusal),
    })?;
    let verdict = match decide(ShellRead::Thickness, Margin::of(size.get()), band) {
        Ok(Sign::Positive) => None,
        Ok(Sign::Zero) => Some(ThicknessVerdict::Zero),
        Err(why) => Some(ThicknessVerdict::Undecided(why.erased())),
        Ok(Sign::Negative) => unreachable!(
            "topo::ShellRead::Thickness decided a minted size negative: the mint admits only a size \
             above zero somewhere"
        ),
    };
    if let Some(verdict) = verdict {
        return Err(ShellError::Thickness {
            thickness,
            refusal: ThicknessRefusal::Band(verdict),
        });
    }

    // ---- Decide: there is a solid to thicken. ----
    let solids: Vec<SolidKey> = body.solids().map(|(k, _)| k).collect();
    if solids.is_empty() {
        return Err(ShellError::NoSolid);
    }
    // The operand's own solid partition, read once: which solid every
    // face, edge and vertex belongs to. Every per-solid step below is
    // scoped through it, and the simultaneous doors take the same
    // reading of the same body.
    let partition = crate::offset_together::Scope::whole(body);

    // ---- Decide: which operand shells are VOIDS, per solid. ----
    //
    // A solid stores no outer designation (`ShellRole`'s docs): a
    // shell's role is the side at infinity of its faces, read here,
    // once, off the operand by the one reader of it
    // (`props::shell_role`). A single-shell solid's shell is its
    // boundary by arity, so a body of only those reads nothing. A
    // solid's roles are its own: one outer boundary each, read over its
    // own shells and never over another solid's. Everything downstream
    // that tells a void from the outer shell reads THIS list, never the
    // result's geometry.
    let mut voids: Vec<ShellKey> = Vec::new();
    for &solid in &solids {
        let shells = &proven(&body.solids, solid, EntityId::Solid).shells;
        if shells.len() == 1 {
            continue;
        }
        let mut outer = 0;
        for &shell in shells {
            match crate::props::shell_role(body, shell, band, tol, T::quad_lane())
                .map_err(|error| ShellError::Roles { error })?
            {
                ShellRole::Outer => outer += 1,
                ShellRole::Void => voids.push(shell),
            }
        }
        // The gate read these roles with the same reader at the same
        // band. Two or more `Outer` is check 10's `SolidOuterShells`,
        // which it raises once every role reads. None is check 7's: a
        // solid every one of whose shells reads `Void` is wound inside
        // out on the shell a ray from infinity crosses first, so its own
        // side at infinity reads `In` (`NegativeVolume`), and a volume
        // that sums its shells' negative ones says the same. (Check 10's
        // `ShellWinding` would catch it only where its witnesses read.)
        if outer > 1 {
            unreachable!(
                "{outer} outer shells under one solid of a finished operand, whose check 10 \
                 refuses two (SolidOuterShells)"
            );
        }
        if outer == 0 {
            unreachable!(
                "no outer shell under one solid of a finished operand, whose check 7 refuses a \
                 solid every shell of which is a void (NegativeVolume)"
            );
        }
    }

    // ---- Decide: each solid's charts, each with ONE orientation. ----
    //
    // A chart is body-wide — faces of several solids may wear one key —
    // and the door that moves a chart is its solid's, so what moves as
    // one is a solid's OWN wearers of it. Two solids resting on one
    // chart with opposed senses are two groups, each moved inward by
    // its own solid.
    let mut scope = partition.clone();
    let mut solid_charts: Vec<(SolidKey, ChartGroups)> = Vec::with_capacity(solids.len());
    for &solid in &solids {
        scope.re_scope(body, &[solid]);
        let charts = ChartGroups::within(body, scope.faces_in_scope()).unwrap_or_else(|face| {
            unreachable!("{face:?}, walked out of its solid's shells, resolved in that walk")
        });
        for (_, group) in charts.iter() {
            let sense = |f: FaceKey| proven(&body.faces, f, EntityId::Face).sense;
            let first = sense(group[0]);
            for &member in &group[1..] {
                if sense(member) != first {
                    return Err(ShellError::ChartSenseMixed {
                        face: group[0],
                        other: member,
                    });
                }
            }
        }
        solid_charts.push((solid, charts));
    }

    // How far each face goes in. A designated face is no wall and stays put,
    // so the cavity meets it where the finished one does, and the gates
    // below read the walls as the result has them.
    let depth_of = |face: FaceKey| {
        if open_faces.contains(&face) {
            T::zero()
        } else {
            thickness
        }
    };

    // ---- Decide: the walls are thick enough to hold two offsets. ----
    wall_clearance(body, &partition, &depth_of, thickness, band)?;

    // ---- Decide: the designation. ----
    check_designation(body, &solid_charts, open_faces)?;

    // ---- The record: the outer wall, one row per undesignated face.
    // Written HERE, off the operand's own face walk, because this is
    // the last moment the designation and the operand's arena are both
    // in hand and nothing has been built yet.
    for (face, _) in body.faces() {
        if !open_faces.contains(&face) {
            naming.outer.push((face, face));
        }
    }

    // ---- The cavity: one clone, every CHART inward by its depth. ----
    //
    // By chart, not by face: a full revolve splits its wall into two
    // bands over one cylinder, and such a surface has to move as one
    // (the face-replacement door's own group form says why). The groups
    // are each solid's own, read above in face-arena order, so the walk
    // is deterministic.
    // The cavity is built under one surgery scope (`crate::surgery`):
    // the offset doors it runs each preserve tier 1, and what certifies
    // the cavity is the transplant's own postcondition in
    // `insert_voids` plus this door's closing tier-3 validation. The
    // guard owns the borrow, so a refusal on the way closes the scope
    // by dropping it.
    let mut cavity_body = body.clone();
    let mut cavity = cavity_body.begin_surgery();
    let mut need = WorkNeed::ONE;
    // What each cavity cell is of the operand: the identity but where a
    // move parted a round wall anew.
    let mut cells = MovedCells::default();
    // **Every solid moves SIMULTANEOUSLY**: every chart at once, each
    // edge the section of its two moved surfaces and each corner a root
    // of the moved surfaces meeting it (`offset_surfaces_together`).
    // An all-planar solid and an axial one take that door's closed
    // forms, the planar one solving each corner against every moved
    // plane and `offset_charts_together` in the meridian half-plane,
    // and the branch below picks them.
    //
    // **The door is ONE decision PER SOLID.** A body with a box tilted
    // off a vessel's axis beside it is neither all-planar nor axial, and a
    // whole-body reading would put both on the general door, away from
    // the closed forms each solves alone. The ladder is
    // unchanged; what it reads is the solid's own faces.
    // The operand's partition serves every solid: `cavity` is a clone,
    // so it carries the same keys, and re-aiming the scope at one solid
    // is a `Vec` swap rather than another walk over the whole body.
    //
    // **What that sharing buys is one walk here, not one walk per
    // call.** Each simultaneous door the loop reaches builds its own
    // one-solid scope from its move set (`scope_of_moves`), so the
    // solids ARE walked again. What is saved is this verb's own
    // reading, which is a whole-body walk and would otherwise be one
    // per solid.
    for (solid, charts) in &solid_charts {
        let solid = *solid;
        scope.re_scope(body, &[solid]);
        let mine: Vec<&[FaceKey]> = charts.iter().map(|(_, group)| group).collect();
        let Some(&fallback) = mine.first().and_then(|g| g.first()) else {
            unreachable!(
                "{solid:?} has no face: on a tier-1-valid body a solid has a shell and a \
                 shell a face"
            )
        };
        let door = offset_door(&cavity, &scope, band).map_err(|error| ShellError::Face {
            face: offending_face(&cavity, &error).unwrap_or(fallback),
            error: Box::new(error),
        })?;
        let mut moves: Vec<crate::offset_together::ChartMove<T>> = Vec::with_capacity(mine.len());
        for group in &mine {
            moves.push(crate::offset_together::ChartMove {
                faces: group.to_vec(),
                distance: inward(&cavity, group[0], depth_of(group[0])),
            });
        }
        // `ShellError::Face` carries ONE face, and the honest one is the
        // face the door's own refusal is about — not the first chart's
        // first face, which names the operand's arena order and nothing
        // about the failure. The doors' typed refusals carry a face, a
        // vertex or an edge; the last two are resolved to a face they
        // touch.
        let outcome = match door {
            OffsetDoor::Axial => crate::offset_axial::offset_charts_together_staged(
                &mut cavity,
                &moves,
                band,
                tol,
                false,
            )
            .map(crate::replace_face::StagedMove::asking_nothing_of_the_factor),
            OffsetDoor::Planar => crate::offset_together::offset_planes_together_staged(
                &mut cavity,
                &moves,
                band,
                tol,
                false,
            )
            .map(crate::replace_face::StagedMove::asking_nothing_of_the_factor),
            OffsetDoor::General => crate::offset_general::offset_surfaces_together_staged(
                &mut cavity,
                &moves,
                band,
                tol,
                allowance,
                false,
            ),
        };
        let moved = outcome.map_err(|error| ShellError::Face {
            face: offending_face(&cavity, &error).unwrap_or(fallback),
            error: Box::new(error),
        })?;
        need = need.and(moved.need);
        cells = cells.and(moved.moved);
    }

    // The questions below read the cavity's stored rows on its curved
    // faces, which the offset doors left for the finish; they read them
    // completed, every row the doors kept as kept. A face completion
    // leaves short has no rows to read, and is the finish's to report:
    // the door answers with the cavity's finish finding set, the
    // refusals beside every other finding.
    // The cavity is construction state and holds no record.
    crate::finish::fed(&mut cavity, None, tol, |_| {
        Ok::<(), core::convert::Infallible>(())
    })
    .map_err(|fed| match fed {
        crate::finish::Fed::NotFinished(findings) => ShellError::NotValid { findings },
        crate::finish::Fed::Read(never) => match never {},
    })?;

    // ---- Decide: no two moved walls meeting at an angle cross. ----
    moved_walls_cross(&cavity, &partition, thickness, band)?;

    // ---- Decide: the cavity is embedded. ----
    cavity_embedded(&cavity, &mut scope, &solids, tol, band)?;

    // ---- The evidence: the construction's own decides, carried. ----
    //
    // Every face above minted, which is exactly to say every d-vs-reach
    // margin decided `Positive`. That IS the strict-inside claim of every
    // face that moved (module docs on what it carries and what it does
    // not), so it is stated once, per cavity shell, rather than re-derived
    // by the door. A shell with a designated face touches the operand
    // there, and the rim stage below opens it.
    let evidence = VoidEvidence {
        shells: cavity
            .shells()
            .map(|(k, shell)| {
                let opens = shell.faces.iter().any(|f| open_faces.contains(f));
                let sign = if opens { Sign::Zero } else { Sign::Positive };
                (k, VoidContainment::Carried { sign })
            })
            .collect(),
    };

    // ---- The insertion (the degenerate no-crossing arm). ----
    //
    // The cavity's arenas are read HERE, before the door consumes the
    // body by value. `cells` says which operand cell each is, and these
    // three walks are the record's rows in arena order.
    let cavity_faces: Vec<FaceKey> = cavity.faces().map(|(k, _)| k).collect();
    let cavity_edges: Vec<EdgeKey> = cavity.edges().map(|(k, _)| k).collect();
    let cavity_vertices: Vec<VertexKey> = cavity.vertices().map(|(k, _)| k).collect();
    cavity.sweep_and_close();
    let cavity = cavity_body;
    // The result is built under one surgery scope too — see the
    // cavity's, and the closing tier-3 validation is this door's own
    // whole-body check.
    let mut out_body = body.clone();
    let mut out = out_body.begin_surgery();
    // **One destination per cavity solid, positionally.** The cavity is
    // a CLONE of the operand and `out` is another, so all three arenas
    // carry the same solid keys in the same slot order — which is the
    // graft's positional contract exactly.
    //
    // This is an INVARIANT, not a refusal, and it is spelled as one: a
    // `SlotMap` clone preserves every slot and version, so the three
    // walks cannot disagree unless `Body::clone` itself stops being a
    // clone. A typed refusal here would advertise a reachable state
    // that is not one, and D9 forbids a panic exactly where a refusal
    // is owed — which this is not.
    debug_assert!(
        cavity.solids().map(|(k, _)| k).eq(solids.iter().copied())
            && out.solids().map(|(k, _)| k).eq(solids.iter().copied()),
        "a clone reordered its solid arena",
    );
    let inserted = insert_hollow_voids(&mut out, &solids, cavity, &evidence)
        .map_err(|error| ShellError::Insert { error })?;

    // ---- The record: the inner twins, read off the graft map at the
    // insertion rather than matched afterwards. The offset doors say what
    // each cavity cell is of the operand, and the void door grafts every
    // entity it is handed; a miss of either would leave an entity of the
    // result unnameable and is a kernel bug.
    for face in cavity_faces {
        let source = cells.face(face);
        proven(&body.faces, source, EntityId::Face);
        let twin = inserted
            .face(face)
            .unwrap_or_else(|| ungrafted(EntityId::Face(face)));
        naming.inner.push((twin, source));
    }
    for edge in cavity_edges {
        let twin = inserted
            .edge(edge)
            .unwrap_or_else(|| ungrafted(EntityId::Edge(edge)));
        naming.inner_edges.push((twin, cells.edge(edge)));
    }
    for vertex in cavity_vertices {
        let twin = inserted
            .vertex(vertex)
            .unwrap_or_else(|| ungrafted(EntityId::Vertex(vertex)));
        naming.inner_vertices.push((twin, cells.vertex(vertex)));
    }

    // ---- The thin solids: one per operand shell (module docs). ----
    //
    // Every clone shell now sits under the operand's solid, and that is
    // not the ruled shape: a void's dilated twin faces OUTWARD after the
    // door's reversal — it is the outer boundary of the wall around
    // that void — so each operand void and its twin move into a solid
    // of their own. The pairing is the graft map's, and the twin goes
    // first so the minted solid lists its outer shell before its
    // cavity, as a solid born through the void door does.
    for (shell, data) in body.shells() {
        let owner = if voids.contains(&shell) {
            let twin = inserted
                .shell(shell)
                .unwrap_or_else(|| ungrafted(EntityId::Shell(shell)));
            out.move_shells_to_new_solid(&[twin, shell])
                .map_err(|error| ShellError::Partition {
                    shell,
                    error: error.from_driver(),
                })?
        } else {
            data.solid
        };
        naming.thickened.push((owner, shell));
    }

    // The ring walks below ask "which source is this twin of?" once per
    // ring entity. The rows are the data; this is the index over them,
    // built once rather than re-scanned per lookup.
    let twins = TwinIndex::of(&naming);

    // ---- The rim surgery, per designated CHART. ----
    //
    // Per chart, ONCE — not once per designated face. The rim a
    // designation asks for is one region of the mouth chart, and how
    // many faces the operand spent on that region is a fact about the
    // operand's construction rather than about
    // the rim. Both sides of the glue are reduced to one face carrying
    // proper, mutually disjoint loops first
    // ([`canonicalize_chart`]) — which is exactly the condition that
    // makes the counterpart's boundary an interior-disjoint RING of
    // the designated face instead of a second copy of its own seam.
    //
    // The grouping is read ONCE, before any surgery: a chart's faces
    // merge into one, so a designation read after its own chart's turn
    // would name a key that no longer resolves.
    //
    // The RESULT's own partition, read once here: the thin solids have
    // just been minted, so this is the first moment it exists, and it
    // names the solid each designation's surgery happens in.
    let result_partition = crate::offset_together::Scope::whole(&out);
    // The designations grouped by chart within the solid each lies in on
    // the result, in the order their first face was designated.
    // `check_designation` refused a stale designation on the operand,
    // and the result is a clone of it that the rim stage has not yet
    // touched, so every designated face resolves here.
    let mut by_solid: Vec<(SolidKey, Vec<FaceKey>)> = Vec::new();
    for &designated in open_faces {
        let solid = result_partition
            .solid_of(designated)
            .unwrap_or_else(|| undesignated(designated));
        match by_solid.iter_mut().find(|(s, _)| *s == solid) {
            Some((_, faces)) => faces.push(designated),
            None => by_solid.push((solid, vec![designated])),
        }
    }
    let mut rims: Vec<Vec<FaceKey>> = Vec::new();
    for (_, faces) in by_solid {
        let charts = ChartGroups::within(&out, faces).unwrap_or_else(|face| undesignated(face));
        rims.extend(charts.iter().map(|(_, group)| group.to_vec()));
    }
    rims.sort_by_key(|group| open_faces.iter().position(|f| *f == group[0]));
    for group in rims {
        let designated = group[0];
        let sources: Vec<FaceKey> = group
            .iter()
            .map(|&f| {
                let moved = cells.moved_face(f);
                inserted
                    .face(moved)
                    .unwrap_or_else(|| ungrafted(EntityId::Face(moved)))
            })
            .collect();
        // Which shell the designation is on, read off the operand and
        // the roles decided in the sealed arm: this is what assigns the
        // glue's roles below, and what the record reports as `side`.
        let designated_shell = proven(&body.faces, designated, EntityId::Face).shell;
        let side = if voids.contains(&designated_shell) {
            RimShell::Void
        } else {
            RimShell::Outer
        };
        // The rim stage runs row-free, every row dropped for the finish
        // to derive, which keeps every op below on its keys-only door.
        out.pcurves.clear();
        out.joints.clear();
        // One face per side, loops disjoint. Both reductions retire
        // keys through the Euler doors, and each door's own result is
        // what fills `dead` — recorded at the call, never inferred
        // afterwards from what stopped resolving.
        // The designated chart reduced to one face — the mouth — and
        // its counterpart chart reduced to one. On a chart that WRAPS
        // its period the side that survives keeps every face it has: its
        // chart branches and its seams are D1's, and the rim takes them
        // over as a SEAMED BAND rather than a ring — a ring there would
        // be a face whose domain closes with no wrap edge to close it
        // across.
        let survivor_chart = match side {
            RimShell::Void => &sources,
            RimShell::Outer => &group,
        };
        let wraps = wraps_its_period(&out, survivor_chart, band)?;
        let keeps = |which: RimShell| wraps && side == which;
        let mouth = if keeps(RimShell::Outer) {
            None
        } else {
            Some(canonicalize_chart(
                &mut out,
                &group,
                wraps,
                band,
                &mut naming.dead,
            )?)
        };
        let counterpart = if keeps(RimShell::Void) {
            None
        } else {
            Some(canonicalize_chart(
                &mut out,
                &sources,
                wraps,
                band,
                &mut naming.dead,
            )?)
        };
        let reduced = |face: Option<FaceKey>, chart: &[FaceKey]| {
            face.map_or_else(|| chart.to_vec(), |face| vec![face])
        };
        let (host_faces, guest) = match side {
            RimShell::Void => (reduced(counterpart, &sources), mouth),
            RimShell::Outer => (reduced(mouth, &group), counterpart),
        };
        let Some(guest) = guest else {
            unreachable!("the side that dies in the glue is always reduced to one face")
        };
        let rows = match side {
            RimShell::Void => RingSource::Operand(body),
            RimShell::Outer => RingSource::Twins(&twins),
        };
        if wraps {
            let seams = interior_edges(&out, &host_faces);
            let site = BandSite {
                host_faces: &host_faces,
                guest,
                seams: &seams,
                twins: &twins,
                rows: &rows,
                designated,
            };
            // A guest that kept its seam through the reduction is a band
            // itself, so the chart wraps between two boundaries rather
            // than through a pole.
            let (rim, holes) = if duplicate_in_loop(&out, guest, &[]).is_some() {
                let (rim, second) =
                    band_between_boundaries(&mut out, &site, band, tol, &mut naming.dead)?;
                (rim, vec![second])
            } else {
                let rim = seamed_band(&mut out, &site, band, tol, &mut naming.dead)?;
                (rim, Vec::new())
            };
            naming.rims.push(RimNaming {
                sources: group,
                side,
                rim: rim.face,
                ring: rim.ring,
                ring_edges: rim.ring_edges,
                ring_vertices: rim.ring_vertices,
                holes,
                seam_pieces: rim.seam_pieces,
            });
            continue;
        }
        let [host] = host_faces[..] else {
            unreachable!("a chart that does not wrap is reduced to one face on both sides")
        };

        // **The glue's roles.** `kfmrh(host, guest)` kills `guest` and
        // makes its outer loop a ring of `host`, so `host` must be the
        // face whose boundary ENCLOSES the other's. On the outer shell
        // that is the mouth: the walls beside its counterpart were moved
        // inward, so the counterpart's boundary sits strictly inside. On
        // a void they were DILATED, so it is the counterpart's boundary
        // that encloses — the
        // counterpart survives as the rim, facing the gap, and the
        // mouth dies. The role is read off the sealed arm's decided
        // shell list and nothing re-derives it HERE: `ring_outer_contact`
        // below decides CONTACT between the two loops, not which
        // encloses which.
        //
        // What an inverted assignment meets first is not a validator
        // but the NAMING RECORD: `ring_rows` walks the glued ring's
        // entities for the source each one came from, and on an
        // inverted pick the ring is the wrong boundary, so no entity
        // has one and the verb panics naming it before its closing
        // `validate_geometric` is reached at all. The
        // statement that an inverted glue is WRONG, rather than merely
        // unexplainable, is tier 3's check 9: its nesting half says a
        // ring lies strictly inside its face's outer loop and refuses
        // the inverted body by name, on the shapes that half reaches
        // — every planar face whose outer loop carries lines, circle
        // arcs or ellipse arcs, which covers the annular rim of every
        // shelled vessel of revolution and a rim that mixes arcs with
        // lines (check 9's banner enumerates the rest). Nothing in
        // this verb relies on that arm; what it buys is the class
        // being loud wherever else it is minted. On a rim outside its
        // reach — a curved ringed window, or an outer loop carrying a
        // spiric or spline edge — the assignment here is pinned only
        // structurally: the void-ceiling row asserts the designated
        // void face DIES, the pairing row reads each thin solid's twin
        // through the record, and the record audit reads both sides.
        let (host_surface, host_sense) = {
            let data = proven(&out.faces, host, EntityId::Face);
            (data.surface, data.sense)
        };
        // Read AFTER the reduction, whose surviving face's key it is.
        let guest_surface = proven(&out.faces, guest, EntityId::Face).surface;

        // The guest's rings are the counterparts of the host's OWN
        // rings — an annular mouth's correct rim is not one region but
        // one per hole plus one for the outer boundary, and a face is
        // one region. Each guest ring is therefore promoted to the
        // outer loop of its own rim face BEFORE the glue (which
        // requires a ring-free guest), and after the glue takes the
        // host's matching ring with it.
        let pairs = pair_rings(&out, host, guest, band)?;
        // ONE list, two readers: `ring_move` walks it to hand each
        // promoted face its hole, and the record's hole rows are read
        // off the same pairs.
        let mut promoted: Vec<(FaceKey, LoopKey)> = Vec::new();
        for &(guest_ring, host_ring) in &pairs {
            // The promoted face faces the HOST's way on the host's
            // surface: a ring of the guest is wound opposite to the
            // guest's outer loop, i.e. the way an outer loop of a
            // host-facing face must be. It is minted on the guest's
            // chart, which its ring's descriptions name, then moved
            // onto the host's with them: the cavity brought its surfaces
            // in under keys of their own, so the host's key is never the
            // guest's chart, and the move writes the host's bit as
            // stated. The two charts are one surface, so each
            // re-description is a key swap with the carrier untouched,
            // certified against the geometry.
            // Tier 3's check 6 reads `sense` against the stored loop
            // windings on every planar face, and check 7 reads the
            // volume the same windings integrate, so a flip either way
            // reds at the verb's own closing `validate_geometric`.
            let rim_error = |error: EulerOpError| ShellError::Rim {
                face: designated,
                error: error.from_driver(),
            };
            let made = out
                .mfkrh_minting(guest_ring, crate::euler::FaceSurface::Inherit, tol)
                .map_err(rim_error)?;
            rechart_rekeyed(
                &mut out,
                (made.face, guest_ring),
                (guest_surface, host_surface),
                host_sense,
                tol,
            )
            .map_err(rim_error)?;
            promoted.push((made.face, host_ring));
        }

        // The guest's boundary must now be an interior-disjoint ring
        // of the host — the invariant the validator states as check 9.
        // Refused HERE, naming the shape, rather than left to arrive
        // as a generic at-rest report on a body already built.
        let (guest_outer, _) = out.proven_face(guest).outer();
        let (host_outer, _) = out.proven_face(host).outer();
        //
        // An UNDECIDABLE separation refuses too, and does not proceed:
        // the glue is a write, and building on a gap the predicate
        // layer could not certify is exactly the guess D4 forbids.
        // **On the way in through this verb the band is door-shielded**
        // — `ShellRead::Thickness` has already decided the wall certifiably
        // positive and every rim it builds is that wall wide — so the
        // escalation arm is not reachable from `shell_open`'s own
        // fixtures. It is here for the bodies OTHER producers hand the
        // same predicate at rest, which is where check 9 does its work.
        match crate::validate::ring_outer_contact(&out, host_outer, guest_outer, band) {
            crate::validate::RingOuterVerdict::Disjoint => {}
            crate::validate::RingOuterVerdict::Contact(_) => {
                return Err(ShellError::OpenFaceRimNotExpressible {
                    face: designated,
                    what: "the cavity counterpart's boundary meets the designated face's own \
                           boundary, so neither can become an interior-disjoint ring of the \
                           other",
                });
            }
            crate::validate::RingOuterVerdict::Escalated(source) => {
                return Err(ShellError::Escalated { source });
            }
            crate::validate::RingOuterVerdict::Unread(_) => {
                return Err(ShellError::OpenFaceRimNotExpressible {
                    face: designated,
                    what: "whether the cavity counterpart's boundary meets the designated \
                           face's own boundary could not be read",
                });
            }
        }

        // The SPLIT path's promoted pair, checked the same way and
        // before the glue rather than after it: a promoted rim face's
        // own outer loop and the hole it is about to be handed must be
        // disjoint too, or the second rim region is the first one's
        // defect one ring in. Refused typed, naming the shape, rather
        // than arriving as a generic `NotValid` on a built body.
        for &(guest_ring, host_ring) in &pairs {
            match crate::validate::ring_outer_contact(&out, guest_ring, host_ring, band) {
                crate::validate::RingOuterVerdict::Disjoint => {}
                crate::validate::RingOuterVerdict::Contact(_) => {
                    return Err(ShellError::OpenFaceRimNotExpressible {
                        face: designated,
                        what: "a promoted rim face's own boundary meets the hole it would \
                               carry, so that rim region is not a ring inside a region either",
                    });
                }
                crate::validate::RingOuterVerdict::Escalated(source) => {
                    return Err(ShellError::Escalated { source });
                }
                crate::validate::RingOuterVerdict::Unread(_) => {
                    return Err(ShellError::OpenFaceRimNotExpressible {
                        face: designated,
                        what: "whether a promoted rim face's own boundary meets the hole it \
                               would carry could not be read",
                    });
                }
            }
        }

        // The connected sum: the guest dies, its outer loop becomes the
        // host's RING, and the guest's shell fuses into the host's (the
        // first chart does the fusion; any further chart is same-shell
        // genus surgery). The two surfaces are one, so the ring's edges
        // lie on the host's.
        let fused = glue_ring(&mut out, host, guest, designated, tol, &mut naming.dead)?;
        // The record's ring rows, walked off the ring `kfmrh` just
        // returned. On an outer-shell designation each ring entity is
        // a cavity twin, so its source is the row the graft map wrote
        // for it above — the designated chart's own boundary edge or
        // vertex; on a void designation the ring IS that boundary, and
        // each entity is its own source. An entity with neither reading
        // is a mint this record cannot explain, and it says so rather
        // than leaving a gap.
        let (ring_edges, ring_vertices) = ring_rows(&out, fused.ring, &rows);

        // The hole rows read the same way, off each promoted face's
        // guest-side boundary — its outer loop, which `mfkrh` made from
        // the guest's ring — so a hole gets the same edge-level anchor
        // the outer rim has.
        let mut holes = Vec::with_capacity(promoted.len());
        for &(face, host_ring) in &promoted {
            let (outer, _) = out.proven_face(face).outer();
            let (ring_edges, ring_vertices) = ring_rows(&out, outer, &rows);
            holes.push(HoleRim {
                face,
                ring: host_ring,
                ring_edges,
                ring_vertices,
            });
        }

        // Each promoted rim face takes its matching hole with it: the
        // fusion put every face in one shell, which is `ring_move`'s
        // precondition.
        for (face, host_ring) in promoted {
            out.ring_move(host_ring, face)
                .map_err(|error| ShellError::Rim {
                    face: designated,
                    error: error.from_driver(),
                })?;
        }

        naming.rims.push(RimNaming {
            sources: group,
            side,
            rim: host,
            ring: fused.ring,
            ring_edges,
            ring_vertices,
            holes,
            seam_pieces: Vec::new(),
        });
    }

    // ---- One validation, after the join. ----
    out.sweep_and_close();
    // The join (`docs/DESIGN.md`, maximal edges), over every solid: each is written.
    naming.edge_joins = out_body
        .join_edges_within(band, tol, &|_| true)
        .map_err(|refusal| ShellError::Join {
            refusal: crate::JoinRefusal::of(&refusal),
        })?;
    #[cfg(debug_assertions)]
    record_rooted(body, &out_body, &naming);
    naming.source = crate::SourceGeometry::of(body);
    // The operand's records ride the thin solid through the shell's
    // lineage, and the gate confirms each where it lands.
    let carried = crate::FinishedBody::records(operand)
        .carried_through(
            0,
            &lineage(&out_body, &naming),
            &out_body,
            band,
            T::region_lane(),
        )
        .map_err(|refusal| ShellError::Carry { refusal })?;
    // A shell decides no coincidence of its own, so its gate's rows are
    // its first.
    let made = crate::Made::of(
        body,
        &lineage(&out_body, &naming),
        &out_body,
        0,
        crate::AddedMaterial::Nothing,
    );
    let crate::FinishedMade { body, read } =
        T::finish_made(crate::Built::of(out_body).recording(carried), &made, tol)
            .map_err(|findings| ShellError::NotValid { findings })?;
    Ok(Shelled {
        body,
        naming,
        need,
        made: read,
    })
}

/// **Every key the record names is rooted, and every retired key is
/// gone**: a row's source half is a key the operand carries; a
/// retirement is a key the operand carries or a row's result half
/// ([`ShellRetired`]: scaffolding is in no row and not listed); and no
/// retired key resolves in the result. A key this call minted and then
/// killed is absent from the result, so no output-side walk sees a row
/// naming one, and `emit_shell` consults the retired set only for a key
/// no row mints, so a retired key that is a row's result half and still
/// live passes it too. Only the operand, the result and the record
/// together see both, and this is the one place that holds all three.
#[cfg(debug_assertions)]
fn record_rooted<T: Real>(operand: &Body<T>, result: &Body<T>, naming: &ShellNaming) {
    use std::collections::BTreeSet;
    /// The postcondition's one message shape: the key, and what it
    /// `breaks` when it does not hold.
    #[track_caller]
    fn check(holds: bool, key: &dyn core::fmt::Debug, breaks: &str) {
        assert!(holds, "shell postcondition: {key:?} {breaks} (kernel bug)");
    }
    const SOURCE: &str = "is a row's source half, and the operand does not carry it";
    const ROOTED: &str = "is retired, and neither the operand carries it nor a row mints it";
    const GONE: &str = "is retired, and the result still carries it";
    // Exhaustive, so a new row kind cannot join the record without
    // saying here where its two halves are.
    let ShellNaming {
        outer,
        inner,
        inner_edges,
        inner_vertices,
        rims,
        thickened,
        dead:
            ShellRetired {
                faces: dead_faces,
                edges: dead_edges,
                vertices: dead_vertices,
                loops: dead_loops,
                surfaces: dead_surfaces,
                shells: dead_shells,
            },
        // The closing join's rows are in the result's key space at both
        // halves, and what it kills is listed there, never in `dead`
        // (`ShellRetired`): no half of one names an operand key, and the
        // join is checked by its own door.
        edge_joins: _,
        source: _,
    } = naming;
    let faces: Vec<(FaceKey, FaceKey)> = outer.iter().chain(inner).copied().collect();
    let mut edges: Vec<(EdgeKey, EdgeOrigin)> = inner_edges.clone();
    let mut vertices: Vec<(VertexKey, VertexOrigin)> = inner_vertices.clone();
    let mut designated: Vec<FaceKey> = Vec::new();
    // A rim face stands for a whole chart, so it has no source half.
    let mut rim_faces: Vec<FaceKey> = Vec::new();
    // Loops, surfaces and shells are rooted neither way: a rim's `ring`
    // (`RimNaming::ring`, `HoleRim::ring`) is a result loop with no
    // source half, and a cavity twin's loops, surface and shell are
    // minted with no row at all. Their retirements are checked against
    // the result alone.
    for RimNaming {
        sources,
        side: _,
        rim,
        ring: _,
        ring_edges,
        ring_vertices,
        holes,
        seam_pieces,
    } in rims
    {
        designated.extend(sources);
        rim_faces.push(*rim);
        edges.extend(ring_edges.iter().cloned());
        edges.extend(seam_pieces.iter().map(|&(p, s)| (p, EdgeOrigin::Edge(s))));
        vertices.extend(ring_vertices);
        for HoleRim {
            face,
            ring: _,
            ring_edges,
            ring_vertices,
        } in holes
        {
            rim_faces.push(*face);
            edges.extend(ring_edges.iter().cloned());
            vertices.extend(ring_vertices);
        }
    }
    for &(_, s) in thickened {
        check(operand.get_shell(s).is_some(), &s, SOURCE);
    }
    for s in faces.iter().map(|&(_, s)| s).chain(designated) {
        check(operand.get_face(s).is_some(), &s, SOURCE);
    }
    for s in edges.iter().flat_map(|(_, origin)| origin.edges()) {
        check(operand.get_edge(*s).is_some(), s, SOURCE);
    }
    for (_, origin) in &vertices {
        match origin {
            VertexOrigin::Vertex(v) => check(operand.get_vertex(*v).is_some(), v, SOURCE),
            VertexOrigin::Crossing { edge, face, .. } => {
                check(operand.get_edge(*edge).is_some(), edge, SOURCE);
                check(operand.get_face(*face).is_some(), face, SOURCE);
            }
        }
    }
    let minted_f: BTreeSet<FaceKey> = faces.iter().map(|&(r, _)| r).chain(rim_faces).collect();
    let minted_e: BTreeSet<EdgeKey> = edges.iter().map(|row| row.0).collect();
    let minted_v: BTreeSet<VertexKey> = vertices.iter().map(|row| row.0).collect();
    for &f in dead_faces {
        check(
            minted_f.contains(&f) || operand.get_face(f).is_some(),
            &f,
            ROOTED,
        );
        check(result.get_face(f).is_none(), &f, GONE);
    }
    for &e in dead_edges {
        check(
            minted_e.contains(&e) || operand.get_edge(e).is_some(),
            &e,
            ROOTED,
        );
        check(result.get_edge(e).is_none(), &e, GONE);
    }
    for &v in dead_vertices {
        check(
            minted_v.contains(&v) || operand.get_vertex(v).is_some(),
            &v,
            ROOTED,
        );
        check(result.get_vertex(v).is_none(), &v, GONE);
    }
    for &l in dead_loops {
        check(result.get_loop(l).is_none(), &l, GONE);
    }
    for &g in dead_surfaces {
        check(result.surface_slot(g).is_none(), &g, GONE);
    }
    for &s in dead_shells {
        check(result.get_shell(s).is_none(), &s, GONE);
    }
}

/// A rim ring's two row lists: its edge rows and its vertex rows.
type RingRows = (Vec<(EdgeKey, EdgeOrigin)>, Vec<(VertexKey, VertexOrigin)>);

/// The inner-twin rows read backwards — result key to what it is of the
/// source — so a ring walk is one lookup per entity rather than a
/// scan of the rows.
struct TwinIndex {
    edges: SecondaryMap<EdgeKey, EdgeOrigin>,
    vertices: SecondaryMap<VertexKey, VertexOrigin>,
}

impl TwinIndex {
    fn of(naming: &ShellNaming) -> Self {
        let mut edges = SecondaryMap::new();
        for (result, source) in &naming.inner_edges {
            edges.insert(*result, source.clone());
        }
        let mut vertices = SecondaryMap::new();
        for &(result, source) in &naming.inner_vertices {
            vertices.insert(result, source);
        }
        Self { edges, vertices }
    }
}

/// Where a rim ring's entities come from — the two readings of a ring
/// row's source column.
enum RingSource<'a, T: Real> {
    /// The ring is the cavity counterpart's boundary (an outer-shell
    /// designation): every entity is an inward twin, and its source is
    /// the inner-twin rows' answer.
    Twins(&'a TwinIndex),
    /// The ring is the designated chart's OWN boundary (a void
    /// designation): every entity is an operand entity surviving under
    /// its key, so its source is itself — checked to resolve in the
    /// operand rather than assumed.
    Operand(&'a Body<T>),
}

/// The rim ring's edge and vertex rows, in ring cycle order: each
/// result entity paired with the source entity it stands for, read
/// through `source`.
///
/// The lookup is total by construction — a ring of the fused rim is
/// the outer loop of the face the glue killed, whose entities are
/// either cavity entities (every one has a twin row) or the operand's
/// own — so a miss is a ring entity the record cannot explain, a
/// kernel bug, and panics naming it rather than dropping it.
#[track_caller]
fn ring_rows<T: Real>(body: &Body<T>, ring: LoopKey, source: &RingSource<'_, T>) -> RingRows {
    let unexplained = |key: EntityId| -> ! {
        unreachable!(
            "{key}, on the rim ring {ring:?}, has no source row: a fused rim's ring is a \
             cavity twin's boundary or the operand's own, and the record holds a row for each"
        )
    };
    let source_edge = |edge: EdgeKey| -> Option<EdgeOrigin> {
        match source {
            RingSource::Twins(twins) => twins.edges.get(edge).cloned(),
            RingSource::Operand(operand) => operand.get_edge(edge).map(|_| EdgeOrigin::Edge(edge)),
        }
    };
    let source_vertex = |vertex: VertexKey| -> Option<VertexOrigin> {
        match source {
            RingSource::Twins(twins) => twins.vertices.get(vertex).copied(),
            RingSource::Operand(operand) => operand
                .get_vertex(vertex)
                .map(|_| VertexOrigin::Vertex(vertex)),
        }
    };
    // loop-discard: unaudited — no arm that asks the same question of the same pair is named
    let LoopBoundary::Cycle { first } = proven(&body.loops, ring, EntityId::Loop).boundary else {
        return (Vec::new(), Vec::new());
    };
    let cycle = body.loop_walk(first).closed("loop", first);
    let mut edges = Vec::with_capacity(cycle.len());
    let mut vertices = Vec::with_capacity(cycle.len());
    for he in cycle {
        let half = proven(&body.half_edges, he, EntityId::HalfEdge);
        let source =
            source_edge(half.edge).unwrap_or_else(|| unexplained(EntityId::Edge(half.edge)));
        edges.push((half.edge, source));
        let source =
            source_vertex(half.start).unwrap_or_else(|| unexplained(EntityId::Vertex(half.start)));
        vertices.push((half.start, source));
    }
    (edges, vertices)
}

/// The panic for a cavity entity the void door's graft map does not
/// carry: the door grafts every entity of the cavity it is handed.
#[track_caller]
fn ungrafted(key: EntityId) -> ! {
    unreachable!(
        "{key}, an entity of the cavity, has no twin in the void door's graft map: the door \
         grafts every entity of the body it is handed"
    )
}

/// The panic for a designated face the result does not hold where the
/// rim stage reads it: `check_designation` resolved every designation
/// on the operand, and the result is a clone of it.
#[track_caller]
fn undesignated(face: FaceKey) -> ! {
    unreachable!(
        "{face:?}, a designation the operand resolved, is not on the result's partition: the \
         result is a clone of the operand, and {NAMES_ONLY_LIVE}"
    )
}

/// **One face per chart, loops disjoint** — the shape the rim glue's
/// only output form needs on both sides of it.
///
/// A chart may arrive carrying edges that are no fact about the region:
/// several faces meeting along edges only they share (two half-discs
/// meeting along a diameter), or one face SLIT, its loop walking one
/// edge in both directions to join a hole to its outer cycle. Both are
/// facts about how the operand was built, and both are exactly
/// what makes a counterpart's boundary land ON the designated face's
/// boundary instead of strictly inside it. This reduces them, through
/// the Euler doors and nothing else:
///
/// 1. the chart's faces merge across the edges only they share
///    (`kef`), leaving the merged loop walking each killed edge's
///    surviving partner twice;
/// 2. a SPUR — such a duplicate whose loop walks it out and straight
///    back ([`crate::surface_boundary::tips`]): the apex of two
///    half-discs the merge left, or a wrap edge's tip — dies with its
///    tip (`kev`);
/// 3. a SLIT — a duplicate still anchored at both ends, joining a hole
///    to the outer cycle — splits the loop in two (`kemr`), the
///    inner side becoming the ring it always was. On a chart that
///    `wraps` its period, a slit neither of whose sides encloses the
///    other is a band's seam, not a slit, and is left for the band's
///    surgery ([`band_between_boundaries`]).
///
/// Returns the surviving face. A chart this cannot reduce refuses
/// typed rather than gluing onto a shape it does not have.
///
/// Every operator's own result is appended to `dead` at the call, so
/// the birth record's retirement rows are what the reduction did
/// rather than a later reading of what stopped resolving.
fn canonicalize_chart<T: Decide>(
    body: &mut Body<T>,
    faces: &[FaceKey],
    wraps: bool,
    band: Band,
    dead: &mut ShellRetired,
) -> Result<FaceKey, ShellError<T>> {
    let Some(&anchor) = faces.first() else {
        unreachable!("a chart group holds the face it was grouped from")
    };
    let not_expressible =
        |what: &'static str| ShellError::OpenFaceRimNotExpressible { face: anchor, what };

    // ---- 1: one face. ----
    let mut alive: Vec<FaceKey> = faces.to_vec();
    while alive.len() > 1 {
        let edges: Vec<crate::entity::EdgeKey> = body.edges().map(|(k, _)| k).collect();
        let mut acted = false;
        for edge in edges {
            let data = proven(&body.edges, edge, EntityId::Edge);
            let (fp, fm) = crate::readback::edge_sides_of(body, edge, data).faces();
            if fp == fm || !alive.contains(&fp) || !alive.contains(&fm) {
                continue;
            }
            // `kef` kills the face of the half-edge it is given, and
            // refuses a dying face that carries rings.
            let ring_free = |body: &Body<T>, f: FaceKey| {
                proven(&body.faces, f, EntityId::Face).rings.is_empty()
            };
            let (dying, he) = if fm != anchor && ring_free(body, fm) {
                (fm, data.he_minus)
            } else if fp != anchor && ring_free(body, fp) {
                (fp, data.he_plus)
            } else {
                continue;
            };
            let killed = body.kef(he).map_err(|error| ShellError::Rim {
                face: anchor,
                error: error.from_driver(),
            })?;
            dead.faces.push(killed.killed_face);
            dead.edges.push(killed.killed_edge);
            dead.loops.push(killed.killed_loop);
            dead.surfaces.extend(killed.killed_surface);
            alive.retain(|&f| f != dying);
            acted = true;
            break;
        }
        if !acted {
            return Err(not_expressible(
                "the designated chart's faces do not merge into one region through the edges \
                 they share",
            ));
        }
    }

    // ---- 2 and 3: proper loops. ----
    // A band's seam is read as one and passed over, so every slit and
    // spur still pending behind it is reduced before the chart is handed
    // on.
    let mut band_seams: Vec<EdgeKey> = Vec::new();
    while let Some((r#loop, he1, he2)) = duplicate_in_loop(body, anchor, &band_seams) {
        // Whether `he` ends at a tip, which `kev` kills.
        let tip = |body: &Body<T>, he: HeKey| {
            !crate::surface_boundary::tips(body, &[he])
                .unwrap_or_else(|| unreachable!("{he:?} was walked as a member of a live loop"))
                .is_empty()
        };
        if tip(body, he1) {
            let killed = body.kev(he1).map_err(|error| ShellError::Rim {
                face: anchor,
                error: error.from_driver(),
            })?;
            dead.edges.push(killed.killed_edge);
            dead.vertices.push(killed.killed_vertex);
            continue;
        }
        if tip(body, he2) {
            let killed = body.kev(he2).map_err(|error| ShellError::Rim {
                face: anchor,
                error: error.from_driver(),
            })?;
            dead.edges.push(killed.killed_edge);
            dead.vertices.push(killed.killed_vertex);
            continue;
        }
        // The slit's two sides, in cycle order: the run strictly after
        // `he1` up to `he2`, and the run strictly after `he2` up to
        // `he1`. `kemr` makes its FIRST argument's side the ring, so
        // the argument order is the role assignment, decided by which
        // side the other encloses.
        let (side1, side2) = split_cycle(body, r#loop, he1, he2);
        let (p1, p2) = (
            half_edge_points(body, &side1),
            half_edge_points(body, &side2),
        );
        let chart = body.proven_face(anchor).expect_described().clone();
        let escalated = |source| ShellError::Escalated { source };
        let ring_first =
            if is_inner_of_concentric_pair(&chart, &p1, &p2, band).map_err(escalated)? {
                true
            } else if is_inner_of_concentric_pair(&chart, &p2, &p1, band).map_err(escalated)? {
                false
            } else if wraps
                && match sides_turn(&chart, body, [&side1, &side2], band)? {
                    Turn::Once => true,
                    Turn::Back => false,
                    Turn::MeetsAxis => {
                        return Err(not_expressible(
                            "a side of the wrapping chart's slit passes through the chart's \
                             pole, so whether the slit is a band's seam is not read",
                        ));
                    }
                }
            {
                // Neither side is a hole, and each winds the period once: the
                // slit is a band's seam, joining the band's two boundaries,
                // and the band's surgery cuts it. A wrapping chart whose sides
                // do not both wind (a hole whose nesting misreads) is no band
                // and refuses below as the slit it is.
                band_seams.push(proven(&body.half_edges, he1, EntityId::HalfEdge).edge);
                continue;
            } else {
                return Err(not_expressible(
                    "the chart's slit loop splits into two sides neither of which encloses the \
                 other, so neither is the hole",
                ));
            };
        let (a, b) = if ring_first { (he1, he2) } else { (he2, he1) };
        let made = body.kemr(a, b).map_err(|error| ShellError::Rim {
            face: anchor,
            error: error.from_driver(),
        })?;
        dead.edges.push(made.killed_edge);
        // The role assignment is verified, not assumed: the ring must
        // be the enclosed side.
        let (ring_pts, outer_pts) = {
            let (outer, _) = body.proven_face(anchor).outer();
            (loop_points(body, made.ring), loop_points(body, outer))
        };
        if !is_inner_of_concentric_pair(&chart, &ring_pts, &outer_pts, band)
            .map_err(|source| ShellError::Escalated { source })?
        {
            return Err(not_expressible(
                "the chart's slit loop split with the enclosing side as the ring",
            ));
        }
    }
    if band_seams.len() > 1 {
        return Err(not_expressible(
            "the wrapping chart keeps more than one band's seam through its reduction, so it is \
             not one band between two boundaries",
        ));
    }
    Ok(anchor)
}

/// The turn a slit's two `sides` share about `chart`'s axis
/// ([`turn_of`]): [`Turn::Once`] where each winds, the two boundaries of
/// a band joined by its seam; [`Turn::Back`] where either comes back; and
/// [`Turn::MeetsAxis`] where neither comes back and one has no turn. A
/// chart with no closed-form read winds nothing.
fn sides_turn<T: Decide>(
    chart: &geom::Surface<T>,
    body: &Body<T>,
    sides: [&[HeKey]; 2],
    band: Band,
) -> Result<Turn, ShellError<T>> {
    let Some(read) = crate::chart::Chart::of(chart) else {
        return Ok(Turn::Back);
    };
    let read = (chart, &read);
    geom_core::k_stats::asked_bare(ShellRead::SidesTurn, || {
        read_sides_turn(body, read, sides, band)
    })
    .map_err(ShellError::from)
}

/// [`sides_turn`]'s reading, on a chart that has a closed-form read.
fn read_sides_turn<T: Decide>(
    body: &Body<T>,
    read: (&geom::Surface<T>, &crate::chart::Chart<T>),
    sides: [&[HeKey]; 2],
    band: Band,
) -> Result<Turn, TurnUnread> {
    // Both sides wind once, an identity: any side that comes back answers,
    // whatever the other read ([`climb`], [`Answering::Any`]); a side read
    // in band is kept, refusing only where the other does not come back.
    let mut meets = false;
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    let back = climb(Answering::Any, sides, |side| {
        let turn = turn_of(body, read, side, band);
        meets |= matches!(turn, Ok(Turn::MeetsAxis));
        let back = turn.map(|turn| turn == Turn::Back);
        Rung::holds(back, (), |unread: &TurnUnread| Ok(unread.refusal()))
    });
    match back {
        Climb::Answered { answer, .. } => answer.map(|()| Turn::Back),
        Climb::Passed if meets => Ok(Turn::MeetsAxis),
        Climb::Passed => Ok(Turn::Once),
        Climb::Undecided(unread) => Err(unread),
    }
}

/// How a closed cycle turns about its chart's axis ([`turn_of`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Turn {
    /// Once round, either way.
    Once,
    /// It comes back to where it started.
    Back,
    /// A vertex of it is on the axis, so it has no turn: it passes
    /// through a pole of a sphere, an apex, and either side of it may be
    /// the one it goes round.
    MeetsAxis,
}

impl geom_core::k_stats::Answer for Turn {
    fn says(self) -> geom_core::k_stats::Says {
        match self {
            Self::Once => Sign::Positive,
            Self::Back => Sign::Negative,
            Self::MeetsAxis => Sign::Zero,
        }
        .says()
    }
}

/// Why a cycle's turn about its chart's axis was not read
/// ([`turn_of`]).
pub(crate) enum TurnUnread {
    /// The lever, the turn or an edge's image, in band.
    Undecided(Indeterminate),
    /// An edge of the cycle has no image in the chart: the refusal the
    /// finish would report of its row.
    NoImage(crate::pcurves::PcurveMintError),
}

impl TurnUnread {
    /// What the image of `half_edge` refused as. A reading in band
    /// escalates; a class reading or the general lane's own is a lane
    /// not built for the pose, whose finding ends "not yet"
    /// ([`geom_brep::PcurveCheck::GeneralLane`]).
    fn of(half_edge: HeKey, error: geom_brep::PcurveCertifyError) -> Self {
        use geom_brep::{PcurveCertifyError, PcurveCheck};
        match error {
            PcurveCertifyError::Escalated { check, cause, .. }
                if !matches!(check, PcurveCheck::ChartClass | PcurveCheck::GeneralLane) =>
            {
                Self::Undecided(cause)
            }
            error => Self::NoImage(crate::pcurves::PcurveMintError::Certify { half_edge, error }),
        }
    }

    /// What the reading is to a ladder: a margin by its own standing, an
    /// edge with no image a limit.
    fn refusal(&self) -> Refusal {
        match self {
            Self::Undecided(diag) => Refusal::Margin(*diag),
            Self::NoImage(_) => Refusal::Limit,
        }
    }
}

impl<T: Real> From<TurnUnread> for ShellError<T> {
    fn from(unread: TurnUnread) -> Self {
        match unread {
            TurnUnread::Undecided(source) => Self::Escalated { source },
            TurnUnread::NoImage(finding) => Self::NotValid {
                findings: crate::NotFinished::new(vec![crate::validate::ValidationError::Pcurve {
                    finding,
                }]),
            },
        }
    }
}

/// The angle `carrier` turns about `surface`'s axis over `[t0, t1]`, the
/// way its parameter runs. Its image in the chart
/// ([`geom_brep::chart_pcurve_over`]) is one continuous branch of the
/// azimuth over the whole interval, so its two ends' `u` differ by that
/// angle, however many turns it is and however near the axis it passes.
///
/// # Errors
///
/// The image's refusal: a carrier off the chart, or one whose branch
/// passes too near the axis to follow.
fn edge_turn<T: Decide>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<T, geom_brep::PcurveCertifyError> {
    let image = geom_brep::chart_pcurve_over(carrier, t0, t1, surface, band)?;
    Ok(image.eval(t1).x - image.eval(t0).x)
}

/// Whether one of `levers`, vertices' distances from a chart's axis, is
/// none: a vertex on the axis.
///
/// # Errors
///
/// A lever in band, where no other is on the axis.
fn meets_axis<T: Decide>(levers: &[T], band: Band) -> Result<bool, Indeterminate> {
    // Any vertex on the axis answers, whatever another read.
    // any-climb: pin — a_vertex_on_the_axis_answers_past_one_in_band_of_it
    climb_any(
        ShellRead::MeetsAxis,
        levers,
        |&lever| {
            decide(ShellRead::ChartLever, Margin::of(lever), band)
                .map(|sign| sign != Sign::Positive)
                .map_err(Escalation::erased)
        },
        |cause| Ok(Refusal::Margin(*cause)),
    )
}

/// How the closed run of half-edges `cycle` turns about `chart`'s axis.
///
/// **The turn is the sum of what each edge turns** ([`edge_turn`]).
/// Consecutive edges meet at a point off the axis, where their branches
/// differ by whole periods, so round a closed cycle the turns alone add
/// up to a whole number of periods.
///
/// # Errors
///
/// The lever's or the turn's reading, in band, or an edge's want of an
/// image.
pub(crate) fn turn_of<T: Decide>(
    body: &Body<T>,
    (surface, chart): (&geom::Surface<T>, &crate::chart::Chart<T>),
    cycle: &[HeKey],
    band: Band,
) -> Result<Turn, TurnUnread> {
    // The levers first: an edge ending on the axis may have no image, and
    // the cycle has no turn whatever its edges do.
    let levers: Vec<T> = cycle
        .iter()
        .map(|&he| {
            let start = proven(&body.half_edges, he, EntityId::HalfEdge).start;
            chart.radial(body.linked_vertex_point(start, EntityId::HalfEdge(he), "start"))
        })
        .collect();
    if meets_axis(&levers, band).map_err(TurnUnread::Undecided)? {
        return Ok(Turn::MeetsAxis);
    }
    let Some(lever) = levers.into_iter().reduce(T::min) else {
        unreachable!("a cycle has a half-edge, and that a start")
    };
    let mut turn = T::zero();
    for &he in cycle {
        let half = proven(&body.half_edges, he, EntityId::HalfEdge);
        let edge = body.linked_edge(half.edge, EntityId::HalfEdge(he), "edge");
        // A null edge has no carrier, and turns nothing.
        let Some(geom) = edge.certified() else {
            continue;
        };
        let along = edge_turn(geom.carrier(), geom.params(), surface, band)
            .map_err(|error| TurnUnread::of(he, error))?;
        turn = if proven(&body.edges, half.edge, EntityId::Edge).he_plus == he {
            turn + along
        } else {
            turn - along
        };
    }
    // Once round is `±τ` and a cycle that comes back is `0`: the
    // margin is the distance from half a turn, in metres.
    let past_half = (turn.abs() - T::pi()) * lever;
    decide(ShellRead::ChartWinds, Margin::of(past_half), band)
        .map(|sign| match sign {
            Sign::Positive => Turn::Once,
            Sign::Zero | Sign::Negative => Turn::Back,
        })
        .map_err(|unread| TurnUnread::Undecided(unread.erased()))
}

/// Whether the chart `faces` wear WRAPS its period: some cycle of their
/// common boundary — their loops' half-edges along edges not interior to
/// them, chained end to start — winds the chart's `u` once, read edge by
/// edge ([`turn_of`]). A pole cap's rim winds; a window, however wide,
/// comes back to where it started. A plane has no period, and a spline
/// chart no closed-form read, so neither wraps here.
///
/// A boundary through a pole has no turn, and [`cycles_wrap`] says what
/// decides there.
fn wraps_its_period<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
) -> Result<bool, ShellError<T>> {
    let surface = body.proven_face(faces[0]).expect_described();
    let (Some(_), Some(chart)) = (
        crate::pcurves::chart_u_period(surface, band),
        crate::chart::Chart::of(surface),
    ) else {
        return Ok(false);
    };
    let interior = interior_edges(body, faces);
    let boundary: Vec<HeKey> = faces
        .iter()
        .map(|&f| body.proven_face(f))
        .flat_map(|face| {
            debug_assert!(
                face.loops()
                    .all(|(_, l, _)| matches!(l.boundary, LoopBoundary::Cycle { .. })),
                "every loop of {:?} bounds a face of a finished wall, so it is a cycle",
                face.key()
            );
            face.half_edges()
        })
        .filter(|&he| !interior.contains(&proven(&body.half_edges, he, EntityId::HalfEdge).edge))
        .collect();
    let cycles = chained(body, boundary);
    cycles_wrap(body, (surface, &chart), &interior, &cycles, band)
}

/// The cycles that the half-edges `open` make, each in order, chained end to
/// start (topology only: nothing is decided here).
pub(crate) fn chained<T: Real>(body: &Body<T>, mut open: Vec<HeKey>) -> Vec<Vec<HeKey>> {
    let mut cycles = Vec::new();
    while let Some(start) = open.pop() {
        let mut cycle = Vec::new();
        let mut he = start;
        loop {
            cycle.push(he);
            let end = body.proven_half_edge_end(he);
            let Some(at) = open
                .iter()
                .position(|&h| proven(&body.half_edges, h, EntityId::HalfEdge).start == end)
            else {
                break;
            };
            he = open.swap_remove(at);
        }
        cycles.push(cycle);
    }
    cycles
}

/// Whether a group of faces on one chart wraps its period, off the
/// `cycles` of their common boundary and the edges `interior` to them.
/// It wraps where a closed curve inside the faces parts the chart's two
/// poles, and a cycle that winds is such a curve moved to the boundary.
///
/// **Where no cycle winds, one through a pole leaves two ways to wrap.**
/// A pole inside the faces is parted from the one on the boundary: a cap
/// whose rim passes through the far pole ([`holds_a_pole`]). And two
/// cycles, each through a pole, are through different ones, a vertex
/// being on one cycle, and the faces between them part the two. Otherwise
/// the faces are a window with its corners on the axis (a ball's wedge, a
/// cone's sector).
///
/// # Errors
///
/// A reading in band where nothing decided wraps, or an edge's want of an
/// image ([`turn_of`]).
fn cycles_wrap<T: Decide>(
    body: &Body<T>,
    (surface, chart): (&geom::Surface<T>, &crate::chart::Chart<T>),
    interior: &[EdgeKey],
    cycles: &[Vec<HeKey>],
    band: Band,
) -> Result<bool, ShellError<T>> {
    let mut meets = 0_usize;
    // Any cycle winding once wraps the period, whatever another read
    // ([`climb`], [`Answering::Any`]); a cycle read in band is kept,
    // refusing only where no cycle winds.
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    let wound = climb(Answering::Any, cycles, |cycle| {
        let turn = turn_of(body, (surface, chart), cycle, band);
        meets += usize::from(matches!(turn, Ok(Turn::MeetsAxis)));
        let winds = turn.map(|turn| turn == Turn::Once);
        Rung::holds(winds, (), |unread: &TurnUnread| Ok(unread.refusal()))
    });
    match wound {
        Climb::Answered { answer, .. } => answer.map(|()| true),
        Climb::Passed => match meets {
            0 => Ok(false),
            1 => holds_a_pole(body, chart, interior, cycles, band).map_err(TurnUnread::Undecided),
            _ => Ok(true),
        },
        Climb::Undecided(unread) => Err(unread),
    }
    .map_err(ShellError::from)
}

/// Whether some vertex of the edges `interior` to a group of faces, off
/// the group's boundary `cycles`, is on `chart`'s axis. A pole inside a
/// face's region is a vertex of it (tier 3's rule), so on a finished body
/// this is whether the faces hold a pole inside them.
///
/// # Errors
///
/// A vertex's distance from the axis in band, where none is on it.
fn holds_a_pole<T: Decide>(
    body: &Body<T>,
    chart: &crate::chart::Chart<T>,
    interior: &[EdgeKey],
    cycles: &[Vec<HeKey>],
    band: Band,
) -> Result<bool, Indeterminate> {
    let start = |he: HeKey| proven(&body.half_edges, he, EntityId::HalfEdge).start;
    let rim: Vec<VertexKey> = cycles.iter().flatten().map(|&he| start(he)).collect();
    let inside: Vec<T> = interior
        .iter()
        .flat_map(|&edge| {
            let data = proven(&body.edges, edge, EntityId::Edge);
            [data.he_plus, data.he_minus]
        })
        .filter(|&he| !rim.contains(&start(he)))
        .map(|he| {
            chart.radial(body.linked_vertex_point(start(he), EntityId::HalfEdge(he), "start"))
        })
        .collect();
    meets_axis(&inside, band)
}

/// The edges both of whose sides bound faces of `faces` — the seams a
/// periodic chart's branches meet along, or the one a single face
/// walks twice — in edge-arena order.
fn interior_edges<T: Real>(body: &Body<T>, faces: &[FaceKey]) -> Vec<EdgeKey> {
    body.edges()
        .filter(|&(edge, data)| {
            let (fp, fm) = crate::readback::edge_sides_of(body, edge, data).faces();
            faces.contains(&fp) && faces.contains(&fm)
        })
        .map(|(edge, _)| edge)
        .collect()
}

/// What the rim surgery of a chart that wraps its period is handed:
/// the surviving side's faces, unreduced, and the seams they meet along;
/// the dying side reduced to one face; and how the record reads them.
struct BandSite<'a, T: Real> {
    host_faces: &'a [FaceKey],
    guest: FaceKey,
    seams: &'a [EdgeKey],
    twins: &'a TwinIndex,
    rows: &'a RingSource<'a, T>,
    designated: FaceKey,
}

/// What a band's surgery built: the rim face that carries the record's
/// identity, the ring the glue made before the seams absorbed it, and
/// the seam's pieces where the surgery divided one.
struct SeamedRim {
    face: FaceKey,
    ring: LoopKey,
    ring_edges: Vec<(EdgeKey, EdgeOrigin)>,
    ring_vertices: Vec<(VertexKey, VertexOrigin)>,
    seam_pieces: Vec<(EdgeKey, EdgeKey)>,
}

/// **The rim of a chart that wraps its period through a pole**, built
/// as a seamed band: the surviving side's own faces, each bounded by
/// its outer boundary, its seams cut short, and the dying side's
/// boundary.
///
/// `host_faces` are the surviving chart's faces, unreduced, and `seams`
/// the edges they lie on both sides of: one face whose one seam, a wrap
/// edge, ends at its tip, read off the face's loop walk
/// ([`crate::surface_boundary::tips`]); or two branches meeting along
/// two seams at a vertex nothing else reaches. Either way the seams run
/// from the host's boundary to that POLE, and the guest — reduced to one
/// ring-free face — lies over the pole on the same surface.
///
/// The surgery keeps every surviving edge: the glue (`kfmrh`) makes the
/// guest's boundary a ring of the first host face, and each seam's pole
/// end is then RE-ANCHORED on the ring vertex that corresponds to its
/// boundary end, through a strut along the seam's own carrier that
/// `kev` collapses. One seam's tip is collapsed so directly. Two seams
/// cannot both be re-anchored through one
/// pole, so the second is first moved off it onto a copy of it
/// (`mev_null`), and the strut that would reach its ring vertex
/// splits the first face (`mef`) along the first seam; the piece that
/// holds the pole dies into the second face (`kef`). What is left is
/// each host face bounded by its own boundary, its seams' boundary
/// pieces, and its share of the ring — the convention the full revolve
/// mints — with the pole and every scaffold edge gone. The ring's loop
/// is absorbed into the first face's outer loop and is listed in
/// `dead`; the scaffolding the surgery mints and kills is in no row and
/// is not.
fn seamed_band<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    site: &BandSite<'_, T>,
    band: Band,
    tol: Tol,
    dead: &mut ShellRetired,
) -> Result<SeamedRim, ShellError<T>> {
    let &BandSite {
        host_faces,
        guest,
        seams,
        twins,
        rows,
        designated,
    } = site;
    let not_expressible = |what: &'static str| ShellError::OpenFaceRimNotExpressible {
        face: designated,
        what,
    };
    let rim_error = |error: EulerOpError| ShellError::Rim {
        face: designated,
        error: error.from_driver(),
    };
    let host = host_faces[0];
    let host_surface = proven(&body.faces, host, EntityId::Face).surface;
    let host_cycle = cycle_of(body, body.proven_face(host).outer().0);
    let at = |body: &Body<T>, he: HeKey| proven(&body.half_edges, he, EntityId::HalfEdge).start;
    // The pole. One seam is a wrap edge kept to its end: the pole is its
    // tip, read off the face's loop walk. Two seams, one per branch,
    // meet at a pole nothing else reaches.
    let pole = match (host_faces, seams) {
        (&[_], &[_]) => {
            let tips = crate::surface_boundary::tips(body, &host_cycle).unwrap_or_else(|| {
                unreachable!("{host:?}'s outer loop was walked live, so its tips resolve")
            });
            match tips[..] {
                [tip] => Some(Pole::Tip(tip)),
                _ => None,
            }
        }
        (&[_, _], &[a, b]) => {
            let ends = crate::query::edge_ends::<T>;
            let (s, t) = ends(body, a);
            [s, t]
                .into_iter()
                .find(|&v| {
                    valence(body, v) == 2
                        && [a, b].iter().all(|&e| {
                            let (s, t) = ends(body, e);
                            s == v || t == v
                        })
                })
                .map(Pole::Branches)
        }
        _ => None,
    };
    let Some(pole) = pole else {
        return Err(not_expressible(
            "the designated chart wraps its period, but it is neither one face whose seam ends \
             at a pole nor two branches whose seams meet at one",
        ));
    };
    let (Pole::Tip(pole_vertex) | Pole::Branches(pole_vertex)) = pole;
    // The host face's corner at the pole: `into` arrives along one seam,
    // `out_of` leaves along the other (along the same seam, at a tip).
    let Some(&out_of) = host_cycle.iter().find(|&&he| at(body, he) == pole_vertex) else {
        return Err(not_expressible(
            "the designated chart wraps its period, but its first face does not reach the pole",
        ));
    };
    let into = proven(&body.half_edges, out_of, EntityId::HalfEdge).prev;
    let edge_of = |body: &Body<T>, he: HeKey| proven(&body.half_edges, he, EntityId::HalfEdge).edge;
    let (ea, eb) = (edge_of(body, into), edge_of(body, out_of));
    let (ba, bb) = (at(body, into), body.proven_half_edge_end(out_of));
    let (Some(ga), Some(gb)) = (
        guest_corner(body, guest, twins, ba),
        guest_corner(body, guest, twins, bb),
    ) else {
        return Err(not_expressible(
            "a seam of the designated chart has no corner of the cavity counterpart to end on",
        ));
    };
    let point = |body: &Body<T>, v: VertexKey| body.resolve_vertex_point(v, crate::live::Proven);
    let (p_pole, p_ga, p_gb) = (point(body, pole_vertex), point(body, ga), point(body, gb));
    // Each corner the seams will end on lies on its seam strictly
    // between the boundary and the pole: the band between the boundary
    // and the ring is then the designated face's own, and not a stretch
    // of its surface past the boundary (a junction the cavity's wall
    // meets below the designated face's own).
    for (seam, boundary, corner) in [(ea, ba, p_ga), (eb, bb, p_gb)]
        .into_iter()
        .take(seams.len())
    {
        let p_boundary = point(body, boundary);
        let reach = along(
            body,
            seam,
            p_boundary,
            p_pole,
            host_surface,
            band,
            designated,
        )?;
        if strictly_inside(&reach, corner, band)?.is_none() {
            return Err(not_expressible(
                "the cavity counterpart's corner does not project onto the designated chart's \
                 seam between its boundary and the pole, so the rim is not a band of the \
                 designated face",
            ));
        }
    }

    // The shared core. The glue makes the guest's boundary a ring of the
    // host face; a strut along a seam's carrier joins the vertex `target`
    // leaves to the ring corner `ring` leaves; `kev` collapses the strut's
    // half that ends at `moved`, re-anchoring `seam` on the corner.
    let glue = |body: &mut Body<T>, dead: &mut ShellRetired| {
        let fused = glue_ring(body, host, guest, designated, tol, dead)?;
        let rows = ring_rows(body, fused.ring, rows);
        Ok::<_, ShellError<T>>((fused.ring, rows))
    };
    let leaving = |body: &Body<T>, ring: LoopKey, v: VertexKey| {
        cycle_of(body, ring)
            .into_iter()
            .find(|&he| at(body, he) == v)
            .unwrap_or_else(|| unreachable!("{v:?} is a corner of the ring it was read off"))
    };
    let collapse = |body: &mut Body<T>,
                    strut: (HeKey, HeKey),
                    seam: EdgeKey,
                    moved: VertexKey,
                    corner: geom_core::Point3<T>| {
        let half = if body.proven_half_edge_end(strut.0) == moved {
            strut.0
        } else {
            strut.1
        };
        let spec = re_anchored(body, seam, moved, corner, designated, band)?;
        body.kev_describing(half, &[(seam, spec)], tol)
            .map(|killed| killed.killed_vertex)
            .map_err(rim_error)
    };

    let ring = match pole {
        // One seam: the strut runs from the tip to its ring corner and
        // the tip is collapsed onto it.
        Pole::Tip(tip) => {
            let (ring, rows) = glue(body, dead)?;
            let joined = body
                .mekr(
                    crate::euler_ring::MekrSite::Cycles {
                        target: out_of,
                        ring: leaving(body, ring, ga),
                    },
                    along(body, ea, p_pole, p_ga, host_surface, band, designated)?,
                    tol,
                )
                .map_err(rim_error)?;
            dead.loops.push(joined.killed_ring);
            let killed = collapse(body, (joined.he_plus, joined.he_minus), ea, tip, p_ga)?;
            dead.vertices.push(killed);
            (ring, rows)
        }
        // Two seams cannot both be re-anchored through one pole, so the
        // second first leaves it for a copy of it (a null edge), the
        // `station`. Its strut joins the station to its ring corner; the
        // first's splits the first face along the first seam, and the new
        // face, holding the pole and the scaffold between the seams, dies
        // into the second host face. Each strut then collapses.
        Pole::Branches(pole) => {
            let made = body
                .mev_null(
                    crate::euler::MevSite::Fan {
                        he1: out_of,
                        he2: {
                            let data = proven(&body.edges, ea, EntityId::Edge);
                            if data.he_plus == into {
                                data.he_minus
                            } else {
                                data.he_plus
                            }
                        },
                    },
                    crate::null::NewVertexSide::Above,
                )
                .map_err(rim_error)?;
            let (station, off_pole) = (made.vertex, made.he_plus);
            let (ring, rows) = glue(body, dead)?;
            let (ra, rb) = (leaving(body, ring, ga), leaving(body, ring, gb));
            let joined = body
                .mekr(
                    crate::euler_ring::MekrSite::Cycles {
                        target: out_of,
                        ring: rb,
                    },
                    along(body, eb, p_pole, p_gb, host_surface, band, designated)?,
                    tol,
                )
                .map_err(rim_error)?;
            dead.loops.push(joined.killed_ring);
            let split = body
                .mef(
                    crate::euler::MefSite::Chords {
                        he1: off_pole,
                        he2: ra,
                    },
                    along(body, ea, p_pole, p_ga, host_surface, band, designated)?,
                    crate::euler::FaceSurface::Inherit,
                    tol,
                )
                .map_err(rim_error)?;
            body.kef(off_pole).map_err(rim_error)?;
            collapse(body, (joined.he_plus, joined.he_minus), eb, station, p_gb)?;
            let killed = collapse(body, (split.he_plus, split.he_minus), ea, pole, p_ga)?;
            dead.vertices.push(killed);
            (ring, rows)
        }
    };
    let (ring, (ring_edges, ring_vertices)) = ring;
    Ok(SeamedRim {
        face: host,
        ring,
        ring_edges,
        ring_vertices,
        seam_pieces: Vec::new(),
    })
}

/// The pole of a chart that wraps through one ([`seamed_band`]).
#[derive(Clone, Copy)]
enum Pole {
    /// The tip of one face's one seam, a wrap edge.
    Tip(VertexKey),
    /// The vertex two branches' two seams meet at.
    Branches(VertexKey),
}

/// **The rim of a chart that wraps its period between two boundaries**,
/// built as TWO seamed bands: one between each boundary and its cavity
/// twin, as a planar annular cap's two rim regions are one period over.
///
/// `site.host_faces` is one face walking one seam twice, from one
/// boundary to the other — the band a full revolve mints — and the
/// guest, the dying side, is that band's counterpart lying across the
/// middle of it, its own seam left in place by the reduction (on a band
/// there is no hole for the slit to split off).
///
/// The surgery is the pole's ([`seamed_band`]) applied at each end of
/// the seam. The glue (`kfmrh`) makes the guest's boundary a ring of the
/// host and `kemr` kills the guest's seam, leaving one ring per cavity
/// boundary. The host's seam is cut twice between the ring corners
/// (`split_edge`), so each outer piece has an inner end nothing else
/// reaches; a strut along the seam's carrier joins each inner end to its
/// ring corner (`mekr`), the middle piece is killed (`kemr`) and the side
/// it parts off promoted to its own face (`mfkrh`), and each strut is
/// collapsed (`kev`), re-anchoring its piece on the ring corner. What is
/// left is the host face bounded by the seam's start boundary, the seam
/// cut short and its cavity twin; and a new face, on the host's surface,
/// bounded likewise at the seam's end. Both ring loops are absorbed and
/// listed in `dead`, as are the guest's seam and the guest; the cut's
/// scaffolding is in no row and is not. The seam's two pieces, the end's
/// a mint, are the rim's [`RimNaming::seam_pieces`].
///
/// **The record.** The host keeps the rim row; the second band takes ONE
/// [`HoleRim`] row. A hole row is the rim region at one more boundary of
/// the designated chart, and how many faces the operand spent on that
/// region is a fact about its construction, not about the rim — so a
/// region is one row whatever its face count, exactly as
/// [`RimNaming::rim`] names one face for a seamed band of several
/// branches. A band of more than one branch is refused here today; when
/// it is built, its second band's row names its first branch's piece,
/// as the rim row does, and its ring rows still run the whole boundary.
fn band_between_boundaries<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    site: &BandSite<'_, T>,
    band: Band,
    tol: Tol,
    dead: &mut ShellRetired,
) -> Result<(SeamedRim, HoleRim), ShellError<T>> {
    let &BandSite {
        host_faces,
        guest,
        seams,
        twins,
        rows,
        designated,
    } = site;
    let not_expressible = |what: &'static str| ShellError::OpenFaceRimNotExpressible {
        face: designated,
        what,
    };
    let rim_error = |error: EulerOpError| ShellError::Rim {
        face: designated,
        error: error.from_driver(),
    };
    let (&[host], &[seam]) = (host_faces, seams) else {
        return Err(not_expressible(
            "the designated chart wraps its period between two boundaries, but it is not one \
             face walking one seam, the band a full revolve mints",
        ));
    };
    let at = |body: &Body<T>, he: HeKey| proven(&body.half_edges, he, EntityId::HalfEdge).start;
    let point = |body: &Body<T>, v: VertexKey| body.resolve_vertex_point(v, crate::live::Proven);
    let host_surface = proven(&body.faces, host, EntityId::Face).surface;
    // The seam runs forward on its carrier from one boundary to the other.
    let seam_plus = proven(&body.edges, seam, EntityId::Edge).he_plus;
    let (b_start, b_end) = (at(body, seam_plus), body.proven_half_edge_end(seam_plus));
    // The source seam the pieces are recorded against: on an outer
    // designation the host is the designated chart and its seam is that;
    // on a void's the host is the cavity twin, and its seam twins it.
    let source_seam = match rows {
        RingSource::Twins(_) => seam,
        RingSource::Operand(_) => twins
            .edges
            .get(seam)
            .unwrap_or_else(|| ungrafted(EntityId::Edge(seam)))
            .edge()
            .ok_or_else(|| {
                not_expressible(
                    "the inset parts the seam of the designated chart otherwise than the \
                     designated face does",
                )
            })?,
    };
    let (Some(g_start), Some(g_end), Some((_, g1, g2))) = (
        guest_corner(body, guest, twins, b_start),
        guest_corner(body, guest, twins, b_end),
        duplicate_in_loop(body, guest, &[]),
    ) else {
        return Err(not_expressible(
            "a seam of the designated chart has no corner of the cavity counterpart to end on",
        ));
    };
    let guest_seam = (at(body, g1), at(body, g2));
    if b_start == b_end || (guest_seam != (g_start, g_end) && guest_seam != (g_end, g_start)) {
        return Err(not_expressible(
            "the cavity counterpart's seam does not join the corners that stand for the \
             designated seam's two boundary ends",
        ));
    }
    let (p_start, p_end) = (point(body, g_start), point(body, g_end));
    // Each corner lies on the seam strictly between its boundaries, the
    // start's corner nearer the start: each band is then the designated
    // face's own, and not a stretch of its surface past a boundary.
    //
    // The seam's stretch is read through `along`, as the pole's is. From
    // `start(he_plus)` to `end(he_plus)` it answers the seam's own
    // carrier — `he_plus` fixes the parameter's direction (`entity.rs`)
    // — so its parameters are the ones `split_edge` cuts at below.
    let (s_start, s_end) = {
        let (q_start, q_end) = (point(body, b_start), point(body, b_end));
        let reach = along(body, seam, q_start, q_end, host_surface, band, designated)?;
        let (Some(s_start), Some(s_end)) = (
            strictly_inside(&reach, p_start, band)?,
            strictly_inside(&reach, p_end, band)?,
        ) else {
            return Err(not_expressible(
                "the cavity counterpart's corners do not project onto the designated chart's \
                 seam strictly between its two boundaries, so the rim is not two bands of the \
                 designated face",
            ));
        };
        // Each corner inside, the order is one more gap, metered alike.
        let scale = (q_end - q_start).norm() / (reach.param_end - reach.param_start);
        let sign = decide(
            ShellRead::BandCornersOrdered,
            Margin::of((s_end - s_start) * scale),
            band,
        )
        .map_err(|source| ShellError::Escalated {
            source: source.erased(),
        })?;
        if sign != Sign::Positive {
            return Err(not_expressible(
                "the cavity counterpart's corners lie on the designated chart's seam in the \
                 opposite order to the boundaries they stand for, so the rim is not two bands \
                 of the designated face",
            ));
        }
        (s_start, s_end)
    };

    // The glue, as the pole's: the guest's boundary, seam and all,
    // becomes a ring of the host.
    let fused = glue_ring(body, host, guest, designated, tol, dead)?;
    // The guest's seam dies, its two sides each a ring: the end's side is
    // the new one, so the glue's loop stays the start's.
    let (after_g1, _) = split_cycle(body, fused.ring, g1, g2);
    let (first, second) = if after_g1.iter().any(|&he| at(body, he) == g_end) {
        (g1, g2)
    } else {
        (g2, g1)
    };
    let parted = body.kemr(first, second).map_err(rim_error)?;
    dead.edges.push(parted.killed_edge);
    let (start_ring, end_ring) = (fused.ring, parted.ring);
    let (ring_edges, ring_vertices) = ring_rows(body, start_ring, rows);
    let (end_edges, end_vertices) = ring_rows(body, end_ring, rows);

    // The cut: the seam keeps its start piece, then the middle, then the
    // end piece, at the thirds between the two corners.
    let third = (s_end - s_start) / T::from_f64(3.0);
    let lower = body
        .split_edge(seam, s_start + third, tol)
        .map_err(rim_error)?;
    let middle = lower.new_edge;
    let upper = body
        .split_edge(middle, s_end - third, tol)
        .map_err(rim_error)?;
    let (top, m_a, m_b) = (upper.new_edge, lower.vertex, upper.vertex);
    let plus = |body: &Body<T>, e: EdgeKey| proven(&body.edges, e, EntityId::Edge).he_plus;
    let leaving = |body: &Body<T>, ring: LoopKey, v: VertexKey| {
        cycle_of(body, ring)
            .into_iter()
            .find(|&he| at(body, he) == v)
            .unwrap_or_else(|| unreachable!("{v:?} is a corner of the ring it was read off"))
    };
    // Both struts stand at the corners the seam's forward pass leaves its
    // cut points from, so the middle's forward half parts the end's band
    // off.
    let strut_a = body
        .mekr(
            crate::euler_ring::MekrSite::Cycles {
                target: plus(body, middle),
                ring: leaving(body, start_ring, g_start),
            },
            along(
                body,
                seam,
                point(body, m_a),
                p_start,
                host_surface,
                band,
                designated,
            )?,
            tol,
        )
        .map_err(rim_error)?;
    dead.loops.push(strut_a.killed_ring);
    let strut_b = body
        .mekr(
            crate::euler_ring::MekrSite::Cycles {
                target: plus(body, top),
                ring: leaving(body, end_ring, g_end),
            },
            along(
                body,
                top,
                point(body, m_b),
                p_end,
                host_surface,
                band,
                designated,
            )?,
            tol,
        )
        .map_err(rim_error)?;
    dead.loops.push(strut_b.killed_ring);
    let middle_minus = proven(&body.edges, middle, EntityId::Edge).he_minus;
    let parted = body
        .kemr(plus(body, middle), middle_minus)
        .map_err(rim_error)?;
    // The parted side is wound as the host's own region was, so it is
    // promoted as the host's piece and takes the host's bit (check 6
    // reads it against the winding).
    let made = body.mfkrh_piece(parted.ring).map_err(rim_error)?;
    // Each strut's `he_minus` runs from its ring corner to its cut point,
    // which the collapse merges away.
    let moved = re_anchored(body, seam, m_a, p_start, designated, band)?;
    body.kev_describing(strut_a.he_minus, &[(seam, moved)], tol)
        .map_err(rim_error)?;
    let moved = re_anchored(body, top, m_b, p_end, designated, band)?;
    body.kev_describing(strut_b.he_minus, &[(top, moved)], tol)
        .map_err(rim_error)?;
    Ok((
        SeamedRim {
            face: host,
            ring: start_ring,
            ring_edges,
            ring_vertices,
            seam_pieces: vec![(seam, source_seam), (top, source_seam)],
        },
        HoleRim {
            face: made.face,
            ring: end_ring,
            ring_edges: end_edges,
            ring_vertices: end_vertices,
        },
    ))
}

/// **The rim glue**: `kfmrh` kills `guest`, its outer loop becoming a
/// ring of `host`, and the guest's shell fusing into the host's. The
/// ring's edges name the guest's surface and lie on the host's once it
/// dies, so the kill takes their re-descriptions — a key swap with the
/// carrier untouched, which the door certifies against the geometry
/// rather than taking the swap on trust. An edge the loop walks twice
/// (a band's seam) is re-described once. The kill's deaths are appended
/// to `dead`.
fn glue_ring<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    host: FaceKey,
    guest: FaceKey,
    designated: FaceKey,
    tol: Tol,
    dead: &mut ShellRetired,
) -> Result<crate::euler_ring::KfmrhResult, ShellError<T>> {
    let guest_data = body.proven_face(guest);
    let (guest_outer, guest_surface) = (guest_data.outer().0, guest_data.record().surface);
    let host_surface = proven(&body.faces, host, EntityId::Face).surface;
    let mut carried: Vec<_> = Vec::new();
    for (edge, description) in loop_rekeyed(body, guest_outer, guest_surface, host_surface) {
        if carried.iter().all(|&(e, _)| e != edge) {
            carried.push((edge, description));
        }
    }
    let fused = body
        .kfmrh_describing(host, guest, &carried, tol)
        .map_err(|error| ShellError::Rim {
            face: designated,
            error: error.from_driver(),
        })?;
    dead.faces.push(fused.killed_face);
    dead.surfaces.extend(fused.killed_surface);
    dead.shells.extend(fused.killed_shell);
    Ok(fused)
}

/// The corner of `guest`'s outer loop standing for the boundary vertex
/// `v`: its twin on an outer designation, its source on a void's.
fn guest_corner<T: Real>(
    body: &Body<T>,
    guest: FaceKey,
    twins: &TwinIndex,
    v: VertexKey,
) -> Option<VertexKey> {
    cycle_of(body, body.proven_face(guest).outer().0)
        .into_iter()
        .map(|he| proven(&body.half_edges, he, EntityId::HalfEdge).start)
        .find(|&g| {
            twins.vertices.get(g) == Some(&VertexOrigin::Vertex(v))
                || twins.vertices.get(v) == Some(&VertexOrigin::Vertex(g))
        })
}

/// Where `corner` projects onto `stretch` — an [`along`] answer — when
/// it lands strictly inside it: its parameter on the stretch's carrier,
/// read about the stretch's middle and placed against its ends by the one
/// span reading ([`geom_brep::curve_pair::Span::place_param`]), inside
/// and at no end. Both band surgeries place a counterpart corner on a
/// seam through it; the two-boundary band then asks one more question of
/// its two corners, their order (`ShellRead::BandCornersOrdered`), which a
/// pole's seam, holding one corner, has no use for.
fn strictly_inside<T: Decide>(
    stretch: &geom_brep::EdgeCurveSpec<T>,
    corner: geom_core::Point3<T>,
    band: Band,
) -> Result<Option<T>, ShellError<T>> {
    let (s0, s1) = (stretch.param_start, stretch.param_end);
    let Some(s) = stretch.carrier.param_near(corner, geom::mid_param(s0, s1)) else {
        return Ok(None);
    };
    let span = geom_brep::curve_pair::Span::new(&stretch.carrier, (s0, s1));
    match span
        .place_param(s, band)
        .map_err(|source| ShellError::Escalated { source })?
    {
        geom_brep::curve_pair::Place::Inside => Ok(Some(s)),
        _ => Ok(None),
    }
}

/// A stretch of an edge's carrier ([`stretch_between`]).
struct Stretch<T: Real> {
    /// The edge's own carrier, or it reversed.
    carrier: geom_brep::StatedCurve<T>,
    /// Its two ends' parameters on `carrier`, the first the lesser.
    ends: (T, T),
}

/// **The stretch of an edge's carrier between two points of it**, `from`
/// first: the carrier over the edge's `span`, run forward or reversed, with
/// the two points' parameters, rising. `None` where the two stand at one
/// parameter, or the carrier reads none.
///
/// Which way it runs is the difference of the two parameters, each where the
/// shorter way from the span's middle ends ([`geom::Curve3::param_beside`]),
/// metered at the carrier's least speed, so the margin is a length. The chord
/// over the gap is no speed here: two points at one place have neither, and a
/// gap that a box holds both ways round bounds none. A spline reads no
/// parameter, so the least speed is a closed form's, and positive. A point that a box leaves astride the middle's antipode
/// is on either side of the middle, and the two ways are two arcs of one
/// circle: the box is then undecided.
///
/// # Errors
///
/// The band's escalation, where the box does not say which way.
fn stretch_between<T: Decide>(
    forward: &geom_brep::StatedCurve<T>,
    (t0, t1): (T, T),
    (from, to): (geom_core::Point3<T>, geom_core::Point3<T>),
    band: Band,
) -> Result<Option<Stretch<T>>, Indeterminate> {
    let near = geom::mid_param(t0, t1);
    let stretch = |carrier: &geom::Curve3<T>, near: T| -> Result<Option<(T, T)>, Indeterminate> {
        let (Some(a), Some(b)) = (
            carrier.param_beside(from, near),
            carrier.param_beside(to, near),
        ) else {
            return Ok(None);
        };
        let least = geom::carrier_speed::speed_inf(carrier);
        let sign = decide(ShellRead::SeamStretch, Margin::metered(b - a, least), band)
            .map_err(geom_core::decision::Escalation::erased)?;
        Ok((sign == Sign::Positive).then_some((a, b)))
    };
    if let Some(ends) = stretch(forward, near)? {
        return Ok(Some(Stretch {
            carrier: forward.clone(),
            ends,
        }));
    }
    let reversed = forward.reversed();
    let Some(mid) = reversed.param_near(forward.eval(near), T::zero()) else {
        return Ok(None);
    };
    Ok(stretch(&reversed, mid)?.map(|ends| Stretch {
        carrier: reversed,
        ends,
    }))
}

/// **The parameter of a point of an edge's own span**: named about the span's
/// middle. An edge spans a turn at most
/// ([`geom_brep::CertifyError::WindingExceeded`]), so every place on it is
/// within half a turn of the middle, and may be further from either end.
fn place_within<T: Decide>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    at: geom_core::Point3<T>,
) -> Option<T> {
    carrier.param_near(at, geom::mid_param(t0, t1))
}

/// **Which way a seam's stretch runs, over a box** ([`stretch_between`]).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod stretch_rows {
    use geom::{Circle, Curve3, Frame};
    use geom_core::{Band, Decide, Interval, Point3, Size, Tol, Vec3};

    /// How a unit circle's stretch from the point at `-2` to the point at
    /// `to` runs, the edge's middle at `0`: forward, reversed, or undecided.
    fn runs<T: Decide>(to: T) -> Option<bool> {
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let circle = Curve3::Circle(Circle::new(frame, Size::one()));
        let circle = geom_brep::StatedCurve::new(circle);
        let ends = (circle.eval(T::from_f64(-2.0)), circle.eval(to));
        let span = (T::from_f64(-3.0), T::from_f64(3.0));
        let band = Band::linear(Tol::witness()).unwrap();
        let super::Stretch { carrier, .. } = super::stretch_between(&circle, span, ends, band)
            .ok()?
            .unwrap();
        let along = carrier.deriv(T::zero()).dot(circle.deriv(T::zero()));
        geom_core::k_stats::prove(
            super::ShellRead::SeamStretch,
            geom_core::Margin::sign_of(along),
        )
        .ok()
        .map(|sign| sign == geom_core::Sign::Positive)
    }

    /// Either side of the point opposite the middle, the stretch is another
    /// arc of the circle: a box over both sides says neither, and one clear
    /// of it says its members'. Red where the way is read off the
    /// difference of two names: the box then says forward.
    #[test]
    fn a_box_astride_the_point_opposite_the_middle_takes_neither_arc() {
        let opposite = -core::f64::consts::PI;
        assert_eq!(runs(opposite + 0.005), Some(false), "a member past it");
        assert_eq!(runs(opposite - 0.005), Some(true), "a member short of it");
        let over = |lo: f64, hi: f64| runs(Interval::from_bounds(opposite + lo, opposite + hi));
        assert_eq!(over(-0.01, 0.01), None, "the box of both");
        assert_eq!(over(0.02, 0.04), Some(false), "a box clear of it");
    }

    /// The box of both arcs escalates a margin, which a narrower box moves, and
    /// two corners at one point have no stretch. Red where the gap is metered
    /// by the chord over itself, which is no number at either.
    #[test]
    fn a_stretch_left_open_or_of_no_length_still_has_a_margin() {
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        fn read<T: Decide>(frame: Frame<T>, to: T) -> Result<bool, geom_core::Indeterminate> {
            let circle =
                geom_brep::StatedCurve::new(Curve3::Circle(Circle::new(frame, Size::one())));
            let ends = (circle.eval(T::from_f64(-2.0)), circle.eval(to));
            let span = (T::from_f64(-3.0), T::from_f64(3.0));
            let band = Band::linear(Tol::witness()).unwrap();
            super::stretch_between(&circle, span, ends, band).map(|found| found.is_some())
        }
        let pi = core::f64::consts::PI;
        let both = read(frame, Interval::from_bounds(-pi - 0.01, -pi + 0.01));
        assert!(
            matches!(both, Err(open) if open.margin != geom_core::MarginDiag::INVALID),
            "the box of both arcs: {both:?}"
        );
        let nowhere = read(
            Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            -2.0_f64,
        );
        assert_eq!(nowhere, Ok(false), "two corners at one point");
    }

    /// A corner on a seam is named inside its span, however long the seam and
    /// wherever on it the corner is. Red where it is named about one of the
    /// seam's ends, which can stand more than half a turn from it.
    #[test]
    fn a_corner_on_a_long_seam_is_named_inside_it() {
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let circle = Curve3::Circle(Circle::new(frame, Size::one()));
        let circle = geom_brep::StatedCurve::new(circle);
        let mut rng = test_utils::fuzz::Rng::from_seed(0x4a22);
        for _ in 0..20_000 {
            let start = rng.range(-7.0, 7.0);
            let end = start + rng.range(0.1, core::f64::consts::TAU - 0.01);
            let t = start + (end - start) * rng.range(0.001, 0.999);
            let got = super::place_within(&circle, (start, end), circle.eval(t)).unwrap();
            assert!(
                (got - t).abs() < 1e-12,
                "{t} on [{start}, {end}] is named {got}"
            );
        }
    }

    /// A short stretch by the middle of a seam whose own ends are boxed: the
    /// middle is boxed with them, and both corners are read about it. Red
    /// where the gap is read off each corner's step from the middle, which
    /// widens it by the middle's own box, twice.
    #[test]
    fn a_boxed_seams_short_stretch_still_says_which_way() {
        use geom_core::Real as _;
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let circle = Curve3::Circle(Circle::new(frame, Size::one()));
        let circle = geom_brep::StatedCurve::new(circle);
        let at = |t: f64| circle.eval(Interval::from_f64(t));
        let band = Band::linear(Tol::witness()).unwrap();
        for w in [0.0, 0.06, 0.2] {
            let around = |t: f64| Interval::from_bounds(t - w, t + w);
            let span = (around(-1.5), around(1.5));
            let got = super::stretch_between(&circle, span, (at(-0.05), at(0.05)), band);
            assert!(
                matches!(got, Ok(Some(_))),
                "ends boxed by {w}: {:?}",
                got.map(|found| found.is_some())
            );
        }
    }
}

/// A scaffold edge's spec: the stretch of `edge`'s own carrier from
/// `from` to `to`, described in `surface`'s chart and oriented so its
/// parameter runs forward from `from`.
fn along<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
    from: geom_core::Point3<T>,
    to: geom_core::Point3<T>,
    surface: crate::geometry::SurfaceKey,
    band: Band,
    designated: FaceKey,
) -> Result<geom_brep::EdgeCurveSpec<T>, ShellError<T>> {
    let data = body.proven_edge(edge);
    let Some(curve) = data.certified() else {
        unreachable!("{edge:?} is a seam of a finished wall, and a finished wall has no null edge")
    };
    let (t0, t1) = curve.params();
    let found = stretch_between(curve.stored_carrier(), (t0, t1), (from, to), band)
        .map_err(|source| ShellError::Escalated { source })?;
    let Some(Stretch {
        carrier,
        ends: (param_start, param_end),
    }) = found
    else {
        return Err(ShellError::OpenFaceRimNotExpressible {
            face: designated,
            what: "a seam of the designated chart has no carrier stretch to the counterpart's \
                   corner",
        });
    };
    Ok(geom_brep::EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::chart(surface),
        carrier,
        param_start,
        param_end,
    })
}

/// `edge`'s own description with its end at `moved` carried to `onto`
/// along its carrier: the spec a `kev` that merges `moved` away hands
/// the merged seam. It is the child a split at `onto` keeps
/// ([`geom_brep::EdgeCurve::split_specs`]), so the description is
/// restricted to the shortened interval exactly as a split restricts
/// it; a pair is asked the must-carry rule again over that interval
/// ([`geom_brep::reask_pair`]), since the verdict reads the edge's
/// extent and stations, which the shortening moves.
fn re_anchored<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    edge: EdgeKey,
    moved: VertexKey,
    onto: geom_core::Point3<T>,
    designated: FaceKey,
    band: Band,
) -> Result<geom_brep::EdgeCurveSpec<T>, ShellError<T>> {
    let data = body.proven_edge(edge);
    let Some(curve) = data.certified() else {
        unreachable!("{edge:?} is a seam of a finished wall, which has no null edge")
    };
    let (t0, t1) = curve.params();
    let starts_there =
        proven(&body.half_edges, data.record().he_plus, EntityId::HalfEdge).start == moved;
    let Some(landed) = place_within(curve.carrier(), (t0, t1), onto) else {
        return Err(ShellError::OpenFaceRimNotExpressible {
            face: designated,
            what: "a seam of the designated chart has no carrier stretch to the counterpart's \
                   corner",
        });
    };
    let (kept_before, kept_after) = curve.split_specs(landed);
    let mut kept = if starts_there {
        kept_after
    } else {
        kept_before
    };
    if let geom_brep::EdgeDescriptionSpec::OnPair { pair, declared } = kept.description {
        kept.description = Body::reask_on(
            &crate::wedge_reach::FacePoints::of(body),
            pair,
            crate::edge_faces(body, edge),
            &kept.carrier,
            (kept.param_start, kept.param_end),
            declared,
            band,
        )
        .map_err(|refusal| rim_seam_refusal(edge, refusal))?;
    }
    // An image is asked the same over the kept stretch, as every door
    // that keeps one is. Every edge re-anchored here is a seam of the
    // designated chart, with both faces on its one surface key, which
    // the rule leaves alone, so no input reaches its demand here.
    if let geom_brep::EdgeDescriptionSpec::Chart { wrap: false, .. } = kept.description
        && let Some(description) = Body::reask_chart_on(
            &crate::wedge_reach::FacePoints::of(body),
            edge,
            &kept.carrier,
            (kept.param_start, kept.param_end),
            band,
        )
        .map_err(|refusal| rim_seam_refusal(edge, refusal))?
    {
        kept.description = description;
    }
    Ok(kept)
}

/// The shell's refusal of a wall seam the rim shortens, whose pair the
/// must-carry rule refuses over the kept stretch ([`re_anchored`]).
fn rim_seam_refusal<T: Real>(edge: EdgeKey, refusal: geom_brep::PairRefusal) -> ShellError<T> {
    match refusal {
        geom_brep::PairRefusal::Mixed(stations) => ShellError::RimSeamMixed { edge, stations },
        geom_brep::PairRefusal::InBand(escalation) => ShellError::Escalated {
            source: escalation.diag(),
        },
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod rim_seam_rows {
    use super::{ShellError, rim_seam_refusal};
    use crate::entity::EdgeKey;

    /// **A shortened seam read mixed refuses as the rim's seam**, naming
    /// the two stations and ending in the shell's lever. No door is known
    /// to build the pose (a kept stretch whose stations straddle a crease
    /// the full seam's did not), so the row pins the refusal the re-ask
    /// maps to rather than a body that reaches it.
    #[test]
    fn a_mixed_rim_seam_refuses_naming_its_stations() {
        let stations = geom_brep::MixedStations::Class {
            transverse: 3,
            smooth: 4,
        };
        let refusal: ShellError<f64> =
            rim_seam_refusal(EdgeKey::default(), geom_brep::PairRefusal::Mixed(stations));
        let ShellError::RimSeamMixed { stations: got, .. } = refusal else {
            panic!("a mixed re-ask is the rim seam's refusal, got {refusal:?}");
        };
        assert_eq!(got, stations);
        let text = refusal.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.starts_with("a wall seam the rim shortens, ")
                && text.ends_with("Recourse: change the wall thickness, or move the geometry"),
            "the refusal names the seam and the shell's lever: {text}"
        );
    }

    /// **Two readings of a seam that disagree end every door as a defect,
    /// with no recourse.** The reader's own refusal, not a hand-built one:
    /// a sphere and a cylinder of one radius about one axis, read along a
    /// meridian circle that lies on the sphere and leaves the cylinder past
    /// its equator (`review_must_carry_rule_r2_probes`' triple). Its
    /// stations read a corner where the one reading of the faces' contact
    /// along the carrier reads a touch
    /// ([`geom_brep::MixedStations::Contrary`]). No edit is known to reach
    /// two readings that disagree, so neither the shell's wall seam nor
    /// the offset's moved edge offers its edit, and the offset's standing
    /// is a kernel fault. Red where a door renders the stations with its
    /// own recourse rather than through [`geom_brep::MixedStations::ending`].
    #[test]
    fn a_contrary_reading_ends_every_door_as_a_defect() {
        use geom::{Curve3, Surface};
        use geom_core::{Band, Point3, Tol, Vec3};
        let frame = || {
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            )
        };
        let sphere = Surface::Sphere {
            frame: frame(),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let cylinder = Surface::Cylinder {
            frame: frame(),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let carrier = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let Ok(band) = Band::linear(Tol::witness()) else {
            panic!("the witness tolerance forms a band");
        };
        let extent = geom_core::test_support::fixture_lever(
            (2.0 * (band.zero() * band.escalate()).sqrt()).sqrt(),
        );
        let key = |n: u64| -> geom_brep::SurfaceKey {
            slotmap::KeyData::from_ffi((1_u64 << 32) | n).into()
        };
        let Err(refusal) = geom_brep::reask_pair(
            [(key(1), &sphere), (key(2), &cylinder)],
            &carrier,
            (core::f64::consts::FRAC_PI_2, 0.0),
            geom_brep::ReachBounds::exact(extent),
            None,
            band,
        ) else {
            panic!("a carrier that leaves the cylinder is not one join of the pair");
        };
        assert_eq!(
            refusal,
            geom_brep::PairRefusal::Mixed(geom_brep::MixedStations::Contrary { crossing: false }),
            "the stations' corner against the reader's touch"
        );
        let undecided = |text: &str| {
            [
                "Recourse",
                "move the geometry",
                "undecided",
                "could not be read",
            ]
            .iter()
            .any(|word| text.contains(word))
        };
        let shell: ShellError<f64> = rim_seam_refusal(EdgeKey::default(), refusal);
        let text = shell.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.starts_with("a wall seam the rim shortens, ")
                && text.contains("the two readings disagree")
                && text.ends_with(geom_core::KERNEL_OR_FILE_DEFECT_ENDING)
                && !undecided(&text),
            "the shell's seam: {text}"
        );
        let offset: crate::ReplaceFaceError<f64> =
            crate::offset_restate::pair_refusal(EdgeKey::default(), refusal);
        assert_eq!(offset.refusal(), Err(geom_core::ladder::Aborts));
        let text = offset.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.starts_with("along an edge the offset moves, ")
                && text.contains("the two readings disagree")
                && text.ends_with(geom_core::KERNEL_OR_FILE_DEFECT_ENDING)
                && !undecided(&text),
            "the offset's moved edge: {text}"
        );
    }
}

#[cfg(test)]
#[path = "shell_edge_turn_rows.rs"]
mod edge_turn_rows;

#[cfg(test)]
#[path = "shell_side_turn_rows.rs"]
mod side_turn_rows;

#[cfg(test)]
mod pcurve_finding_endings {
    #![allow(clippy::unwrap_used)]
    use super::ShellError;
    use crate::entity::{FaceKey, HalfEdgeKey};
    use crate::pcurves::PcurveMintError;
    use crate::validate::ValidationError;
    use geom_brep::{OffMargin, PcurveCertifyError};
    use geom_core::MarginDiag;

    /// The thin solid's finding set holding `finding` alone, as the
    /// finish or the cavity's completion reports it.
    fn not_valid(finding: PcurveMintError) -> ShellError<f64> {
        ShellError::NotValid {
            findings: crate::NotFinished::new(vec![ValidationError::Pcurve { finding }]),
        }
    }

    /// **A completion refusal at the shell door ends as the finish's
    /// finding does, at rest** (D4 ¶1 (iv); [`crate::NotFinished`] reads
    /// its findings at rest at every door): an incidence read in band
    /// ends in the pose lever, never a defect, and a definite miss in the
    /// at-rest "kernel defect or a damaged file"; an undecided reading of
    /// the walk "not yet", a torn loop a defect. No arena key is spelled.
    #[test]
    fn a_completion_refusal_ends_by_its_own_ending() {
        let incidence = |margin| PcurveMintError::Certify {
            half_edge: HalfEdgeKey::default(),
            error: PcurveCertifyError::Incidence(geom_brep::IncidenceRefusal::off_chart(
                geom::SurfaceKind::Cone,
                geom::CurveKind::Circle,
                "WHY",
                margin,
            )),
        };
        let in_band = Some(OffMargin::InBand(MarginDiag::value(4e-9)));
        for (margin, defect) in [(in_band, false), (None, true)] {
            let text = not_valid(incidence(margin)).render(geom_brep::recourse::Reading::Build);
            assert_eq!(
                text.matches("kernel defect").count(),
                usize::from(defect),
                "{text}"
            );
            assert_eq!(
                text.contains(geom_brep::recourse::INCIDENCE_AT_POSE.lever),
                !defect,
                "{text}"
            );
        }
        let cause = geom_core::Indeterminate {
            margin: MarginDiag::value(5e-9),
            band: geom_core::Band::new(1e-9, 1e-8).unwrap(),
            predicate: crate::pcurves::PcurveJointRead::VStretch.erased(),
            terminal_sliver: false,
        };
        for (finding, defect) in [
            (
                PcurveMintError::NetStretchUndecided {
                    half_edge: HalfEdgeKey::default(),
                    cause,
                },
                false,
            ),
            (
                PcurveMintError::LoopNotClosed {
                    face: FaceKey::default(),
                },
                true,
            ),
        ] {
            let text = not_valid(finding).render(geom_brep::recourse::Reading::Build);
            assert_eq!(
                text.matches("kernel defect").count(),
                usize::from(defect),
                "{text}"
            );
            assert_eq!(text.contains("no way through yet"), !defect, "{text}");
            assert!(
                !text.contains("FaceKey") && !text.contains("HalfEdgeKey"),
                "{text}"
            );
        }
    }
}

/// The half-edges of `r#loop` in cycle order. Every loop the seamed
/// band reads bounds a face of a finished wall or is a ring the glue
/// just made of one, so it is a cycle.
#[track_caller]
fn cycle_of<T: Real>(body: &Body<T>, r#loop: LoopKey) -> Vec<HeKey> {
    let LoopBoundary::Cycle { first } = proven(&body.loops, r#loop, EntityId::Loop).boundary else {
        unreachable!(
            "{:?} bounds a face of a finished wall, so it is a cycle",
            r#loop
        )
    };
    body.loop_walk(first).closed("loop", first)
}

/// Pair the cavity counterpart's hole with the designated face's own.
///
/// A designated face's rim is one region per BOUNDARY the counterpart
/// sits inside: the annulus between the two outer loops, plus one
/// annulus per hole. This returns the `(source_ring, rim_ring)`
/// correspondence those extra regions need.
///
/// **Scope, stated rather than implied**: zero or ONE hole. A
/// designated face with two or more holes has a pairing this door does
/// not derive — the enclosure question stops being the single
/// comparison below — and refuses typed rather than guessing at it.
fn pair_rings<T: Decide>(
    body: &Body<T>,
    rim: FaceKey,
    source: FaceKey,
    band: Band,
) -> Result<Vec<(crate::entity::LoopKey, crate::entity::LoopKey)>, ShellError<T>> {
    let rings_of = |face: FaceKey| proven(&body.faces, face, EntityId::Face).rings.clone();
    let rim_rings = rings_of(rim);
    let source_rings = rings_of(source);
    let not_expressible =
        |what: &'static str| ShellError::OpenFaceRimNotExpressible { face: rim, what };
    let chart = body.proven_face(rim).expect_described().clone();
    let escalated = |source| ShellError::Escalated { source };
    match (&rim_rings[..], &source_rings[..]) {
        ([], []) => Ok(Vec::new()),
        ([rim_ring], [source_ring]) => {
            if is_inner_of_concentric_pair(
                &chart,
                &loop_points(body, *source_ring),
                &loop_points(body, *rim_ring),
                band,
            )
            .map_err(escalated)?
            {
                Err(not_expressible(
                    "the designated face's hole does not sit inside the cavity counterpart's",
                ))
            } else if is_inner_of_concentric_pair(
                &chart,
                &loop_points(body, *rim_ring),
                &loop_points(body, *source_ring),
                band,
            )
            .map_err(escalated)?
            {
                Ok(vec![(*source_ring, *rim_ring)])
            } else {
                Err(not_expressible(
                    "the designated face's hole and the cavity counterpart's do not nest",
                ))
            }
        }
        _ => Err(not_expressible(
            "the designated face and its cavity counterpart do not each carry the same single \
             hole, and this door pairs no more than one",
        )),
    }
}

/// A loop of `face` that walks one edge in BOTH directions, with the
/// two halves in cycle order — the seam remnant a chart merge leaves,
/// and a slit joining a hole to its outer cycle. Edges in `skip` (a
/// band's seams, already read as such) are passed over.
/// `face` is one this call resolved; its loops, their walks, each
/// member's edge and a lone vertex's point are links, so a miss panics
/// naming the record.
#[track_caller]
fn duplicate_in_loop<T: Real>(
    body: &Body<T>,
    face: FaceKey,
    skip: &[EdgeKey],
) -> Option<(crate::entity::LoopKey, HeKey, HeKey)> {
    let view = body.proven_face(face);
    for (r#loop, members, _) in view.boundary_by_loop() {
        let mut cycle = Vec::new();
        for member in members {
            // loop-discard: unaudited — no arm that asks the same question of the same pair is
            // named
            let BoundaryMember::Edge { edge, he, .. } = member else {
                continue;
            };
            let ek = edge.key();
            if !skip.contains(&ek) {
                cycle.push((he, ek));
            }
        }
        for (i, &(he1, e1)) in cycle.iter().enumerate() {
            for &(he2, e2) in &cycle[i + 1..] {
                if e2 == e1 {
                    return Some((r#loop, he1, he2));
                }
            }
        }
    }
    None
}

/// The two runs a loop's cycle falls into when `he1` and `he2` are
/// removed: the halves strictly after `he1` up to `he2`, and the
/// halves strictly after `he2` up to `he1`. Both are members of the
/// loop's cycle, as [`duplicate_in_loop`] answered them.
#[track_caller]
fn split_cycle<T: Real>(
    body: &Body<T>,
    r#loop: crate::entity::LoopKey,
    he1: HeKey,
    he2: HeKey,
) -> (Vec<HeKey>, Vec<HeKey>) {
    let LoopBoundary::Cycle { first } = proven(&body.loops, r#loop, EntityId::Loop).boundary else {
        unreachable!(
            "{:?} holds the cycle {he1:?} was walked from",
            EntityId::Loop(r#loop)
        )
    };
    let cycle = body.loop_walk(first).closed("loop", first);
    let position = |he: HeKey| {
        cycle.iter().position(|&m| m == he).unwrap_or_else(|| {
            unreachable!(
                "{he:?}, walked as a member of {:?}'s cycle, is in it",
                r#loop
            )
        })
    };
    let (i, j) = (position(he1), position(he2));
    let (lo, hi) = if i < j { (i, j) } else { (j, i) };
    let between: Vec<HeKey> = cycle[lo + 1..hi].to_vec();
    let around: Vec<HeKey> = cycle[hi + 1..]
        .iter()
        .chain(&cycle[..lo])
        .copied()
        .collect();
    if i < j {
        (between, around)
    } else {
        (around, between)
    }
}

/// How many edges emanate from a vertex this call read out of a record
/// ([`Body::vertex_orbit_linked`]: an orbit that does not walk panics
/// naming the hop, since it has no valence to answer).
#[track_caller]
fn valence<T: Real>(body: &Body<T>, vertex: crate::entity::VertexKey) -> usize {
    body.vertex_orbit_linked(vertex).len()
}

/// Sampled points along a run of half-edges — each edge at the
/// certification schedule's own parameters, so a full-period arc is
/// read as the arc rather than as its (collapsed) chord.
fn half_edge_points<T: Decide>(body: &Body<T>, run: &[HeKey]) -> Vec<geom_core::Point3<T>> {
    let mut out = Vec::new();
    for &he in run {
        let key = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        let edge = body.linked_edge(key, EntityId::HalfEdge(he), "edge");
        // A null edge has no carrier to sample, and no extent either.
        let Some(geom) = edge.certified() else {
            continue;
        };
        for i in 0..=8 {
            out.push(geom.carrier().eval(geom.sample_param(i)));
        }
    }
    out
}

/// [`half_edge_points`] over a whole loop.
fn loop_points<T: Decide>(
    body: &Body<T>,
    r#loop: crate::entity::LoopKey,
) -> Vec<geom_core::Point3<T>> {
    // loop-discard: unaudited — no arm that asks the same question of the same pair is named
    let LoopBoundary::Cycle { first } = proven(&body.loops, r#loop, EntityId::Loop).boundary else {
        return Vec::new();
    };
    half_edge_points(body, &body.loop_walk(first).closed("loop", first))
}

/// Whether `inner` is the inner of a CONCENTRIC pair of loops on the
/// chart `surface`, by mean radius about the pair's common centroid,
/// read in that chart ([`chart_read`]). An ordering of two loops known
/// nested, not a containment statement ([`crate::loop_side`]'s module
/// docs): a ring threading one arm of a thin cross is nested in it and
/// reads un-nested here.
///
/// The comparison is a mean radius and not a containment proof, and
/// that is exactly the claim the callers need: the loops compared here
/// are always the two boundaries ONE offset produced from the other —
/// a slit chart's two sides, or a hole and its own offset — so they
/// are concentric by construction and the mean radius is their nesting
/// order. Anything else refuses typed at the call site rather than
/// being read off this. One margin, one decide, metered as the length
/// it is; a read that cannot be decided escalates rather than answering
/// "not enclosed".
fn is_inner_of_concentric_pair<T: Decide>(
    surface: &geom::Surface<T>,
    inner: &[geom_core::Point3<T>],
    outer: &[geom_core::Point3<T>],
    band: Band,
) -> Result<bool, Indeterminate> {
    if inner.is_empty() || outer.is_empty() {
        return Ok(false);
    }
    let Some(read) = chart_read(surface, &[inner, outer], band)? else {
        return Ok(false);
    };
    let (inner, outer) = read.split_at(inner.len());
    let centre = centroid_of(&[inner, outer]);
    let gap = mean_radius(outer, centre) - mean_radius(inner, centre);
    Ok(decide(ShellRead::RimNesting, Margin::of(gap), band)
        .map_err(geom_core::decision::Escalation::erased)?
        == Sign::Positive)
}

/// Point runs read into `surface`'s chart, laid flat in metres: a
/// plane's points as they are (its chart is the plane), a surface of
/// revolution's as `(u·ρ, v·λ, 0)` through
/// [`crate::chart::Chart`] — `ρ` the first point's distance from
/// the axis and `λ` the length one unit of `v` spans. One scale for
/// every point, so the runs are compared in one flat picture.
///
/// **`u` is unwrapped so a run is continuous** however wide it is,
/// short of the period: each point is taken a branch-free step from the
/// one before it in its run (the runs are sampled loops, so neighbours
/// are close), and each later run is then moved by whole periods until
/// its mean `u` is within half a period of the first run's — which a
/// nested pair satisfies, since the inner's mean lies inside the
/// outer's span. `Ok(None)` on a chart with no closed-form read (a
/// spline), or a first point on the axis, where `u` is not defined.
fn chart_read<T: Decide>(
    surface: &geom::Surface<T>,
    runs: &[&[geom_core::Point3<T>]],
    band: Band,
) -> Result<Option<Vec<geom_core::Point3<T>>>, Indeterminate> {
    if matches!(surface, geom::Surface::Plane { .. }) {
        return Ok(Some(
            runs.iter().flat_map(|run| run.iter().copied()).collect(),
        ));
    }
    let Some(chart) = crate::chart::Chart::of(surface) else {
        return Ok(None);
    };
    let Some(&first) = runs.iter().find_map(|run| run.first()) else {
        return Ok(Some(Vec::new()));
    };
    let lever = chart.radial(first);
    if decide(ShellRead::ChartLever, Margin::of(lever), band)
        .map_err(geom_core::decision::Escalation::erased)?
        != Sign::Positive
    {
        return Ok(None);
    }
    // A chart with no one `v` lever (a spheroid's) has no flat picture.
    let Some(v_lever) = chart.v_lever() else {
        return Ok(None);
    };
    let tau = T::tau();
    let mut out = Vec::new();
    let mut reference: Option<T> = None;
    for run in runs {
        let mut us: Vec<T> = Vec::with_capacity(run.len());
        let mut vs: Vec<T> = Vec::with_capacity(run.len());
        for &p in *run {
            let uv = chart.uv_of(p);
            vs.push(uv.y);
            let raw = uv.x;
            us.push(match us.last() {
                // The step from the previous point, brought into (−π, π].
                Some(&prev) => {
                    let (sin, cos) = (raw - prev).sin_cos();
                    // atan2: turn — the angle between two directions, atan2(cross, dot)
                    prev + sin.atan2(cos)
                }
                None => raw,
            });
        }
        if us.is_empty() {
            continue;
        }
        let mean = us.iter().fold(T::zero(), |sum, &u| sum + u) / T::integer(us.len());
        let shift = match reference {
            None => {
                reference = Some(mean);
                T::zero()
            }
            // A whole number of periods bringing this run's mean within
            // half a period of the first run's. The pairs `is_inner_of_concentric_pair` exists
            // for are concentric by construction (its doc), so the inner's
            // mean lies inside the outer's span and no tie arises. It is
            // also asked of pairs not known to nest: both orders before a
            // band seam in the rim pairing, and `pair_rings`' two orders
            // before it refuses. There two full-period runs' means can sit
            // half a period apart; a tie then lands the later run on
            // whichever branch the floor rounds to, a whole period across
            // the flat picture (moving the centroid with it), and the
            // nesting decision reads that placement. Only
            // `ShellRead::RimNesting`'s radii read the shift, numerically at
            // `Sym`, never as an identity.
            Some(at) => tau * ((at - mean) / tau + T::from_f64(0.5)).floor(),
        };
        for (u, v) in us.into_iter().zip(vs) {
            out.push(geom_core::Point3::new(
                (u + shift) * lever,
                v * v_lever,
                T::zero(),
            ));
        }
    }
    Ok(Some(out))
}

/// The centroid of several point runs, accumulated from the first
/// point so the sum stays local to the geometry's own scale.
fn centroid_of<T: Real>(runs: &[&[geom_core::Point3<T>]]) -> geom_core::Point3<T> {
    let base = runs
        .iter()
        .find_map(|run| run.first().copied())
        .unwrap_or(geom_core::Point3::new(T::zero(), T::zero(), T::zero()));
    let mut sum = geom_core::Vec3::new(T::zero(), T::zero(), T::zero());
    let mut n = 0usize;
    for run in runs {
        for p in *run {
            sum = sum + (*p - base);
            n += 1;
        }
    }
    if n == 0 {
        return base;
    }
    base + sum / T::integer(n)
}

/// The mean distance of a point run from `centre`.
fn mean_radius<T: Real>(points: &[geom_core::Point3<T>], centre: geom_core::Point3<T>) -> T {
    let mut sum = T::zero();
    for p in points {
        sum = sum + (*p - centre).norm();
    }
    sum / T::integer(points.len())
}

/// Which offset door moves a body's charts — ONE decision, read on a
/// structural property of the body before anything is written (module
/// docs on what each door solves).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OffsetDoor {
    /// Every face is a plane: [`crate::offset_planes_together`], every
    /// chart at once, each corner solved against all the moved planes.
    Planar,
    /// An axial body — every face of revolution about one axis, or a
    /// plane normal or parallel to it (a bored box and a D-shaft as
    /// much as a vessel): [`crate::offset_charts_together`], each
    /// corner solved in the meridian half-plane.
    Axial,
    /// Anything else: [`crate::offset_surfaces_together`], every chart
    /// at once, each edge the section of its two moved surfaces and each
    /// corner a root of the moved surfaces meeting it.
    General,
}

/// The door for the solids `scope` names. A door is a property of a
/// SOLID — a vessel beside a box tilted off its axis is neither
/// all-planar nor axial while each of the two is one of those — so the
/// ladder reads that solid's
/// own faces and nothing else. An UNDECIDED axis gate is not
/// `General`: it escalates typed, and the caller refuses with it
/// rather than taking the other branch (`is_axial`'s docs).
fn offset_door<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    scope: &crate::offset_together::Scope,
    band: Band,
) -> Result<OffsetDoor, ReplaceFaceError<T>> {
    let all_planar = body
        .face_views()
        .filter(|f| scope.holds_face(f.key()))
        .all(|f| matches!(f.expect_described(), geom::Surface::Plane { .. }));
    if all_planar {
        return Ok(OffsetDoor::Planar);
    }
    Ok(if crate::offset_axial::is_axial_in(body, scope, band)? {
        OffsetDoor::Axial
    } else {
        OffsetDoor::General
    })
}

/// The face a simultaneous-door refusal is about, where it names one
/// or names an entity that touches one. The door refused on its own
/// clone and left `body` as it read it, so a vertex or edge it names is
/// a record of `body`, and its links resolve.
#[track_caller]
fn offending_face<T: Real>(body: &Body<T>, error: &ReplaceFaceError<T>) -> Option<FaceKey> {
    let face_of_he = |he| Some(body.face_of_linked(he));
    match error {
        ReplaceFaceError::StaleFace { face }
        | ReplaceFaceError::BlendSupport { face, .. }
        | ReplaceFaceError::TogetherNonPlanar { face, .. }
        | ReplaceFaceError::TogetherPartialSet { face }
        | ReplaceFaceError::TogetherChartMixed { face, .. }
        | ReplaceFaceError::TogetherFaceRepeated { face }
        | ReplaceFaceError::TogetherAxialUnsupported { face, .. }
        | ReplaceFaceError::TogetherNotAxial { face, .. }
        | ReplaceFaceError::TogetherAxialMeetingLine { wall: face, .. }
        | ReplaceFaceError::NappeStraddles { face, .. }
        | ReplaceFaceError::Offset { face, .. }
        | ReplaceFaceError::Fit { face, .. }
        | ReplaceFaceError::ApproxLaneUnsupported { face, .. }
        | ReplaceFaceError::SharedSurfaceKey { face, .. }
        | ReplaceFaceError::GroupChartsDiffer { face, .. }
        | ReplaceFaceError::PendingSurface { face }
        | ReplaceFaceError::ApexWindow { face, .. }
        | ReplaceFaceError::CutNotLaid { face, .. }
        | ReplaceFaceError::ApexWindowUnknown { face }
        | ReplaceFaceError::ApexInsideFace { face }
        | ReplaceFaceError::MovedCornersPass {
            cause: crate::replace_face::PassCause::UsedUp(crate::replace_face::UsedUp { face, .. }),
            ..
        }
        | ReplaceFaceError::MovedEdgeMeetsItself { wall: face, .. }
        | ReplaceFaceError::MovedEdgeItselfUnread { wall: face, .. }
        | ReplaceFaceError::MovedEdgesMeet { face, .. }
        | ReplaceFaceError::MovedEdgesUnread { face, .. } => Some(*face),
        ReplaceFaceError::TogetherCorner { vertex, .. }
        | ReplaceFaceError::TogetherAxialCorner { vertex, .. }
        | ReplaceFaceError::CornerSection { vertex, .. }
        | ReplaceFaceError::VertexDisagreement { vertex, .. }
        | ReplaceFaceError::VertexBeyondRange { vertex } => {
            face_of_he(proven(&body.vertices, *vertex, EntityId::Vertex).emanating?)
        }
        ReplaceFaceError::TogetherEdgeDisagreement { edge, .. }
        | ReplaceFaceError::TogetherAxialEdge { edge, .. }
        | ReplaceFaceError::TogetherConicArc { edge, .. }
        | ReplaceFaceError::EdgeSection { edge, .. }
        | ReplaceFaceError::DeclaredEdgeTilted { edge }
        | ReplaceFaceError::MixedEdge { edge, .. }
        | ReplaceFaceError::ReanchorPastCarrierEnd { edge, .. }
        | ReplaceFaceError::ReanchorCollapse { edge, .. }
        | ReplaceFaceError::DeclaredLineCollapses { edge }
        | ReplaceFaceError::DeclaredLineBeyondRange { edge }
        | ReplaceFaceError::ReanchorInconclusive { edge, .. }
        | ReplaceFaceError::NurbsLaneUnsupported { edge, .. }
        | ReplaceFaceError::NeighborPoseUnroutable { edge, .. }
        | ReplaceFaceError::MovedEdgeOffRegion { edge, .. }
        | ReplaceFaceError::MovedCornersPass {
            edge,
            cause: crate::replace_face::PassCause::Seam | crate::replace_face::PassCause::Unnamed,
        }
        | ReplaceFaceError::EdgeUncovered { edge, .. }
        | ReplaceFaceError::NeighborPairUnroutable { edge, .. }
        | ReplaceFaceError::FittedBoundaryUnsupported { edge, .. }
        | ReplaceFaceError::CarrierLaneUnsupported { edge, .. }
        | ReplaceFaceError::MovedCircleCollapses { edge, .. }
        | ReplaceFaceError::MovedCircleBeyondRange { edge, .. }
        | ReplaceFaceError::IsoRow { edge, .. }
        | ReplaceFaceError::Op {
            edge: Some(edge), ..
        } => face_of_he(proven(&body.edges, *edge, EntityId::Edge).he_plus),
        ReplaceFaceError::Band { .. }
        | ReplaceFaceError::EmptyGroup
        | ReplaceFaceError::Escalated { .. }
        | ReplaceFaceError::Op { edge: None, .. }
        | ReplaceFaceError::Join { .. }
        | ReplaceFaceError::ResultNotClosed { .. } => None,
    }
}

/// Every edge on `r#loop`, in cycle order, with its stored description
/// restated naming `live` wherever it names `dead`. `r#loop` is one an Euler door just returned; its
/// walk and its edges are links, so a miss panics naming the record.
#[track_caller]
fn loop_rekeyed<T: Decide>(
    body: &Body<T>,
    r#loop: crate::entity::LoopKey,
    dead: crate::geometry::SurfaceKey,
    live: crate::geometry::SurfaceKey,
) -> Vec<(crate::entity::EdgeKey, geom_brep::EdgeDescriptionSpec<T>)> {
    // loop-discard: unaudited — no arm that asks the same question of the same pair is named
    let LoopBoundary::Cycle { first } = proven(&body.loops, r#loop, EntityId::Loop).boundary else {
        return Vec::new();
    };
    let mut descriptions = Vec::new();
    for he in body.loop_walk(first).closed("loop", first) {
        let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        let data = body.linked_edge(edge, EntityId::HalfEdge(he), "edge");
        let Some(curve) = data.certified() else {
            unreachable!(
                "{edge:?} bounds a rim face the shell op built from certified walls, and the \
                 surgery mints no null edge"
            )
        };
        descriptions.push((
            edge,
            crate::attach::rekeyed(curve.restated_description(), |k| {
                if k == dead { live } else { k }
            }),
        ));
    }
    descriptions
}

/// Moves `face` onto the shared chart `live` with `sense`, each edge of
/// its loop `r#loop` re-keyed from `dead` to `live` ([`loop_rekeyed`]):
/// a restatement of stored edges, so a span refusal is the kernel's.
pub(crate) fn rechart_rekeyed<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    (face, r#loop): (FaceKey, crate::entity::LoopKey),
    (dead, live): (crate::geometry::SurfaceKey, crate::geometry::SurfaceKey),
    sense: geom_brep::FaceSense,
    tol: Tol,
) -> Result<(), EulerOpError> {
    let descriptions = loop_rekeyed(body, r#loop, dead, live);
    body.rechart_restating(
        crate::policy_lane::KernelSite::RimRechart,
        vec![crate::attach::Rechart::shared(live, face, sense)],
        &descriptions,
        tol,
    )
    .map(drop)
}

/// **The closed-form wall-clearance gate** (module docs). Every pair of
/// non-adjacent PLANAR faces that face each other — antiparallel
/// outward normals, footprints overlapping in projection — must have at
/// least `2·thickness` of material between them, or their inward
/// offsets cross. `depth_of` is how far each goes in: `thickness`, or zero
/// for a designated face, which is no wall.
///
/// **Why planar only.** A plane's reach is unbounded, so the per-face
/// collapse margins are vacuous on exactly the faces that can collide;
/// the closed form here is what replaces them. A box-based test is
/// unusable on curved walls because a shelled tube's concentric walls
/// overlap boxes by construction, so a curved gate of that shape would
/// refuse the verb's own acceptance fixtures; [`cavity_embedded`] reads
/// the curved pairs on the moved clone instead, where [`CavityGate`]
/// says it asks (module docs).
///
/// **Conservative in the #571 direction.** Footprint overlap is tested
/// on projected bounding boxes of each face's whole boundary, arcs
/// included ([`footprint`]), GROWN by `thickness` on every side —
/// the footprint an inward offset has past a concave edge
/// ([`footprints_may_overlap`]) — and an ambiguous or escalating box
/// comparison counts as OVERLAPPING. A pair tilted off antiparallel
/// is read when its planes drift apart by at most `t` across its
/// extent, or when its normals' cosine is antiparallel to the band, and
/// its gap is then taken short by that drift. The gate may therefore
/// refuse a staircase body whose faces do not really face each other,
/// or a convex-edged pair whose offsets would have cleared; it cannot
/// miss a planar pair within either window that crosses. A pair tilted
/// further is read on the moved cavity ([`moved_walls_cross`]).
fn wall_clearance<T: Decide>(
    body: &Body<T>,
    partition: &crate::offset_together::Scope,
    depth_of: &impl Fn(FaceKey) -> T,
    thickness: T,
    band: Band,
) -> Result<(), ShellError<T>> {
    let planes = planar_faces(body, partition);
    for (i, a) in planes.iter().enumerate() {
        for b in &planes[i + 1..] {
            // **A pair of DIFFERENT solids never gates.** The gate is
            // about a WALL of one solid's material between two offsets
            // that would cross, and the shell of an assembly is each
            // piece's shell: two pieces each thicken into their own
            // material however close they stand, and where they overlap
            // their offsets overlap as the pieces already did.
            if a.solid != b.solid {
                continue;
            }
            // Facing each other. `|n_a + n_b|` is the chord between one
            // outward normal and the other's reverse, exactly `2·sin(δ/2)`
            // for a tilt `δ` off antiparallel; levered by `L`, a bound on
            // how far apart two points of the pair stand, it is how far
            // one plane drifts from the other across the pair. A pair is
            // read when that drift is within one wall, OR when the cosine
            // is antiparallel to the band — the window the gate read
            // before the lever, which is the wider one when `t/L` is
            // below `√(2ε)`. A pair outside both is read on the cavity
            // by `moved_walls_cross`.
            let lever = gate_measured(
                ShellRead::WallsExtent,
                a.reach + b.reach + (b.origin - a.origin).norm(),
                band,
            )
            .map_err(|source| ShellError::Escalated { source })?;
            let drift = (a.normal + b.normal).norm() * lever;
            let within_a_wall = !matches!(
                decide(
                    ShellRead::WallsAntiparallel,
                    Margin::of(drift - thickness),
                    band,
                ),
                Ok(Sign::Positive)
            );
            let antiparallel_cosine = || {
                matches!(
                    decide(
                        ShellRead::WallsAntiparallelCosine,
                        Margin::of(-(a.normal.dot(b.normal)) - T::one()),
                        band,
                    ),
                    Ok(Sign::Zero)
                )
            };
            if !within_a_wall && !antiparallel_cosine() {
                continue;
            }
            if face_neighbours(body, a.face).contains(&b.face) {
                continue;
            }
            if !footprints_may_overlap(a, b, thickness, band) {
                continue;
            }
            // `gap - drift` bounds the wall from below: for `q` on `b`,
            // `(q − o_a)·n_a = ±gap + (q − o_b)·(n_a + n_b)`, since
            // `(q − o_b)·n_b = 0`, and `|q − o_b| ≤ L`. Together the two
            // offsets, by `d_a` and `d_b`, close that separation by at most
            // `d_a + d_b`, so a wall of that everywhere keeps them apart. Read in either window, so a tilted pair the cosine
            // admits is not measured as parallel.
            let gap = geom::plane_offset(a.origin, a.normal, b.origin).abs();
            let needed = depth_of(a.face) + depth_of(b.face);
            match decide(
                ShellRead::WallClearance,
                Margin::of(gap - drift - needed),
                band,
            )
            .map_err(|source| ShellError::Escalated {
                source: source.erased(),
            })? {
                Sign::Positive => {}
                Sign::Zero | Sign::Negative => {
                    return Err(ShellError::WallClearance {
                        face: a.face,
                        other: b.face,
                        gap,
                        needed,
                    });
                }
            }
        }
    }
    Ok(())
}

/// **The cell-pair budget of ONE solid's cavity self-intersection
/// question** ([`cavity_embedded`]), the document door's default for its
/// whole-body question (`editor_core::clearance::DEFAULT_MAX_CELL_PAIRS`).
/// It applies per solid, so an `N`-solid operand may spend `N` times it.
/// A recorded run dial: exhausting it refuses typed and never answers.
// work-bound: cap — refuses as `ShellError::CavityUncertified`
const CAVITY_MAX_CELL_PAIRS: usize = 65_536;

/// **The cavity is embedded**: the verdict door
/// ([`crate::clearance::embedded`]) asked of the moved clone once per
/// operand solid, over that solid's faces — every one against every one
/// and itself — before the void door grafts it. A verified crossing
/// refuses [`ShellError::CavityCrosses`] with its witness, and a refusal
/// of the question [`ShellError::CavityUncertified`]; the gate never
/// passes a cavity it did not certify. It asks where [`CavityGate::at`]
/// says it does.
///
/// **A cavity that passes leaves nothing on the record.** A pass builds
/// nothing and chooses nothing, and it says more of every member than a
/// scalar that does not ask knows of its own cavity, so the two scalars'
/// records may not part at it. A cavity refused, or passed while a reading
/// of the battery is undecided, keeps the whole record: what is open there
/// is what a smaller box may settle. The door's own cell readings are on no
/// record either way (audit row F41): what it cannot decide, it refuses.
///
/// **A face is never read against another solid's.** The shell of an
/// assembly is each piece's shell (`shell(p ⊔ q)` is
/// `shell(p) ⊔ shell(q)`): two pieces whose interiors overlap have
/// cavities that overlap the same way, and a cavity wall where the
/// pieces already overlapped is the operand's own overlap, not a
/// crossing the shell made.
///
/// The question takes tier 3's facts, and the cavity is not finished, so
/// tier 3's local battery is run over it here ([`crate::geometric`]). A
/// cavity the battery refuses is [`ShellError::NotValid`] with its
/// findings: the assembled body holds these faces and would not finish.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: asks the clearance verdict door of
// the moved clone; the bound is the door's own and reads no bracket
fn cavity_embedded<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    cavity: &Body<T>,
    scope: &mut crate::offset_together::Scope,
    solids: &[SolidKey],
    tol: Tol,
    band: Band,
) -> Result<(), ShellError<T>> {
    match CavityGate::at::<T>() {
        CavityGate::Asks => {}
        CavityGate::WaitsOnTheEngineRows => return Ok(()),
    }
    passing_leaves_nothing(|| cavity_read(cavity, scope, solids, tol, band))
}

/// `ask`'s answer, whose record goes where it passes with nothing undecided,
/// and stays whole where it refuses, or passes over a reading left open
/// ([`cavity_embedded`] says why).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, spliced: the run goes whole to the step round it, which keeps it where a reading is open"
)]
fn passing_leaves_nothing<E>(ask: impl FnOnce() -> Result<(), E>) -> Result<(), E> {
    let (read, _) = geom_core::k_stats::step(
        "a cavity that passes builds nothing and chooses nothing",
        || {
            let asked = geom_core::k_stats::sealed(ask);
            let open = !asked.recorded().escalations.is_empty();
            (asked.splice(), open)
        },
        |(read, open)| read.is_ok() && !open,
    );
    read
}

/// [`cavity_embedded`]'s question, asked: tier 3's battery over the cavity,
/// and the door once per solid.
// bounds: at-rest — 2026-09-02, the certified at-rest validator: cavity_embedded's body, at its bound
fn cavity_read<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    cavity: &Body<T>,
    scope: &mut crate::offset_together::Scope,
    solids: &[SolidKey],
    tol: Tol,
    band: Band,
) -> Result<(), ShellError<T>> {
    use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let geometric = crate::geometric(cavity, tol).map_err(|findings| ShellError::NotValid {
        findings: crate::NotFinished::new(findings),
    })?;
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: CAVITY_MAX_CELL_PAIRS,
    };
    for &solid in solids {
        scope.re_scope(cavity, &[solid]);
        match embedded(&geometric, scope.faces_in_scope(), band, budgets).verdict {
            Embedding::Embedded => {}
            Embedding::Crosses(crossing) => {
                let (face, other) = crossing.faces();
                return Err(ShellError::CavityCrosses {
                    face,
                    other,
                    crossing,
                });
            }
            Embedding::Refused(refusal) => {
                return Err(ShellError::CavityUncertified { refusal });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod passing_rows {
    use super::{ShellRead, passing_leaves_nothing};
    use geom_core::k_stats::{Bracket, decide};
    use geom_core::{Band, Interval, Margin, Tol};

    /// What a question that answers `passes`, after a reading decided and one
    /// that is undecided where `open`, leaves on the record: how many
    /// verdicts and how many escalations.
    fn left(passes: bool, open: bool) -> (usize, usize) {
        let band = Band::linear(Tol::witness()).unwrap();
        let read = |lo, hi| {
            let margin = Margin::of(Interval::from_bounds(lo, hi));
            decide(ShellRead::Thickness, margin, band).is_ok()
        };
        let bracket = Bracket::open();
        let answer = passing_leaves_nothing(|| {
            assert!(read(1.0, 1.0));
            assert_eq!(open, !read(if open { -1.0 } else { 1.0 }, 1.0));
            if passes { Ok(()) } else { Err(()) }
        });
        assert_eq!(answer.is_ok(), passes);
        let recorded = bracket.finish();
        (recorded.verdicts.len(), recorded.escalations.len())
    }

    /// A pass with nothing undecided leaves nothing. A refusal leaves what it
    /// read, and so does a pass over a reading left open, which is what a
    /// smaller box may settle: red where a pass drops its escalation, and
    /// the leaf then certifies over a reading that nothing decided.
    #[test]
    fn a_pass_leaves_nothing_unless_a_reading_is_open() {
        assert_eq!(left(true, false), (0, 0));
        assert_eq!(left(true, true), (1, 1));
        assert_eq!(left(false, false), (2, 0));
        assert_eq!(left(false, true), (1, 1));
    }
}

/// **Whether the shell asks its cavity the verdict door at a scalar.**
///
/// The door answers at every scalar with certification rights, but the
/// shell asks it only where the clearance measure answers
/// ([`crate::AtRestPolicy::clearance_lane`]: `Interval` and `Sym` over
/// it). At `f64`, `Probe` and `Sym<f64>` the engine cannot yet certify
/// 32 valid shells the suite builds (spheres, domes and tori out of
/// pairs, departure-floor refusals), so asking there would refuse them.
/// The switch waits on those engine rows:
/// `work/embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`.
enum CavityGate {
    /// The cavity is asked.
    Asks,
    /// The cavity is not asked, and a curved crossing shells silently
    /// wrong (module docs).
    WaitsOnTheEngineRows,
}

impl CavityGate {
    fn at<T: Decide + crate::props::AtRestPolicy>() -> Self {
        match T::clearance_lane() {
            Some(_) => Self::Asks,
            None => Self::WaitsOnTheEngineRows,
        }
    }
}

/// One planar face reduced to what the clearance gate reads: its
/// OUTWARD normal, a point on it, an in-plane frame, the projected
/// footprint of its boundary in that frame, and how far that footprint
/// reaches from the point.
struct PlanarFace<T: Real> {
    face: FaceKey,
    /// The solid the face belongs to: the gate is a claim about ONE
    /// solid's material, so a pair that straddles two is not a wall.
    solid: SolidKey,
    origin: geom_core::Point3<T>,
    normal: geom_core::Vec3<T>,
    u_ref: geom_core::Vec3<T>,
    v_ref: geom_core::Vec3<T>,
    box_u: (T, T),
    box_v: (T, T),
    /// The farthest corner of the footprint box from `origin`. Poison
    /// when a boundary term was, so the gate escalates on it rather
    /// than folding it away.
    reach: T,
}

/// Every planar face of `body`, with its outward normal and projected
/// footprint. Every face is read off the arena, so its records are
/// links and a miss panics naming one.
#[track_caller]
fn planar_faces<T: Decide>(
    body: &Body<T>,
    partition: &crate::offset_together::Scope,
) -> Vec<PlanarFace<T>> {
    let mut out = Vec::new();
    for view in body.face_views() {
        let face = view.key();
        let geom::Surface::Plane {
            frame: carrier_frame,
        } = view.expect_described()
        else {
            continue;
        };
        let (origin, normal, u_ref) = (
            carrier_frame.origin(),
            carrier_frame.axis(),
            carrier_frame.u_ref(),
        );
        let normal = plane_outward_normal(view.record(), normal).vec();
        let frame = InPlane {
            origin,
            u: u_ref,
            v: normal.cross(u_ref),
            n: normal,
        };
        let Some((box_u, box_v)) = footprint(body, face, &frame) else {
            continue;
        };
        let far = |(lo, hi): (T, T)| lo.abs().max(hi.abs());
        out.push(PlanarFace {
            face,
            solid: partition.solid_of(face).unwrap_or_else(|| {
                unreachable!(
                    "{face:?} is in no solid's walk: the partition walks every solid, and on a \
                     tier-1-valid body every face is in a shell a solid owns"
                )
            }),
            origin,
            normal,
            u_ref: frame.u,
            v_ref: frame.v,
            box_u,
            box_v,
            reach: (far(box_u).powi(2) + far(box_v).powi(2)).sqrt(),
        });
    }
    out
}

/// A plane's frame: `origin`, the in-plane `u` and `v`, and the normal
/// `n`, all three unit and orthogonal.
struct InPlane<T: Real> {
    origin: geom_core::Point3<T>,
    u: geom_core::Vec3<T>,
    v: geom_core::Vec3<T>,
    n: geom_core::Vec3<T>,
}

impl<T: Real> InPlane<T> {
    fn point(&self, p: geom_core::Point3<T>) -> geom_core::Point3<T> {
        let w = p - self.origin;
        geom_core::Point3::new(w.dot(self.u), w.dot(self.v), w.dot(self.n))
    }
}

/// **`face`'s footprint in `frame`**: the `(u, v)` box holding its
/// whole boundary — every vertex, and every edge's arc on its carrier
/// ([`edge_box_in`]). The vertices alone are not enough: an arc bowing
/// out of the vertex hull carries region past it, and an extruded
/// disc's cap has its two vertices on one diameter. A poisoned term
/// poisons all four ends. `None` for a face with no boundary member to
/// fold.
#[track_caller]
fn footprint<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    frame: &InPlane<T>,
) -> Option<((T, T), (T, T))> {
    let mut points = Vec::new();
    for member in body.proven_face(face).boundary() {
        let at = frame.point(body.member_point(&member));
        points.push((at.x, at.y));
        if let crate::live::BoundaryMember::Edge { edge, .. } = member {
            points.extend(edge_box_in(body, edge, frame));
        }
    }
    let poison = points
        .iter()
        .flat_map(|&(u, v)| [u, v])
        .find(|x| x.is_poison());
    if let Some(p) = poison {
        return Some(((p, p), (p, p)));
    }
    let (&(u0, v0), rest) = points.split_first()?;
    Some(
        rest.iter()
            .fold(((u0, u0), (v0, v0)), |((ulo, uhi), (vlo, vhi)), &(u, v)| {
                ((ulo.min(u), uhi.max(u)), (vlo.min(v), vhi.max(v)))
            }),
    )
}

/// The `(u, v)` box of `frame` holding `edge`: its cover's box in the
/// frame's rows (`boolean::crate::cover::edge_cover_linked`), about the frame's
/// origin. Nothing for null scaffolding, a zero-length chord its vertex
/// holds. Both corners are poison, and so the footprint, where the edge
/// has no cover: its spline net carries poison, a datum or a computed
/// point of its carrier is not finite, or an end vertex is not a finite
/// point. A certified spline's net has a point by construction, which
/// the cover asserts.
fn edge_box_in<T: Decide>(
    body: &Body<T>,
    edge: crate::live::EdgeView<'_, T>,
    frame: &InPlane<T>,
) -> Vec<(T, T)> {
    use crate::cover::EdgeUncovered;
    // cover-reader: refuses — each edge's cover box in the face's plane builds the wall-clearance footprint: a bigger footprint sends a clearing pair to the wall reading, which refuses
    match crate::cover::edge_cover_linked(body, edge) {
        Ok(cover) => cover_box_in(&cover, frame).to_vec(),
        Err(EdgeUncovered::Scaffold) => Vec::new(),
        Err(EdgeUncovered::Carrier(_) | EdgeUncovered::Ends) => {
            let poison = geom_core::poison::<T>();
            vec![(poison, poison); 2]
        }
    }
}

/// The `(u, v)` box of `frame` holding `cover`: its range along each
/// in-plane row, from the frame's origin.
fn cover_box_in<T: Decide>(cover: &geom::cover::Cover<T>, frame: &InPlane<T>) -> [(T, T); 2] {
    let (ulo, uhi) = cover.range_along(frame.origin, frame.u);
    let (vlo, vhi) = cover.range_along(frame.origin, frame.v);
    [(ulo, vlo), (uhi, vhi)]
}

/// Do the two footprints overlap when both are projected into `a`'s
/// in-plane frame, once each has been GROWN by `grow` on every side?
/// `true` on any ambiguity — the conservative answer.
///
/// **Why the growth.** The gate reads the OPERAND's faces, but what
/// collides is their inward offsets, and an inward offset extends past
/// every CONCAVE edge of its face by the offset distance (the two moved
/// planes meet further out) while it retracts by that much at a convex
/// one. Two faces whose operand footprints are disjoint by less than
/// `2t` therefore have offsets whose footprints overlap, and a gate
/// that compared the operand's boxes would miss exactly the pair whose
/// walls cross — an S-bend's two risers, two box voids offset
/// diagonally (every edge of a void is concave from the material's
/// side). Growing each box by `t` reads the offset's footprint at a
/// concave edge exactly and over-reads it at a convex one, which is
/// the #571 direction: it may refuse a pair that would have cleared,
/// never pass one that crosses.
fn footprints_may_overlap<T: Decide>(
    a: &PlanarFace<T>,
    b: &PlanarFace<T>,
    grow: T,
    band: Band,
) -> bool {
    let grown = |(lo, hi): (T, T)| (lo - grow, hi + grow);
    // `b`'s box is expressed in `b`'s own frame; re-express its corners
    // in `a`'s. The two planes are parallel, so this is a 2-D rigid
    // change of basis and the box is re-hulled from the four corners.
    let mut re_u: Option<(T, T)> = None;
    let mut re_v: Option<(T, T)> = None;
    for (u, v) in [
        (b.box_u.0, b.box_v.0),
        (b.box_u.0, b.box_v.1),
        (b.box_u.1, b.box_v.0),
        (b.box_u.1, b.box_v.1),
    ] {
        let p = b.origin + b.u_ref * u + b.v_ref * v;
        let w = p - a.origin;
        let (pu, pv) = (w.dot(a.u_ref), w.dot(a.v_ref));
        re_u = Some(match re_u {
            None => (pu, pu),
            Some((lo, hi)) => (lo.min(pu), hi.max(pu)),
        });
        re_v = Some(match re_v {
            None => (pv, pv),
            Some((lo, hi)) => (lo.min(pv), hi.max(pv)),
        });
    }
    let (Some(re_u), Some(re_v)) = (re_u, re_v) else {
        return true;
    };
    // Disjoint iff definitely separated on either axis.
    let separated = |(alo, ahi): (T, T), (blo, bhi): (T, T)| {
        matches!(
            decide(ShellRead::FootprintSeparation, Margin::of(blo - ahi), band),
            Ok(Sign::Positive)
        ) || matches!(
            decide(ShellRead::FootprintSeparation, Margin::of(alo - bhi), band),
            Ok(Sign::Positive)
        )
    };
    !(separated(grown(a.box_u), grown(re_u)) || separated(grown(a.box_v), grown(re_v)))
}

/// **The tilted read: two moved walls of one solid that meet at an
/// angle must not cross.** [`wall_clearance`] reads a pair that faces
/// squarely, on the operand, as a gap against `2t`. A pair at an angle
/// has no single gap: its planes meet, and whether the walls cross is
/// whether the two MOVED faces overlap. So this read runs on the cavity
/// the offset doors built, where every face already is its own inward
/// offset, bounded by the corners those doors solved — the eroded
/// footprint a concave edge extends and a convex one trims, exactly.
///
/// For every pair of planar faces of one solid whose planes are
/// transversal (they diverge across the pair by more than the band),
/// both faces are cut by `L`, the line the two planes share, and the
/// two sets of `L` they cover are compared. Two planar regions in
/// transversal planes meet only on `L`, and a face whose boundary does not
/// cross itself covers just its cut of `L`. Every offset door has read that
/// no two edges of a flat face it moved cross, and none of them itself
/// ([`crate::edges_apart`]). So the pair is
/// clear exactly when those sets meet only where the two faces are joined:
/// along a moved common edge, which lies on `L` and which both faces hold,
/// or at a shared vertex. So the overlap of the two sets, less every moved
/// common edge and every shared vertex (widened to twice the escalation
/// width), is the margin: Positive refuses [`ShellError::OffsetsCross`],
/// and so does Zero, a touch away from where the faces are joined. A pair
/// parallel to the band is not read: facing, it is [`wall_clearance`]'s;
/// facing the same way, its moved planes stay parallel and cannot cross.
///
/// Each set is the face's region cut by `L`, by crossing parity over
/// its boundary. Every boundary vertex is put on one side of `L` by a
/// decide, so an edge ending on `L` is counted once; the face is read
/// twice, Zero counted with the positive side and then with the
/// negative, and the two cuts united, so a vertex or an edge on `L` is
/// part of the set whichever side the face lies on, and swapping the
/// pair reads the same. A line edge crosses at its ends' sides. A circle
/// or ellipse edge is split where its side of `L` is extreme and each
/// monotone piece crosses at its own root, so a conic is cut exactly.
/// A spiric or spline edge is refined on its own carrier
/// ([`ArcPiece`]): each piece crosses at its chord's ends' sides, and a
/// piece whose ball reaches `L` adds the ball's cut, since the region
/// between an arc and its chord lies in that ball. Pieces that reach
/// `L` are halved until their ball is zero to the band or
/// [`ARC_SPLIT_BUDGET`] is spent, so the set read holds the true one.
/// While the budget lasts it exceeds it by a few bands; past it, by as
/// much as the leftover pieces' balls reach, which costs refusals,
/// never a miss.
///
/// **A corner on `L` counts once, at its own place, by its two edges
/// together.** The corner has one side, Zero's, and each of its edges
/// crosses there exactly when it leaves to the other. So where the two
/// leave to opposite sides one of them crosses, and `L` goes into the face
/// or out of it. Where they leave to one side, neither crosses in the
/// reading that gives Zero that side and both do in the other: `L` touches
/// the face at the corner alone, or it runs on through a face whose corner
/// only dips to it. A corner is on `L` by the planes it is on, so every
/// edge there names the corner's own height as the place.
///
/// An arc comes to a corner on `L` at an angle `θ`, and stays within the
/// band of `L` for the band's width times `cot θ`, which may reach far past
/// any width that a joint is given. It is not asked how near it is, but
/// whether it meets `L` again ([`ArcPiece::sure_height`]): a piece that
/// does not adds its crossing at the corner and nothing else. An arc along
/// `L` at the corner is never shown to leave, and its pieces are read by
/// their balls, in band or refused.
///
/// The corner's place is known to `ε`, so the arc may truly meet `L` up to
/// `ε·cot θ` from it, and that much of `L` may be counted with the wrong
/// side. No joint covers it, and none has to: over that stretch the arc
/// itself is within `ε` of `L`, so the face either holds `L` there no
/// deeper than `ε` from its own edge or misses it by no more. Moving the
/// edge by the `ε` its corner is known to makes the reading exact, and an
/// overlap that shallow is a touch at the joint and not a crossing.
///
/// Crossings are ordered by decided comparisons, a pair
/// the band cannot order is a tie; the overlap is then computed in `T`
/// and decided, and an undecided vertex side or overlap escalates
/// rather than clearing.
///
/// A pair that crosses by inverting its common edge refuses at the
/// offset door's interval-forward check before this read runs (module
/// docs, on where the loud cases refuse); what this read adds on an
/// adjacent pair is a crossing away from that edge.
///
/// On [`shell_open`] a designated face stays where it is and the walls run
/// up to it, so the walls read here are the result's.
fn moved_walls_cross<T: Decide>(
    cavity: &Body<T>,
    partition: &crate::offset_together::Scope,
    thickness: T,
    band: Band,
) -> Result<(), ShellError<T>> {
    let walls = moved_walls(cavity, partition);
    for (i, a) in walls.iter().enumerate() {
        for b in &walls[i + 1..] {
            if a.solid != b.solid || boxes_apart(a, b, band) {
                continue;
            }
            if let Some(overlap) =
                walls_cross(a, b, band).map_err(|source| ShellError::Escalated { source })?
            {
                return Err(ShellError::OffsetsCross {
                    face: a.face,
                    other: b.face,
                    overlap,
                    thickness,
                });
            }
        }
    }
    Ok(())
}

/// **One pair of [`moved_walls_cross`]**: how far the two moved walls
/// overlap along the line their planes share, away from every moved
/// edge they share, or `None` when they clear, are parallel to the
/// band, or meet only where they are joined.
pub(crate) fn walls_cross<T: Decide>(
    a: &MovedWall<T>,
    b: &MovedWall<T>,
    band: Band,
) -> Result<Option<T>, Indeterminate> {
    let cross = a.normal.cross(b.normal);
    let lever = gate_measured(
        ShellRead::MovedWallsExtent,
        (a.hi - a.lo).norm() + (b.hi - b.lo).norm() + (b.lo - a.lo).norm(),
        band,
    )?;
    match decide(
        ShellRead::MovedWallsTransversal,
        Margin::of(cross.norm() * lever),
        band,
    )
    .map_err(geom_core::decision::Escalation::erased)?
    {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => return Ok(None),
    }
    // The point of `L` nearest `a`'s box centre, so every side
    // and position below is a short difference.
    let d = UnitVec3::along(cross);
    let k = a.normal.dot(b.normal);
    let q = a.lo.mid(a.hi);
    let r_a = a.normal.dot(a.origin - q);
    let r_b = b.normal.dot(b.origin - q);
    let det = cross.norm_squared();
    let p0 = q + a.normal * ((r_a - k * r_b) / det) + b.normal * ((r_b - k * r_a) / det);
    let line = geom::Line { origin: p0, dir: d };
    let on_a = a.cut(line, band)?;
    let on_b = b.cut(line, band)?;
    let along = |p: geom_core::Point3<T>| line.height(p);
    // Where the two faces are joined: every moved common edge, which
    // lies on `L`, and every shared vertex, widened to twice the
    // escalation width either side. Two joined faces come arbitrarily
    // close at the vertex they share, so a margin inside the band there
    // is the joint, not a sliver; at twice the width, a piece left
    // beside it is decided rather than borderline.
    let w = band.escalate_width().times(geom_core::lit!(2.0)).at::<T>();
    let joined: Vec<(T, T)> = a
        .edges
        .iter()
        .filter(|e| b.edges.iter().any(|f| f.edge == e.edge))
        .map(|e| {
            let (s, t) = (along(e.start.1), along(e.end.1));
            (s.min(t), s.max(t))
        })
        .chain(
            a.edges
                .iter()
                .filter(|e| b.vertices.contains(&e.start.0))
                .map(|e| {
                    let s = along(e.start.1);
                    (s - w, s + w)
                }),
        )
        .collect();
    // Each pair's overlap less every joint: what is left is where the two
    // walls meet away from where they are joined. Read lazily, pair by
    // pair, so a pair after the answer is not read.
    let pieces = on_a
        .iter()
        .flat_map(|&a| on_b.iter().map(move |&b| (a, b)))
        .flat_map(|((a_lo, a_hi), (b_lo, b_hi))| {
            let mut rest = vec![(a_lo.max(b_lo), a_hi.min(b_hi))];
            for &(e_lo, e_hi) in &joined {
                let mut kept = Vec::new();
                for (lo, hi) in rest {
                    for piece in [(lo, hi.min(e_lo)), (lo.max(e_hi), hi)] {
                        if !matches!(
                            decide(
                                ShellRead::MovedWallsBesideJoint,
                                Margin::of(piece.1 - piece.0),
                                band
                            ),
                            Ok(Sign::Negative)
                        ) {
                            kept.push(piece);
                        }
                    }
                }
                rest = kept;
            }
            rest
        });
    // A ladder over the pieces ([`climb`], [`Answering::Any`]: a theorem,
    // any piece the walls cross along is a crossing, and its overlap only
    // names it): Positive is a crossing; Zero, a touch away from every
    // joint, is a contact and refuses too. A piece read in band refuses
    // only where no other piece crosses.
    // any-climb: pin — a_piece_crossing_answers_past_a_piece_in_band
    climb(Answering::Any, pieces, |(lo, hi)| {
        let overlap = hi - lo;
        Rung::decide(
            ShellRead::MovedWallsOverlap,
            Margin::of(overlap),
            band,
            |d| (d.sign != Sign::Negative).then(|| overlap.max(T::zero())),
        )
    })
    .into_reading()
}

/// One moved planar face as [`moved_walls_cross`] reads it: its plane,
/// its boundary edges, its vertices and the box holding its boundary.
pub struct MovedWall<T: Real> {
    pub(crate) face: FaceKey,
    pub(crate) solid: SolidKey,
    origin: geom_core::Point3<T>,
    normal: geom_core::Vec3<T>,
    /// Every boundary edge as its two ends and its carrier: a line, a
    /// conic cut at its roots, or any other arc, cut on its own carrier.
    edges: Vec<BoundaryEdge<T>>,
    vertices: Vec<VertexKey>,
    lo: geom_core::Point3<T>,
    hi: geom_core::Point3<T>,
}

struct BoundaryEdge<T: Real> {
    edge: EdgeKey,
    start: (VertexKey, geom_core::Point3<T>),
    end: (VertexKey, geom_core::Point3<T>),
    curve: EdgeArc<T>,
}

/// What an edge's carrier is, as [`MovedWall::cut`] reads it.
enum EdgeArc<T: Real> {
    Line,
    /// A circle or an ellipse, the edge's carrier, read as its conic
    /// ([`geom::Curve3::conic`]), over `from..to` (`from < to`), with the
    /// vertex at each end.
    Conic {
        carrier: geom::Curve3<T>,
        from: (T, VertexKey),
        to: (T, VertexKey),
    },
    /// A spiric or spline arc, run from the start vertex's carrier end.
    Arc(ArcPiece<T>),
}

/// **A spiric or spline arc as [`MovedWall::cut`] refines it.** Each
/// piece is its carrier over a parameter window, run the way the face's
/// half-edge runs: the window's first end is the start vertex's
/// parameter, so it is the carrier's `(t₀, t₁)` reversed on a minus
/// half-edge. A piece holds its arc, and so the region between the arc
/// and its chord, in a ball about the window's midpoint point, radius a
/// bound on the carrier's speed times the window's half-width. It also
/// lies in its cover's ball ([`geom::cover::Cover::ball`], a spline's
/// control net's, a spiric's period's), which is the smaller for a
/// strongly rational or tightly knotted net, so a piece is read in the
/// smaller of the two. A piece splits at its window's midpoint into two
/// that do the same.
#[derive(Clone)]
struct ArcPiece<T: Real> {
    carrier: geom::Curve3<T>,
    /// The carrier's speed bound over the window, metres per unit of its
    /// parameter: over the spans a spline's window meets, so a piece is
    /// not read as wide as a fast stretch elsewhere on the arc would make
    /// it.
    speed: geom_core::SupSpeed<T>,
    /// For a spline, its speed bounds by knot span, which every halving
    /// reads its own from.
    spans: Option<std::sync::Arc<geom::SpeedsBySpan<T>>>,
    /// For a spline, the ball holding its whole control net.
    hull: Option<(geom_core::Point3<T>, T)>,
    /// From the start vertex's parameter to the end vertex's.
    window: (T, T),
}

impl<T: Decide> ArcPiece<T> {
    /// The piece that is `carrier` over `(t0, t1)`, read at `speed` and
    /// inside `hull` when there is one, run forward along a plus
    /// half-edge and backward along a minus one.
    fn along(
        carrier: &geom::Curve3<T>,
        speed: geom_core::SupSpeed<T>,
        hull: Option<(geom_core::Point3<T>, T)>,
        (t0, t1): (T, T),
        plus: bool,
    ) -> Self {
        Self {
            carrier: carrier.clone(),
            speed,
            spans: match carrier {
                geom::Curve3::Nurbs(net) => Some(std::sync::Arc::new(net.speeds_by_span())),
                _ => None,
            },
            hull,
            window: if plus { (t0, t1) } else { (t1, t0) },
        }
    }

    /// The ball holding this piece's arc.
    fn ball(&self) -> (geom_core::Point3<T>, T) {
        let (t0, t1) = self.window;
        let centre = self.carrier.mid_point(t0, t1);
        let radius = geom_core::bisect::reach(self.speed, (t0, t1));
        let Some((hull_centre, hull_radius)) = self.hull else {
            return (centre, radius);
        };
        // Both balls hold the arc; either choice is sound, so this is a
        // selection, not a decision. Centre and radius are picked by the
        // one selection, so a scalar that cannot order the radii hulls
        // both centres and both radii, which holds either ball.
        let pick = |a: T, b: T| (hull_radius - radius).select_le_zero(a, b);
        (
            geom_core::Point3::new(
                pick(hull_centre.x, centre.x),
                pick(hull_centre.y, centre.y),
                pick(hull_centre.z, centre.z),
            ),
            pick(hull_radius, radius),
        )
    }

    /// **How far off its corner's line this piece is sure to be at its other
    /// end**, `m` being the unit direction off that line in the face's plane.
    /// Where it is positive, the piece meets the line at the corner and
    /// nowhere else.
    ///
    /// With `u` the parameter's distance from the corner and `A` a bound on
    /// `|C″|` over the piece, the height off the line through the corner is
    /// within `½·A·u²` of `u·|C′·m|`, `C′` read at the corner. The difference
    /// `u·|C′·m| − ½·A·u²` is concave in `u` and zero at the corner, so where
    /// it is positive at the piece's other end it is positive all the way.
    /// `A` is infinite over a crease, where `C′` may jump, and nothing is
    /// sure there.
    fn sure_height(&self, m: geom_core::Vec3<T>, at_start: bool) -> T {
        let (t0, t1) = self.window;
        let width = (t1 - t0).abs();
        let at_start = at_start != (rvm() == 16);
        let slope = self.carrier.deriv(if at_start { t0 } else { t1 }).dot(m);
        let slope = match rvm() {
            3 => slope * T::from_f64(2.0),
            15 => T::from_f64(1e9),
            20 => self.carrier.deriv(if at_start { t0 } else { t1 }).norm(),
            _ => slope,
        };
        let halfm = match rvm() {
            4 => 0.0,
            5 => 0.25,
            6 => 1.0,
            _ => 0.5,
        };
        if rvm() == 2 {
            return (slope
                - T::from_f64(0.5)
                    * geom::carrier_speed::accel_hi_over(
                        &self.carrier,
                        geom_brep::curve_face::ascending((t0, t1)),
                    )
                    * width)
                * width;
        }
        let bend = geom::carrier_speed::accel_hi_over(
            &self.carrier,
            geom_brep::curve_face::ascending((t0, t1)),
        );
        (slope.abs() - T::from_f64(halfm) * bend * width)
            * if rvm() == 18 { T::one() } else { width }
    }

    /// The two halves of this piece and the carrier point between them, each
    /// half at the speed bound over its own window.
    fn split(&self) -> (Self, geom_core::Point3<T>, Self) {
        let (t0, t1) = self.window;
        let mid = geom::mid_param(t0, t1);
        let half = |window: (T, T)| Self {
            speed: match &self.spans {
                _ if rvm() == 21 => self.speed,
                Some(spans) => spans
                    .over(window)
                    .map_or(self.speed, geom_core::SupSpeed::new),
                None => geom::carrier_speed::speed_sup_between(&self.carrier, window.0, window.1),
            },
            window,
            ..self.clone()
        };
        (half((t0, mid)), self.carrier.eval(mid), half((mid, t1)))
    }
}

/// How a piece of an arc is read clear of the line that cuts its wall.
#[derive(Clone, Copy)]
enum PieceWay {
    /// It leaves its corner on the line for good, the corner at its start or
    /// at its end ([`ArcPiece::sure_height`]).
    Leaves(bool),
    /// Its ball misses the line.
    Misses,
}

/// Where a point of a wall's boundary stands against the line that cuts it.
#[derive(Clone, Copy)]
struct Stand {
    /// The side it counts with, a point on the line with the side its reading
    /// gives Zero.
    up: bool,
    /// It is a corner, and is on the line.
    on_line: bool,
    /// It is decided off the line.
    clear: bool,
}

impl<T: Decide> MovedWall<T> {
    /// The intervals of the line `L` (its `dir` unit, in this face's
    /// plane) the face covers, as `(lo, hi)` in heights along `L`
    /// ([`geom::Line::height`], its parameter where `dir` is unit; module
    /// docs of [`moved_walls_cross`] for the reading): the union of the
    /// two readings that count a point on `L` with one side and with the
    /// other. Each reading holds the boundary stretches on `L` of a face
    /// lying on the other side, so the union holds them whichever side
    /// the face lies on, and swapping the pair (which turns `L.dir`, and
    /// so both sides, around) reads the same.
    fn cut(&self, line: geom::Line<T>, band: Band) -> Result<Vec<(T, T)>, Indeterminate> {
        let mut out = self.cut_counting(line, band, true)?;
        out.extend(self.cut_counting(line, band, false)?);
        Ok(out)
    }

    /// [`Self::cut`] with a point on `L` (a Zero side) counted with the
    /// positive side when `zero_up`, else with the negative one.
    fn cut_counting(
        &self,
        line: geom::Line<T>,
        band: Band,
        zero_up: bool,
    ) -> Result<Vec<(T, T)>, Indeterminate> {
        let up = |sign: Sign| match sign {
            Sign::Positive => true,
            Sign::Zero => zero_up,
            Sign::Negative => false,
        };
        let m = self.normal.cross(line.dir.get());
        let mut sides: Vec<(VertexKey, Stand)> = Vec::new();
        // A vertex is decided once, so every edge meeting it reads the
        // same side, and an undecided vertex escalates. A point inside an
        // arc is a sample of the refinement's own choosing: one the band
        // cannot place goes with Zero's side, and the pieces either side
        // of it reach `L`, so their balls' cut covers whatever crossing
        // the choice moved.
        let mut side_of = |(v, p): (Option<VertexKey>, geom_core::Point3<T>)| {
            if let Some(&(_, s)) = sides.iter().find(|(w, _)| Some(*w) == v) {
                return Ok(s);
            }
            let read = decide(
                ShellRead::MovedWallSide,
                Margin::of((p - line.origin).dot(m)),
                band,
            );
            let Some(v) = v else {
                return Ok(Stand {
                    up: read.as_ref().map_or(zero_up, |&sign| up(sign)),
                    on_line: false,
                    clear: matches!(read, Ok(Sign::Positive | Sign::Negative)),
                });
            };
            let sign = read.map_err(geom_core::decision::Escalation::erased)?;
            let s = Stand {
                up: up(sign),
                on_line: sign == Sign::Zero && rvm() != 11,
                clear: sign != Sign::Zero,
            };
            sides.push((v, s));
            Ok::<Stand, Indeterminate>(s)
        };
        // Where a stretch of boundary between two points crosses `L`, if
        // its ends are on two sides: at the corner, where one end is a
        // corner on `L`, and at `root` otherwise. Every edge at a corner so
        // names the one place for it.
        let crossing = |(a, p): (Stand, geom_core::Point3<T>),
                        (b, q): (Stand, geom_core::Point3<T>),
                        root: &dyn Fn() -> T| {
            (a.up != b.up).then(|| {
                if rvm() == 7 {
                    root()
                } else if rvm() == 8 && (a.on_line || b.on_line) {
                    if a.on_line {
                        line.height(q)
                    } else {
                        line.height(p)
                    }
                } else {
                    match (a.on_line, b.on_line) {
                        (true, _) => line.height(p),
                        (_, true) => line.height(q),
                        _ => root(),
                    }
                }
            })
        };
        let chord = |p: geom_core::Point3<T>, q: geom_core::Point3<T>| {
            let (sp, sq) = ((p - line.origin).dot(m), (q - line.origin).dot(m));
            line.height(p + (q - p) * (sp / (sp - sq)))
        };
        let key = |(v, p): (VertexKey, geom_core::Point3<T>)| (Some(v), p);
        let mut crossings: Vec<T> = Vec::new();
        let mut out = Vec::new();
        for edge in &self.edges {
            if let EdgeArc::Conic {
                ref carrier,
                from,
                to,
            } = edge.curve
            {
                let Some(conic) = carrier.conic() else {
                    unreachable!("a conic edge's carrier is a circle or an ellipse")
                };
                // The side of `L` along the conic is its height along
                // `m`, a first harmonic monotone between its extremes at
                // its crest `φ` and `φ + π`: split there, and each piece
                // crosses once exactly when its two ends' sides differ, at
                // the root of its own half-turn.
                let height = conic.height_along(line.origin, m);
                let phi = height.crest();
                // The extreme nearer `L` read through the belly, to its
                // own digits, so a crossing near it keeps its half-chord's;
                // met with the height's own reach as `geom-brep`'s
                // `nearer_by_belly` meets it, and for its reason.
                let (lo, hi) = height.extremes();
                let crest_nearer = hi.abs() - lo.abs();
                let reach =
                    T::meet_readings(conic.belly_along(line.origin, m), || hi.min(T::zero() - lo));
                let [falling, rising] = height.roots_from(
                    T::zero(),
                    (
                        crest_nearer.select_le_zero(lo, T::zero() - reach),
                        crest_nearer.select_le_zero(reach, hi),
                    ),
                );
                let at = |theta: T| conic.point_at(theta);
                let mut ends: Vec<(T, Stand)> =
                    vec![(from.0, side_of((Some(from.1), at(from.0)))?)];
                // Parameters are compared as arc lengths on the larger
                // semi-axis, so a split at an end within the band is
                // the end itself.
                let r = conic.speed_hi();
                let before = |x: T, y: T| {
                    matches!(
                        decide(ShellRead::WallArcSplit, Margin::of((y - x) * r), band),
                        Ok(Sign::Positive)
                    )
                };
                let mut split = geom_core::period::Period::new(T::pi()).at_or_above(phi, from.0);
                while before(split, to.0) {
                    if before(from.0, split) {
                        let p = at(split);
                        let sign = decide(
                            ShellRead::MovedWallSide,
                            Margin::of((p - line.origin).dot(m)),
                            band,
                        )
                        .map_err(geom_core::decision::Escalation::erased)?;
                        ends.push((
                            split,
                            Stand {
                                up: up(sign),
                                on_line: false,
                                clear: sign != Sign::Zero,
                            },
                        ));
                    }
                    split = split + T::pi();
                }
                ends.push((to.0, side_of((Some(to.1), at(to.0)))?));
                for pair in ends.windows(2) {
                    let ((lo, s_lo), (hi, s_hi)) = (pair[0], pair[1]);
                    // A piece in the half-turn after `φ` holds the falling
                    // root, one in the half-turn before it the rising one.
                    let root = || {
                        let half = geom_core::period::Period::angle()
                            .run_from(phi, geom::mid_param(lo, hi));
                        line.height(at((half - T::pi()).select_le_zero(falling, rising)))
                    };
                    crossings.extend(crossing((s_lo, at(lo)), (s_hi, at(hi)), &root));
                }
                continue;
            }
            if let EdgeArc::Arc(ref arc) = edge.curve {
                // Refined breadth first, so a budget spent near one
                // crossing leaves no other coarser than its neighbours.
                // A piece is clear of `L` where its ball misses it, and is
                // then on one side with its chord. It is clear too where it
                // leaves a corner on `L` for good and its other end is
                // decided off `L`: it meets `L` at that corner alone,
                // whatever its angle, where halving towards the corner would
                // never end. Any other splits until its ball is zero to the
                // band, or the budget or the parameter runs out, and then
                // adds the ball's cut to the set. Either way the piece's
                // chord crosses at its ends' sides.
                let mut work = std::collections::VecDeque::from([(
                    arc.clone(),
                    key(edge.start),
                    key(edge.end),
                )]);
                let mut splits = 0;
                while let Some((piece, a, b)) = work.pop_front() {
                    let (s_a, s_b) = (side_of(a)?, side_of(b)?);
                    let corner = match (s_a, s_b) {
                        _ if rvm() == 17 => None,
                        (Stand { on_line: true, .. }, Stand { on_line: false, .. })
                            if rvm() == 14 =>
                        {
                            Some(true)
                        }
                        (Stand { on_line: false, .. }, Stand { on_line: true, .. })
                            if rvm() == 14 =>
                        {
                            Some(false)
                        }
                        (Stand { on_line: true, .. }, Stand { clear: true, .. }) => Some(true),
                        (Stand { clear: true, .. }, Stand { on_line: true, .. }) => Some(false),
                        _ => None,
                    };
                    let (c, rho) = piece.ball();
                    // The offset off `L` as its own distance, not
                    // `|w|² − along²`, which cancels to noise when a small
                    // ball sits close.
                    let (along, perp) = line.height_and_distance(c);
                    let ways = corner.map(PieceWay::Leaves).into_iter();
                    let clear = geom_core::k_stats::read_in_turn(
                        ShellRead::WallPieceClear,
                        ways.chain([PieceWay::Misses]),
                        |way| {
                            let (read, margin) = match way {
                                PieceWay::Leaves(at_start) => {
                                    (ShellRead::WallArcLeaves, piece.sure_height(m, at_start))
                                }
                                PieceWay::Misses if rvm() == 19 => {
                                    (ShellRead::WallBallMisses, T::one())
                                }
                                PieceWay::Misses => (ShellRead::WallBallMisses, perp - rho),
                            };
                            let ending = match decide(read, Margin::of(margin), band) {
                                Ok(Sign::Positive) => return Ok(Ok(Sign::Positive)),
                                Ok(_) => geom_core::k_stats::AttemptEnd::Unread,
                                Err(undecided) => undecided.into(),
                            };
                            Ok::<_, core::convert::Infallible>(Err(geom_core::k_stats::Ended {
                                ending,
                                report: (),
                            }))
                        },
                    );
                    // One left undecided only grows the set.
                    if !matches!(clear, Ok(Ok(_))) {
                        let half = ((rho - perp) * (rho + perp)).max(T::zero()).sqrt();
                        // Split until the radius is decided Zero, an in-band
                        // one still split: the pieces left where the arc
                        // meets `L` reach past that place by up to twice
                        // their radius, and what is left of that beyond a
                        // joint's widening, twice the escalation width
                        // ([`walls_cross`]), must be decided negative.
                        let wide = !matches!(
                            decide(ShellRead::WallBallRadius, Margin::of(rho), band),
                            Ok(Sign::Zero)
                        );
                        let wide = match rvm() {
                            9 => false,
                            10 => matches!(
                                decide(ShellRead::WallBallRadius, Margin::of(rho), band),
                                Ok(Sign::Positive)
                            ),
                            _ => wide,
                        };
                        if wide && splits < ARC_SPLIT_BUDGET {
                            let (left, mid, right) = piece.split();
                            splits += 1;
                            work.push_back((left, a, (None, mid)));
                            work.push_back((right, (None, mid), b));
                            continue;
                        }
                        out.push((along - half, along + half));
                    }
                    crossings.extend(crossing((s_a, a.1), (s_b, b.1), &|| chord(a.1, b.1)));
                }
                continue;
            }
            let (p, q) = (edge.start.1, edge.end.1);
            let (s_p, s_q) = (side_of(key(edge.start))?, side_of(key(edge.end))?);
            crossings.extend(crossing((s_p, p), (s_q, q), &|| chord(p, q)));
        }
        // Ordered by decided comparisons, a selection rather than a
        // `sort_by`: each pass takes the least of what is left through the
        // decided argmin, free of ties and in-band readings
        // ([`FreeOf::Band`]). Two crossings the band cannot order keep
        // their walk order, which moves an end by less than the band; a
        // poisoned reading stops the count ([`Undecided::of`]).
        for i in 0..crossings.len() {
            let cmp = |&a: &usize, &b: &usize| {
                decide(
                    ShellRead::MovedWallOrder,
                    Margin::of(crossings[a] - crossings[b]),
                    band,
                )
                .map_err(|e| Undecided::of(e.erased()))
            };
            let least = argmin_decided(i..crossings.len(), cmp, FreeOf::Band)
                .map_err(|unpicked| {
                    unpicked.refusal(
                        || unreachable!("free of ties and in-band readings, an argmin picks"),
                        || unreachable!("one height's difference ranks in no cycle"),
                    )
                })?
                .unwrap_or_else(|| unreachable!("a pass over a non-empty rest has a candidate"));
            crossings.swap(i, least);
        }
        // Parity over closed loops: every vertex has one side, so each
        // loop crosses `L` an even number of times.
        out.extend(crossings.chunks_exact(2).map(|pair| (pair[0], pair[1])));
        Ok(out)
    }
}

/// Every planar face of `body`, read for [`walls_cross`]: a shell's moved
/// cavity, or a drafted part, whose faces have not all moved.
#[track_caller]
pub(crate) fn moved_walls<T: Decide>(
    body: &Body<T>,
    partition: &crate::offset_together::Scope,
) -> Vec<MovedWall<T>> {
    let mut out = Vec::new();
    for view in body.face_views() {
        let face = view.key();
        let geom::Surface::Plane { frame, .. } = view.expect_described() else {
            continue;
        };
        let (origin, normal) = (frame.origin(), frame.axis());
        let (origin, normal) = (origin, normal);
        let mut edges = Vec::new();
        let mut vertices = Vec::new();
        let mut points = Vec::new();
        for (_, cycle) in view.cycles() {
            let ends: Vec<(VertexKey, geom_core::Point3<T>)> = cycle
                .iter()
                .map(|&he| {
                    let h = proven(&body.half_edges, he, EntityId::HalfEdge);
                    let at = body.linked_vertex_point(h.start, EntityId::HalfEdge(he), "start");
                    (h.start, at)
                })
                .collect();
            for (i, &he) in cycle.iter().enumerate() {
                let h = proven(&body.half_edges, he, EntityId::HalfEdge);
                let edge = body.linked_edge(h.edge, EntityId::HalfEdge(he), "edge");
                let (start, end) = (ends[i], ends[(i + 1) % ends.len()]);
                let certified = edge.certified();
                // The edge's cover (`boolean::crate::cover::edge_cover_linked`):
                // `None` for null scaffolding, a chord the wall's own
                // vertices below hold.
                // cover-reader: prunes — each wall's box from its edges' covers: walls whose boxes are apart are never read for a crossing; a bigger box costs that reading and lengthens its lever
                let cover = match crate::cover::edge_cover_linked(body, edge) {
                    Err(crate::cover::EdgeUncovered::Scaffold) => None,
                    other => Some(other),
                };
                let curve = match certified {
                    None => EdgeArc::Line,
                    Some(curve) => {
                        // The carrier's parameter runs with the edge's
                        // plus half.
                        let (t0, t1) = curve.params();
                        let (v0, v1) = if edge.record().he_plus == he {
                            (start.0, end.0)
                        } else {
                            (end.0, start.0)
                        };
                        match *curve.carrier() {
                            geom::Curve3::Line(_) => EdgeArc::Line,
                            geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_) => EdgeArc::Conic {
                                carrier: curve.carrier().clone(),
                                from: (t0, v0),
                                to: (t1, v1),
                            },
                            geom::Curve3::Spiric { .. }
                            | geom::Curve3::Nurbs(_)
                            | geom::Curve3::Periodic(_) => EdgeArc::Arc(ArcPiece::along(
                                curve.carrier(),
                                geom::carrier_speed::speed_sup(curve.carrier()),
                                cover
                                    .as_ref()
                                    .and_then(|c| c.as_ref().ok())
                                    .map(geom::cover::Cover::ball),
                                (t0, t1),
                                edge.record().he_plus == he,
                            )),
                        }
                    }
                };
                if let Some(cover) = &cover {
                    // An edge with no cover (its spline net carries poison,
                    // a datum or a computed point of its carrier is not
                    // finite, or an end vertex is not a finite point)
                    // poisons the wall's box, which then overlaps every
                    // other wall.
                    let (lo, hi) = cover.as_ref().map_or_else(
                        |_| {
                            let poison = geom_core::poison::<T>();
                            let p = geom_core::Point3::new(poison, poison, poison);
                            (p, p)
                        },
                        |c| c.box_in(&geom::cover::BoxAxes::World),
                    );
                    points.extend([lo, hi]);
                }
                points.push(start.1);
                if !vertices.contains(&start.0) {
                    vertices.push(start.0);
                }
                edges.push(BoundaryEdge {
                    edge: h.edge,
                    start,
                    end,
                    curve,
                });
            }
        }
        let Some((&first, rest)) = points.split_first() else {
            continue;
        };
        let (lo, hi) = rest.iter().fold((first, first), |(lo, hi), p| {
            (
                geom_core::Point3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z)),
                geom_core::Point3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z)),
            )
        });
        out.push(MovedWall {
            face,
            solid: partition.solid_of(face).unwrap_or_else(|| {
                unreachable!(
                    "{face:?} is in no solid's walk: the body is a clone of the operand, so \
                     the operand's partition walks every face of it"
                )
            }),
            origin,
            normal,
            edges,
            vertices,
            lo,
            hi,
        });
    }
    out
}

/// How many times [`MovedWall::cut`] may halve one arc edge for one
/// line. A transversal crossing reaches the band in about fifty
/// levels of a few pieces each; an arc lying along the line would halve
/// without end, and its pieces past the budget are read as their balls.
// work-bound: cap — the pieces left are read as their balls, whose wider cut can only refuse a shell or a draft as crossing
const ARC_SPLIT_BUDGET: usize = 1024;

/// Are the two walls' boxes definitely apart on some axis? `false` on
/// any ambiguity, which reads the pair.
pub(crate) fn boxes_apart<T: Decide>(a: &MovedWall<T>, b: &MovedWall<T>, band: Band) -> bool {
    let apart = |gap: T| {
        matches!(
            decide(
                ShellRead::MovedWallsApart,
                Margin::of(gap).zero_as_read(),
                band
            ),
            Ok(Sign::Positive)
        )
    };
    apart(b.lo.x - a.hi.x)
        || apart(a.lo.x - b.hi.x)
        || apart(b.lo.y - a.hi.y)
        || apart(a.lo.y - b.hi.y)
        || apart(b.lo.z - a.hi.z)
        || apart(a.lo.z - b.hi.z)
}

/// The signed distance that moves `face` INTO the material: the
/// chart normal points out of the solid on a positively-sensed face and
/// into it on a reversed one, so the caller's thickness magnitude never
/// has to know which is which. `face` is one of the operand's charts,
/// read out of its walk.
#[track_caller]
fn inward<T: Real>(body: &Body<T>, face: FaceKey, thickness: T) -> T {
    if (proven(&body.faces, face, EntityId::Face).sense).same_sense() {
        -thickness
    } else {
        thickness
    }
}

/// The designation gates: every named face resolves, is named once,
/// takes its solid's whole group on its chart (`solid_charts`, each
/// solid's own), and leaves its shell with a nonempty, connected
/// remainder.
fn check_designation<T: Decide>(
    body: &Body<T>,
    solid_charts: &[(SolidKey, ChartGroups)],
    open_faces: &[FaceKey],
) -> Result<(), ShellError<T>> {
    for (i, face) in open_faces.iter().enumerate() {
        if body.get_face(*face).is_none() {
            return Err(ShellError::OpenFaceStale { face: *face });
        }
        if open_faces[..i].contains(face) {
            return Err(ShellError::OpenFaceRepeated { face: *face });
        }
    }
    if open_faces.is_empty() {
        return Ok(());
    }
    // The offset doors move a solid's wearers of a chart as ONE (the group
    // door's own contract), so a chart cannot stay for one face and go in
    // for another.
    for &face in open_faces {
        let key = proven(&body.faces, face, EntityId::Face).surface;
        let group = solid_charts
            .iter()
            .map(|(_, charts)| charts.of(key))
            .find(|group| group.contains(&face))
            .unwrap_or_else(|| {
                unreachable!(
                    "{face:?} is in no solid's chart groups: the groups are read off every \
                     solid's walk, and on a tier-1-valid body every face is in a shell a \
                     solid owns"
                )
            });
        if let Some(&other) = group.iter().find(|f| !open_faces.contains(f)) {
            return Err(ShellError::OpenFaceChartPartial { face, other });
        }
    }
    let claims = crate::glue::LoopClaims::of(body);
    for (shell, data) in body.shells() {
        let remaining: Vec<FaceKey> = data
            .faces
            .iter()
            .copied()
            .filter(|f| !open_faces.contains(f))
            .collect();
        if remaining.is_empty() {
            return Err(ShellError::OpenFacesExhaustShell { shell });
        }
        let components = count_components(body, &claims, shell, &data.faces, &remaining);
        if components != 1 {
            return Err(ShellError::OpenFacesDisconnect { shell, components });
        }
    }
    Ok(())
}

/// How many components `remaining`, the faces of `shell`'s list that
/// are not open, fall into under the glue relation
/// ([`crate::glue::face_set_glue`]). A hop into an open face is not
/// followed; a hop out of the shell, or a torn record, panics naming it.
#[track_caller]
fn count_components<T: Decide>(
    body: &Body<T>,
    claims: &crate::glue::LoopClaims,
    shell: ShellKey,
    listed: &[FaceKey],
    remaining: &[FaceKey],
) -> usize {
    let glue = crate::glue::face_set_glue(body, claims, remaining, EntityId::Shell(shell));
    for hop in &glue.leaving {
        assert!(
            listed.contains(&hop.to),
            "shell {shell:?}'s face {:?} reaches {:?} across {:?}, which the shell does not \
             list: on a tier-1-valid body an edge's two faces share a shell and a face's \
             shell lists it",
            hop.from,
            hop.to,
            hop.member
        );
    }
    glue.count
}

/// The faces `face` shares an edge with, for a face a shell's record
/// lists: every hop is a link, so a miss panics naming the record.
#[track_caller]
fn face_neighbours<T: Decide>(body: &Body<T>, face: FaceKey) -> Vec<FaceKey> {
    let mut out = Vec::new();
    for he in body.proven_face(face).half_edges() {
        let mate = body.proven_mate(he, crate::live::link(EntityId::Face(face), "cycle"));
        let parent = body.face_of_linked(mate.mate);
        if parent != face && !out.contains(&parent) {
            out.push(parent);
        }
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::test_support::finished;

    /// The run's tolerance, for the test files mounted below.
    fn run_tol() -> geom_core::Tol {
        geom_core::Tol::witness()
    }

    #[allow(clippy::panic)]
    mod footprint_fuzz;
    #[allow(clippy::panic)]
    mod speed_fuzz;

    /// **The closing postcondition goes red in each of its three
    /// directions** (`record_rooted`). Its inputs are the operand, the
    /// result and a record with public fields, so each row hands it a
    /// record no construction writes: a key of a second body stands for
    /// one this call minted, which the operand does not carry.
    #[cfg(debug_assertions)]
    mod record_rooted {
        use super::super::{Body, EdgeKey, ShellNaming, ShellRetired, record_rooted};

        fn prism() -> Body<f64> {
            crate::test_support::prism::<f64>(
                &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
                1.0,
                geom_core::Tol::witness(),
            )
            .body
        }

        fn an_edge(body: &Body<f64>) -> EdgeKey {
            body.edges().next().expect("a prism has edges").0
        }

        /// A retirement of a key the operand never carried and no row
        /// mints: BLEND unit 8's defect, on the shell.
        #[test]
        #[should_panic(
            expected = "is retired, and neither the operand carries it nor a row mints it"
        )]
        fn a_retirement_no_row_mints_is_red() {
            let operand = Body::<f64>::new();
            let naming = ShellNaming {
                dead: ShellRetired {
                    edges: vec![an_edge(&prism())],
                    ..ShellRetired::default()
                },
                ..ShellNaming::default()
            };
            record_rooted(&operand, &operand, &naming);
        }

        /// A row whose source half is a key the operand never carried.
        #[test]
        #[should_panic(expected = "is a row's source half, and the operand does not carry it")]
        fn a_row_rooted_at_a_minted_key_is_red() {
            let operand = Body::<f64>::new();
            let minted = an_edge(&prism());
            let naming = ShellNaming {
                inner_edges: vec![(minted, crate::EdgeOrigin::Edge(minted))],
                ..ShellNaming::default()
            };
            record_rooted(&operand, &operand, &naming);
        }

        /// A retirement that is a row's result half, rooted both ways,
        /// and still live in the result: the case `emit_shell`'s guard
        /// passes, since it consults the retired set only for a key no
        /// row mints.
        #[test]
        #[should_panic(expected = "is retired, and the result still carries it")]
        fn a_retired_key_the_result_still_carries_is_red() {
            let operand = prism();
            let result = operand.clone();
            let kept = an_edge(&operand);
            let naming = ShellNaming {
                inner_edges: vec![(kept, crate::EdgeOrigin::Edge(kept))],
                dead: ShellRetired {
                    edges: vec![kept],
                    ..ShellRetired::default()
                },
                ..ShellNaming::default()
            };
            record_rooted(&operand, &result, &naming);
        }
    }

    /// **The wall wrapper words the curvature-headroom meter in the
    /// meter's own idiom**: the zero arm is "not shown below", never
    /// "within tolerance", and both arms print the reach and the margin
    /// as `Readable` numbers, ending in the meter's ending under the
    /// wall's lever.
    #[test]
    fn the_wall_wrapper_states_the_headroom_reach_and_margin() {
        use geom_brep::offset_meters::MeterError;
        use geom_brep::recourse::{Classified, Reading, Refused};
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let render = |verdict: Refused| {
            let meter = MeterError::CurvatureHeadroom {
                reach: 1e-3,
                kappa: (-1e3, 0.0),
                verdict,
            };
            let ending = meter.ending_with_lever(THINNER_WALL, Reading::Build);
            let error = ReplaceFaceError::<f64>::Fit {
                face: FaceKey::default(),
                error: geom_brep::OffsetFitError::Meter(meter),
            };
            (
                core::fmt::from_fn(|f| AsShelled(&error, Some(Reading::Build.into())).write(f))
                    .to_string(),
                ending,
            )
        };
        let (zero, ending) = render(Refused::Zero(Classified {
            margin: geom_core::MarginDiag::value(5e-10),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
        }));
        assert_eq!(
            zero,
            format!(
                "a wall this thick is not shown below the face's radius of curvature on the \
                 wall's side, 0.001 m (margin 5e-10 m), so its offset may fold. {ending}"
            )
        );
        let (negative, ending) = render(Refused::Negative {
            margin: geom_core::MarginDiag::value(-1e-4),
        });
        assert_eq!(
            negative,
            format!(
                "a wall this thick passes the face's radius of curvature on the wall's side, \
                 0.001 m (margin -0.0001 m), so its offset folds over itself. {ending}"
            )
        );
    }

    /// **A cut just inside a disc's crest keeps its half-chord's digits**
    /// ([`MovedWall::cut`]'s conic arm): a whole circle of radius `r` about
    /// a centre off the origin, its seam stored along `(0.6, 0.8, 0)`, cut
    /// by the line `δ` inside its crest, `δ` a power of two so the line's
    /// offset is exact. The oracle is the stored circle's half-chord: its
    /// radius is `r·|u|`, so half² is `r²·(|u|² − 1) + δ·(2r − δ)`, the
    /// first term read exactly ([`Expansion::dot`](geom_core::exact::Expansion::dot)).
    /// The ends stand within the evaluator's own rounding, `1e-15·(r + 10)`.
    /// Red where the roots are read from the extremes as `c₀ ± A`
    /// (`ConicPoly::roots`), which reads the frame as square and the crest
    /// `r·(|u| − 1)` low: its half-chord misses by `5e-13` m at `r = 100`,
    /// `δ = 2⁻¹⁰`, and by `2e-9` m at `r = 1000`, `δ = 2⁻²⁴`.
    #[test]
    fn a_cut_beside_a_discs_crest_keeps_its_half_chord() {
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let key = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        for r in [1e2, 1e3] {
            let c = Point3::new(-3.25, 7.5 - r, 0.0);
            let frame = geom::Frame::new(c, z, Vec3::new(0.6, 0.8, 0.0));
            let carrier =
                geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(r)));
            let east = (key(1), carrier.eval(0.0));
            let u = carrier.conic().expect("a circle").plane_basis().0;
            let disc = MovedWall {
                face: FaceKey::default(),
                solid: SolidKey::default(),
                origin: c,
                normal: z,
                edges: vec![BoundaryEdge {
                    edge: EdgeKey::default(),
                    start: east,
                    end: east,
                    curve: EdgeArc::Conic {
                        carrier,
                        from: (0.0, east.0),
                        to: (core::f64::consts::TAU, east.0),
                    },
                }],
                vertices: Vec::new(),
                lo: c,
                hi: c,
            };
            for k in [10, 16, 20, 24] {
                let delta = (-f64::from(k)).exp2();
                // The stored circle's radius is `r·|u|`: half² is
                // `r²·(|u|² − 1) + δ·(2r − δ)`, the first term exact.
                let unit_less_one = {
                    let mut e = geom_core::exact::Expansion::dot([u.x, u.y, u.z], [u.x, u.y, u.z]);
                    e.add(-1.0);
                    e.estimate()
                };
                let half = (r * r * unit_less_one + delta * (2.0 * r - delta)).sqrt();
                let got = disc
                    .cut(
                        geom::Line {
                            origin: Point3::new(c.x, 7.5 - delta, 0.0),
                            dir: geom::stated_direction(x),
                        },
                        band,
                    )
                    .unwrap();
                let off = got
                    .iter()
                    .map(|&(lo, hi)| (lo + half).abs().max((hi - half).abs()))
                    .fold(0.0_f64, f64::max);
                assert!(
                    off <= 1e-15 * (r + 10.0),
                    "r {r:e}, δ {delta:e}: the cut's ends stand {off:e} off ±{half:e}"
                );
            }
        }
    }

    /// **The tilted read cuts a conic at its roots.** A face's cut of a
    /// line is read edge by edge; a circle or ellipse edge is split at
    /// its side's extremes and each piece crosses at its own root. A
    /// unit disc cut by `y = 0.6` covers `[−0.8, 0.8]`; a half disc
    /// (the arc over `θ ∈ [0, π]` and its diameter back) cut by
    /// `x = 0.3` covers from the diameter to the arc, `[0, √0.91]`, and
    /// the same line run the other way covers `[−√0.91, 0]`; an ellipse
    /// of semi-axes `2` and `1` cut by `x = 1` covers `±√0.75`; and a
    /// line clear of the disc covers nothing.
    #[test]
    fn the_tilted_cut_reads_a_conic_at_its_roots() {
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let key = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let pi = core::f64::consts::PI;
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let wall = |edges| MovedWall {
            face: FaceKey::default(),
            solid: SolidKey::default(),
            origin: o,
            normal: z,
            edges,
            vertices: Vec::new(),
            lo: o,
            hi: o,
        };
        let frame = geom::Frame::new(o, z, x);
        let conic = |carrier, from, to| EdgeArc::Conic { carrier, from, to };
        let circle = |radius| {
            geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(radius)))
        };
        let close = |got: Vec<(f64, f64)>, want: &[(f64, f64)], what: &str| match want {
            [] => assert!(got.is_empty(), "{what}: got {got:?}"),
            [one] => covers_exactly(&got, *one, 1e-12, what),
            _ => unreachable!("each case covers one interval or none"),
        };

        let east = (key(1), Point3::new(1.0, 0.0, 0.0));
        let disc = wall(vec![BoundaryEdge {
            edge: EdgeKey::default(),
            start: east,
            end: east,
            curve: conic(circle(1.0), (0.0, east.0), (2.0 * pi, east.0)),
        }]);
        close(
            disc.cut(
                geom::Line {
                    origin: Point3::new(0.0, 0.6, 0.0),
                    dir: geom::stated_direction(x),
                },
                band,
            )
            .unwrap(),
            &[(-0.8, 0.8)],
            "the disc at y = 0.6",
        );
        close(
            disc.cut(
                geom::Line {
                    origin: Point3::new(0.0, 1.5, 0.0),
                    dir: geom::stated_direction(x),
                },
                band,
            )
            .unwrap(),
            &[],
            "the disc at y = 1.5",
        );

        let west = (key(2), Point3::new(-1.0, 0.0, 0.0));
        let half = wall(vec![
            BoundaryEdge {
                edge: EdgeKey::default(),
                start: east,
                end: west,
                curve: conic(circle(1.0), (0.0, east.0), (pi, west.0)),
            },
            BoundaryEdge {
                edge: EdgeKey::default(),
                start: west,
                end: east,
                curve: EdgeArc::Line,
            },
        ]);
        let top = 0.91_f64.sqrt();
        close(
            half.cut(
                geom::Line {
                    origin: Point3::new(0.3, 0.0, 0.0),
                    dir: geom::stated_direction(y),
                },
                band,
            )
            .unwrap(),
            &[(0.0, top)],
            "the half disc at x = 0.3",
        );
        close(
            half.cut(
                geom::Line {
                    origin: Point3::new(0.3, 0.0, 0.0),
                    dir: geom::stated_direction(-y),
                },
                band,
            )
            .unwrap(),
            &[(-top, 0.0)],
            "the half disc at x = 0.3, run down",
        );

        let tip = (key(3), Point3::new(2.0, 0.0, 0.0));
        let ellipse = wall(vec![BoundaryEdge {
            edge: EdgeKey::default(),
            start: tip,
            end: tip,
            curve: conic(
                geom::Curve3::Ellipse(geom::Ellipse::new(
                    frame,
                    geom_core::Size::fixture(2.0),
                    geom_core::Size::fixture(1.0),
                )),
                (0.0, tip.0),
                (2.0 * pi, tip.0),
            ),
        }]);
        let h = 0.75_f64.sqrt();
        close(
            ellipse
                .cut(
                    geom::Line {
                        origin: Point3::new(1.0, 0.0, 0.0),
                        dir: geom::stated_direction(y),
                    },
                    band,
                )
                .unwrap(),
            &[(-h, h)],
            "the ellipse at x = 1",
        );
    }

    /// **A piece the walls cross along answers past a piece read in
    /// band** ([`walls_cross`] climbs the pieces under `Any`, QML T2; PR
    /// 6675's review wrote and verified it, red on base). `a`'s two
    /// spans on the axis are `[0, 1]` and `[2, 3]`; `b`'s overlap them in
    /// a piece a mid-band width long (in band) and in a piece `0.8` long
    /// (a crossing), in both orders, since the cut order is not
    /// ascending. The sliver alone reads in band.
    #[test]
    fn a_piece_crossing_answers_past_a_piece_in_band() {
        let band = Band::linear(Tol::witness()).unwrap();
        let m = 0.5 * (band.zero() + band.escalate());
        let v = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let e = |n: u64| -> EdgeKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let ring = |k: u64, pts: [(f64, f64); 8]| -> Vec<(VertexKey, (f64, f64), EdgeKey)> {
            pts.iter()
                .enumerate()
                .map(|(i, &p)| (v(k + i as u64), p, e(k + i as u64)))
                .collect()
        };
        let a = ring(
            1,
            [
                (0.0, -1.0),
                (1.0, -1.0),
                (1.0, 1.0),
                (2.0, 1.0),
                (2.0, -1.0),
                (3.0, -1.0),
                (3.0, 2.0),
                (0.0, 2.0),
            ],
        );
        for (label, b) in [
            (
                "sliver late",
                ring(
                    21,
                    [
                        (-1.0, -1.0),
                        (0.8, -1.0),
                        (0.8, 1.0),
                        (3.0 - m, 1.0),
                        (3.0 - m, -1.0),
                        (3.5, -1.0),
                        (3.5, 2.0),
                        (-1.0, 2.0),
                    ],
                ),
            ),
            (
                "sliver early",
                ring(
                    41,
                    [
                        (1.0 - m, -1.0),
                        (1.5, -1.0),
                        (1.5, 1.0),
                        (2.2, 1.0),
                        (2.2, -1.0),
                        (4.0, -1.0),
                        (4.0, 2.0),
                        (1.0 - m, 2.0),
                    ],
                ),
            ),
        ] {
            let (wa, wb) = axis_walls(&a, &b);
            let got = walls_cross(&wa, &wb, band);
            assert!(
                matches!(got, Ok(Some(o)) if (o - 0.8).abs() < 1e-12),
                "{label}: {got:?}"
            );
        }
        let alone = ring(
            61,
            [
                (1.0 - m, -1.0),
                (1.5, -1.0),
                (1.5, 1.0),
                (1.6, 1.0),
                (1.6, -1.0),
                (1.7, -1.0),
                (1.7, 2.0),
                (1.0 - m, 2.0),
            ],
        );
        let (wa, wb) = axis_walls(&a, &alone);
        assert!(
            walls_cross(&wa, &wb, band).is_err(),
            "the sliver alone reads in band"
        );
    }

    /// Two hand-built moved walls in the planes `z = 0` and `y = 0`,
    /// which share the `x` axis: each polygon is given as its vertices,
    /// with the edge leaving each, in that plane's own `(x, ·)`
    /// coordinates.
    #[allow(clippy::type_complexity)]
    fn axis_walls(
        on_z: &[(VertexKey, (f64, f64), EdgeKey)],
        on_y: &[(VertexKey, (f64, f64), EdgeKey)],
    ) -> (MovedWall<f64>, MovedWall<f64>) {
        use geom_core::{Point3, Vec3};
        let wall = |normal: Vec3<f64>,
                    ring: &[(VertexKey, (f64, f64), EdgeKey)],
                    lift: fn(f64, f64) -> Point3<f64>| {
            let at = |i: usize| (ring[i].0, lift(ring[i].1.0, ring[i].1.1));
            let edges = (0..ring.len())
                .map(|i| BoundaryEdge {
                    edge: ring[i].2,
                    start: at(i),
                    end: at((i + 1) % ring.len()),
                    curve: EdgeArc::Line,
                })
                .collect();
            let points: Vec<Point3<f64>> = (0..ring.len()).map(|i| at(i).1).collect();
            let fold = |f: fn(f64, f64) -> f64| {
                points.iter().skip(1).fold(points[0], |p, q| {
                    Point3::new(f(p.x, q.x), f(p.y, q.y), f(p.z, q.z))
                })
            };
            MovedWall {
                face: FaceKey::default(),
                solid: SolidKey::default(),
                origin: Point3::new(0.0, 0.0, 0.0),
                normal,
                edges,
                vertices: ring.iter().map(|r| r.0).collect(),
                lo: fold(f64::min),
                hi: fold(f64::max),
            }
        };
        (
            wall(Vec3::new(0.0, 0.0, 1.0), on_z, |x, y| {
                Point3::new(x, y, 0.0)
            }),
            wall(Vec3::new(0.0, 1.0, 0.0), on_y, |x, z| {
                Point3::new(x, 0.0, z)
            }),
        )
    }

    /// **An adjacent pair is read less its common edge.** Two walls
    /// share the edge `[0, 1]` of the `x` axis. Each also crosses the
    /// axis away from it, the first over `[2, 3]`, the second over
    /// `[2.5, 4]`: they cross over `0.5`. Moved off to `[3.5, 4]` the
    /// second clears, and two walls meeting only along their common
    /// edge clear too, its two ends being shared vertices.
    #[test]
    fn the_tilted_read_takes_an_adjacent_pair_less_its_common_edge() {
        let band = Band::linear(Tol::witness()).unwrap();
        let v = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let e = |n: u64| -> EdgeKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let (p, q) = (v(1), v(2));
        let common = e(1);
        let u_shape = [
            (p, (0.0, 0.0), common),
            (q, (1.0, 0.0), e(2)),
            (v(3), (1.0, 1.0), e(3)),
            (v(4), (2.0, 1.0), e(4)),
            (v(5), (2.0, -0.5), e(5)),
            (v(6), (3.0, -0.5), e(6)),
            (v(7), (3.0, 2.0), e(7)),
            (v(8), (0.0, 2.0), e(8)),
        ];
        let notched = |from: f64| {
            [
                (q, (1.0, 0.0), common),
                (p, (0.0, 0.0), e(12)),
                (v(13), (0.0, -2.0), e(13)),
                (v(14), (4.0, -2.0), e(14)),
                (v(15), (4.0, 0.5), e(15)),
                (v(16), (from, 0.5), e(16)),
                (v(17), (from, -1.0), e(17)),
                (v(18), (1.0, -1.0), e(18)),
            ]
        };
        let (a, b) = axis_walls(&u_shape, &notched(2.5));
        let got = walls_cross(&a, &b, band).unwrap();
        assert!(
            got.is_some_and(|o| (o - 0.5).abs() < 1e-12),
            "the walls cross over [2.5, 3], away from their edge: got {got:?}"
        );
        let (a, b) = axis_walls(&u_shape, &notched(3.5));
        assert_eq!(
            walls_cross(&a, &b, band).unwrap(),
            None,
            "[2, 3] and [3.5, 4] clear"
        );

        let below_z = [
            (p, (0.0, 0.0), common),
            (q, (1.0, 0.0), e(22)),
            (v(23), (1.0, -2.0), e(23)),
            (v(24), (0.0, -2.0), e(24)),
        ];
        let below_y = [
            (q, (1.0, 0.0), common),
            (p, (0.0, 0.0), e(32)),
            (v(33), (0.0, -2.0), e(33)),
            (v(34), (1.0, -2.0), e(34)),
        ];
        let (a, b) = axis_walls(&below_z, &below_y);
        assert_eq!(
            walls_cross(&a, &b, band).unwrap(),
            None,
            "both cuts are the common edge [0, 1], which is taken out"
        );
    }

    /// **A touch is accepted at a shared vertex only.** Two walls share
    /// the vertex `(−1, 0, 0)` and no edge. The first covers `[−1, 0.5]`
    /// of the `x` axis; the second touches the axis at the shared vertex
    /// and covers `[0.5, 2]`. The touch at the vertex is the two walls'
    /// own corner; the touch at `0.5` is a contact, and refuses at
    /// overlap zero.
    #[test]
    fn the_tilted_read_accepts_a_touch_only_at_a_shared_vertex() {
        let band = Band::linear(Tol::witness()).unwrap();
        let v = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let e = |n: u64| -> EdgeKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let corner = v(1);
        let triangle = [
            (corner, (-1.0, 0.0), e(1)),
            (v(2), (0.5, -1.0), e(2)),
            (v(3), (0.5, 1.0), e(3)),
        ];
        let notched = |at: f64| {
            [
                (corner, (-1.0, 0.0), e(11)),
                (v(12), (at, -1.0), e(12)),
                (v(13), (at, 1.0), e(13)),
                (v(14), (2.0, 1.0), e(14)),
                (v(15), (2.0, -2.0), e(15)),
                (v(16), (-1.5, -2.0), e(16)),
            ]
        };
        let (a, b) = axis_walls(&triangle, &notched(0.5));
        assert_eq!(
            walls_cross(&a, &b, band).unwrap(),
            Some(0.0),
            "the walls touch at 0.5, away from their shared vertex"
        );
        let (a, b) = axis_walls(&triangle, &notched(0.75));
        assert_eq!(
            walls_cross(&a, &b, band).unwrap(),
            None,
            "the walls meet only at their shared vertex"
        );
    }

    /// A corner of a wall in [`corner_walls`], with the edge that leaves it: its
    /// height along `x`, its height off it, and the control point of the
    /// parabola that the edge is, or `None` for a straight one.
    type Corner = (u64, (f64, f64), Option<(f64, f64)>);

    /// Two walls in the planes `z = 0` and `y = 0`, which share the `x` axis.
    /// Two corners of one number are one vertex.
    fn corner_walls(on_z: &[Corner], on_y: &[Corner]) -> (MovedWall<f64>, MovedWall<f64>) {
        use geom_core::{Point3, Vec3};
        let vertex = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let edge = |n: u64| -> EdgeKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let wall = |normal: Vec3<f64>,
                    ring: &[Corner],
                    first: u64,
                    lift: fn((f64, f64)) -> Point3<f64>| {
            let at = |i: usize| {
                let (n, p, _) = ring[i % ring.len()];
                (vertex(n), lift(p))
            };
            let edges = (0..ring.len())
                .map(|i| {
                    let (start, end) = (at(i), at(i + 1));
                    let curve = ring[i].2.map_or(EdgeArc::Line, |by| {
                        let arc = geom::Curve3::Nurbs(std::sync::Arc::new(
                            geom::NurbsCurve3::new(
                                geom_core::spline::KnotVector::clamped(
                                    vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                                    2,
                                )
                                .unwrap(),
                                vec![start.1, lift(by), end.1],
                                vec![1.0; 3],
                            )
                            .unwrap(),
                        ));
                        EdgeArc::Arc(ArcPiece::along(
                            &arc,
                            geom::carrier_speed::speed_sup(&arc),
                            None,
                            (0.0, 1.0),
                            true,
                        ))
                    });
                    BoundaryEdge {
                        edge: edge(first + i as u64),
                        start,
                        end,
                        curve,
                    }
                })
                .collect();
            MovedWall {
                face: FaceKey::default(),
                solid: SolidKey::default(),
                origin: Point3::new(0.0, 0.0, 0.0),
                normal,
                edges,
                vertices: ring.iter().map(|c| vertex(c.0)).collect(),
                lo: Point3::new(-2.0, -2.0, -2.0),
                hi: Point3::new(2.0, 2.0, 2.0),
            }
        };
        (
            wall(Vec3::new(0.0, 0.0, 1.0), on_z, 1, |(x, y)| {
                Point3::new(x, y, 0.0)
            }),
            wall(Vec3::new(0.0, 1.0, 0.0), on_y, 101, |(x, z)| {
                Point3::new(x, 0.0, z)
            }),
        )
    }

    /// The slope that the shallow edges below leave their corner at. An edge
    /// stays within the band of the line for a thousand times its width.
    const SHALLOW: f64 = 1e-3;

    /// **A corner on the line counts once, by its two edges together, and
    /// stands at one place.** The corner is half the coincidence band off the
    /// line, on either side, and one or both of its edges are shallow, as an
    /// arc or straight.
    ///
    /// - Left to opposite sides, the line goes into the face at the corner:
    ///   the cut is `[0, 1]`, from the corner's own height. The shallow edge
    ///   meets the line up to five hundred times the band's width from it.
    /// - Left to one side, the line touches the face at the corner alone, or
    ///   runs on through a face that the corner dips into.
    ///
    /// Red where the crossing is put at the chord's root, and where a shallow
    /// arc adds the pieces that lie near the line.
    #[test]
    fn a_corner_on_the_line_counts_once_at_its_own_place() {
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let slack = 1e-3 * band.zero();
        let line = geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        };
        let cut = |ring: &[Corner]| corner_walls(ring, ring).0.cut(line, band).unwrap();
        for off in [0.5 * band.zero(), 0.0, -0.5 * band.zero()] {
            for arc in [true, false] {
                let by = arc.then_some((0.5, 0.5 * SHALLOW));
                let what = format!("corner {off:e} off, arc {arc}");
                let rise = 2.0 * SHALLOW;
                let through = [
                    (1, (0.0, off), by),
                    (2, (1.0, rise), None),
                    (3, (1.0, -1.0), None),
                ];
                covers_exactly(
                    &cut(&through),
                    (0.0, 1.0),
                    slack,
                    &format!("{what}: through"),
                );
                let touch = [
                    (1, (0.0, off), by),
                    (2, (1.0, rise), None),
                    (3, (1.0, 1.0), None),
                ];
                covers_exactly(&cut(&touch), (0.0, 0.0), slack, &format!("{what}: touch"));
                let dip = [
                    (1, (0.0, off), by),
                    (2, (1.0, rise), None),
                    (3, (1.0, -1.0), None),
                    (4, (-1.0, -1.0), None),
                    (5, (-1.0, 1.0), None),
                ];
                covers_exactly(&cut(&dip), (-1.0, 1.0), slack, &format!("{what}: dip"));
            }
        }
    }

    /// **A shallow arc at a corner is no crossing, and a face that the line
    /// goes into there is one**, at a corner that both walls have and at one
    /// that a single wall has. The other wall holds the line from the corner
    /// on, or, where the corner is not its own, from two hundred bands past
    /// it: there a shallow arc is still within the band of the line.
    #[test]
    fn a_shallow_arc_at_a_corner_is_no_crossing() {
        let band = Band::linear(Tol::witness()).unwrap();
        let arc = Some((0.5, 0.5 * SHALLOW));
        let ring = |last: f64| {
            [
                (1, (0.0, 0.0), arc),
                (2, (1.0, 2.0 * SHALLOW), None),
                (3, (1.0, last), None),
            ]
        };
        let shared = [
            (1, (0.0, 0.0), None),
            (12, (1.0, -1.0), None),
            (13, (1.0, 1.0), None),
        ];
        let from = 200.0 * band.zero();
        let own = [
            (11, (from, -1.0), None),
            (12, (1.0, -1.0), None),
            (13, (1.0, 1.0), None),
            (14, (from, 1.0), None),
        ];
        for (what, other) in [("shared", &shared[..]), ("one wall's own", &own[..])] {
            for swap in [false, true] {
                let read = |last: f64| {
                    let (a, b) = corner_walls(&ring(last), other);
                    let (a, b) = if swap { (b, a) } else { (a, b) };
                    walls_cross(&a, &b, band).unwrap()
                };
                assert_eq!(read(1.0), None, "{what}, swapped {swap}: a touch");
                let got = read(-1.0);
                assert!(
                    got.is_some_and(|o| (o - 1.0).abs() <= from + band.escalate()),
                    "{what}, swapped {swap}: into the face, got {got:?}"
                );
            }
        }
    }

    /// **What a corner's place may hide is no deeper than the band's zero.** A
    /// corner nine tenths of it under the line, and an arc that rises from
    /// there at the shallow slope: the face, above the arc, does hold the line
    /// for nine hundred times that width, nowhere deeper than the corner is
    /// under it. That is the touch at the corner, and the other wall, which
    /// holds the line from two hundred on, is clear of it.
    ///
    /// An arc that goes down from its corner at the same slope, to a hundred
    /// times the band's zero, and comes back up, holds the line to a depth that
    /// is no touch. It is refused, by the stretch that both walls hold.
    #[test]
    fn only_a_band_deep_overlap_is_a_touch_at_the_corner() {
        let band = Band::linear(Tol::witness()).unwrap();
        let zero = band.zero();
        let other = |from: f64, to: f64| {
            [
                (11, (from, -1.0), None),
                (12, (to, -1.0), None),
                (13, (to, 1.0), None),
                (14, (from, 1.0), None),
            ]
        };
        let read = |ring: &[Corner], from: f64, to: f64| {
            let (a, b) = corner_walls(ring, &other(from, to));
            walls_cross(&a, &b, band).unwrap()
        };
        let under = -0.9 * zero;
        let shallow = [
            (1, (0.0, under), Some((0.5, under + 0.5 * SHALLOW))),
            (2, (1.0, 2.0 * SHALLOW), None),
            (3, (0.0, 1.0), None),
        ];
        assert_eq!(read(&shallow, 200.0 * zero, 1.0), None, "a band deep");

        // `y = −s·x·(1 − x/back)`, deepest at `s·back/4`.
        let back = 400.0 * zero / SHALLOW;
        let top = 12.0 * SHALLOW * back;
        let deep = [
            (1, (0.0, 0.0), Some((2.0 * back, -2.0 * SHALLOW * back))),
            (2, (4.0 * back, top), None),
            (3, (0.0, top), None),
        ];
        let got = read(&deep, 0.5 * back, 4.0 * back);
        assert!(
            got.is_some_and(|o| o > band.escalate()),
            "a hundred deep, back at {back:e}: {got:?}"
        );
    }

    /// **An arc is halved until its pieces' balls are decided zero.** A piece
    /// is kept until it is decided clear, so to the escalation width off the
    /// line, and the cut of an arc that crosses at slope `m` starts within
    /// that width and one ball, over `m`, of the crossing. Balls left as wide
    /// as the band's undecided stretch start it near twice as early.
    #[test]
    fn an_arc_that_crosses_the_line_is_cut_beside_its_crossing() {
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let line = geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        };
        for by in [-0.2, -0.13, -0.07, 0.03, 0.08, 0.11, 0.17, 0.21] {
            // `y = −0.3 + (0.6 + 2·by)·x − 2·by·x²`, by its root in `[0, 1]`.
            let slope: f64 = 0.6 + 2.0 * by;
            let at = 0.6 / (slope + (slope * slope - 2.4 * by).sqrt());
            let ring = [
                (1, (0.0, -0.3), Some((0.5, by))),
                (2, (1.0, 0.3), None),
                (3, (1.0, -1.0), None),
            ];
            let cut = corner_walls(&ring, &ring).0.cut(line, band).unwrap();
            let steep = slope - 4.0 * by * at;
            let reach = (band.escalate() + band.zero()) / steep + band.zero();
            covers_exactly(&cut, (at, 1.0), reach, &format!("by {by}"));
        }
    }

    /// **An arc that comes back to the line is still read there**, and one
    /// that runs along the line at its corner is not cleared. The arc leaves
    /// the corner at a slope of one and comes down on the line again near
    /// `x = 1.05`, dipping past it to `−0.05` at its other end: the face holds
    /// the line over a stretch away from the corner, where the other wall
    /// crosses it. The tangent arc rises as `x²`, and the other wall begins
    /// where it is half a band up.
    #[test]
    fn an_arc_that_meets_the_line_again_is_read_there() {
        let band = Band::linear(Tol::witness()).unwrap();
        let back = [
            (1, (0.0, 0.0), Some((0.55, 0.55))),
            (2, (1.1, -0.05), None),
            (3, (1.1, 1.0), None),
            (4, (0.0, 1.0), None),
        ];
        let at_the_end = [
            (11, (1.075, -1.0), None),
            (12, (1.5, -1.0), None),
            (13, (1.5, 1.0), None),
            (14, (1.075, 1.0), None),
        ];
        let (a, b) = corner_walls(&back, &at_the_end);
        let got = walls_cross(&a, &b, band).unwrap();
        assert!(
            got.is_some_and(|o| (o - 0.025).abs() < 1e-6),
            "the arc comes back over the line: {got:?}"
        );
        let under_the_arc = [
            (11, (0.5, -1.0), None),
            (12, (0.6, -1.0), None),
            (13, (0.6, 1.0), None),
            (14, (0.5, 1.0), None),
        ];
        let (a, b) = corner_walls(&back, &under_the_arc);
        assert_eq!(
            walls_cross(&a, &b, band).unwrap(),
            None,
            "the face is above the arc, and the line under it"
        );
        let along = [
            (1, (0.0, 0.0), Some((0.5, 0.0))),
            (2, (1.0, 1.0), None),
            (3, (0.0, 1.0), None),
        ];
        let from = (0.5 * band.zero()).sqrt();
        let near = [
            (11, (from, -1.0), None),
            (12, (1.0, -1.0), None),
            (13, (1.0, 1.0), None),
            (14, (from, 1.0), None),
        ];
        let (a, b) = corner_walls(&along, &near);
        let got = walls_cross(&a, &b, band);
        assert!(
            !matches!(got, Ok(None)),
            "an arc along the line is not cleared: {got:?}"
        );
    }

    /// The intervals `got` cover exactly `[lo, hi]` to within `slack`:
    /// nothing outside it, and no hole in it.
    fn covers_exactly(got: &[(f64, f64)], (lo, hi): (f64, f64), slack: f64, what: &str) {
        let mut sorted = got.to_vec();
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(
            !sorted.is_empty() && (sorted[0].0 - lo).abs() <= slack,
            "{what}: starts at {lo}, got {sorted:?}"
        );
        let mut reach = sorted[0].1;
        for &(a, b) in &sorted[1..] {
            assert!(
                a <= reach + slack,
                "{what}: a hole before {a}, got {sorted:?}"
            );
            reach = reach.max(b);
        }
        assert!(
            (reach - hi).abs() <= slack,
            "{what}: ends at {hi}, got {sorted:?}"
        );
    }

    /// One arc closed by its chord, as a wall in the plane through `a`
    /// with `normal`: the carrier over `params` runs from `a` to `b`, and
    /// the face holds it along a plus half-edge, or from `b` back to `a`
    /// along a minus one.
    fn arc_and_chord(
        carrier: &geom::Curve3<f64>,
        params: (f64, f64),
        (a, b): (geom_core::Point3<f64>, geom_core::Point3<f64>),
        normal: geom_core::Vec3<f64>,
        plus: bool,
    ) -> MovedWall<f64> {
        let key = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let (a, b) = ((key(1), a), (key(2), b));
        let (start, end) = if plus { (a, b) } else { (b, a) };
        MovedWall {
            face: FaceKey::default(),
            solid: SolidKey::default(),
            origin: a.1,
            normal,
            edges: vec![
                BoundaryEdge {
                    edge: EdgeKey::default(),
                    start,
                    end,
                    curve: EdgeArc::Arc(ArcPiece::along(
                        carrier,
                        geom::carrier_speed::speed_sup(carrier),
                        carrier
                            .cover_over(geom::cover::ParamWindow::new(params.0, params.1))
                            .ok()
                            .map(|c| c.ball()),
                        params,
                        plus,
                    )),
                },
                BoundaryEdge {
                    edge: EdgeKey::default(),
                    start: end,
                    end: start,
                    curve: EdgeArc::Line,
                },
            ],
            vertices: vec![a.0, b.0],
            lo: a.1,
            hi: b.1,
        }
    }

    /// The parabola `y = 1 − x²` over `(−1, 0), (0, 2), (1, 0)` with its
    /// middle weight `w`.
    fn weighted_parabola(w: f64) -> geom::Curve3<f64> {
        use geom_core::Point3;
        geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
                    .unwrap(),
                vec![
                    Point3::new(-1.0, 0.0, 0.0),
                    Point3::new(0.0, 2.0, 0.0),
                    Point3::new(1.0, 0.0, 0.0),
                ],
                vec![1.0, w, 1.0],
            )
            .unwrap(),
        ))
    }

    /// **A rational arc's speed bound carries its weights.** The
    /// quadratic over `(0, 0), (0, 0.1), (−0.6, 1.7)` with weights
    /// `1, 4, 0.57` peaks near `23.95` per unit parameter. The bound
    /// reads `24.03`, and without its weight term only `2.33`: the
    /// steps of the weighted net are short here, and what speeds the arc
    /// up is the weights falling away.
    #[test]
    fn the_spline_speed_bound_covers_a_strongly_rational_arc() {
        use geom_core::Point3;
        let spline = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 0.1, 0.0),
                Point3::new(-0.6, 1.7, 0.0),
            ],
            vec![1.0, 4.0, 0.57],
        )
        .unwrap();
        let bound = spline.speed_upper_bound().get();
        let fastest = (0..=20_000)
            .map(|k| spline.deriv(k as f64 / 20_000.0).norm())
            .fold(0.0_f64, f64::max);
        assert!(fastest > 23.9, "the arc peaks near 23.95, got {fastest}");
        assert!(
            bound >= fastest,
            "the bound {bound} covers the fastest sample {fastest}"
        );
    }

    /// **A spline piece is read in the smaller of its two balls.** On the
    /// weight-`40` parabola the speed bound's ball over the whole window
    /// has radius about `90`, while the cover's ball has radius at most
    /// the control net's `√2`: the piece, and so the wall's box, is read
    /// in the latter.
    #[test]
    fn a_rational_spline_piece_is_read_in_its_control_ball() {
        let carrier = weighted_parabola(40.0);
        let geom::Curve3::Nurbs(spline) = &carrier else {
            unreachable!("built a spline")
        };
        let speed = spline.speed_upper_bound();
        let hull = carrier
            .cover_over(geom::cover::ParamWindow::new(0.0, 1.0))
            .ok()
            .map(|c| c.ball());
        let piece = ArcPiece::along(&carrier, speed, hull, (0.0, 1.0), true);
        let (centre, radius) = piece.ball();
        assert!(
            speed.get() * 0.5 > 50.0,
            "the speed ball is wide, radius {}",
            speed.get() * 0.5
        );
        // The cover's ball is the meet's: no wider than the control net's
        // `√2` about `(0, 1)`, and narrower where the window's pieces'
        // box is (`geom::cover::Cover::ball`).
        assert!(
            radius <= 2.0_f64.sqrt() + 1e-12 && centre.x.abs() < 1e-12,
            "the piece is read in its cover's ball, at most the control ball's √2, got \
             {centre:?}, {radius}"
        );
        for k in 0..=2_000 {
            let p = carrier.eval(f64::from(k) / 2_000.0);
            assert!(
                (p - centre).norm() <= radius + 1e-12,
                "the piece's point {p:?} lies outside its ball about {centre:?}, radius {radius}"
            );
        }
    }

    /// **A contact on `L` is read whichever side the face lies on, and
    /// in either order.** In the plane `z = 0`, a triangle touching the
    /// `x` axis at its corner `(0.5, 0)`, on the side `y > 0` and on
    /// `y < 0`, against a rectangle in `y = 0` crossing the axis over
    /// `[0, 1]`: a touch away from any shared vertex, so overlap zero,
    /// refused, in both orders. And a rectangle in `z = 0` whose edge
    /// lies half the coincidence band past the axis, against one in
    /// `y = 0` over `[0, 2]`: the two meet along the whole stretch,
    /// overlap `2`, refused in both orders and on both sides.
    #[test]
    fn a_contact_on_the_line_is_read_from_either_side_in_either_order() {
        let band = Band::linear(Tol::witness()).unwrap();
        let v = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let e = |n: u64| -> EdgeKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let ring = |base: u64, pts: &[(f64, f64)]| -> Vec<(VertexKey, (f64, f64), EdgeKey)> {
            pts.iter()
                .enumerate()
                .map(|(i, &p)| (v(base + i as u64), p, e(base + i as u64)))
                .collect()
        };
        let both_orders = |on_z: &[(VertexKey, (f64, f64), EdgeKey)],
                           on_y: &[(VertexKey, (f64, f64), EdgeKey)],
                           want: f64,
                           what: &str| {
            let (a, b) = axis_walls(on_z, on_y);
            for (first, second, order) in [(&a, &b, "a, b"), (&b, &a, "b, a")] {
                let got = walls_cross(first, second, band).unwrap();
                assert!(
                    got.is_some_and(|o| (o - want).abs() < 1e-12),
                    "{what}, order {order}: overlap {want}, got {got:?}"
                );
            }
        };
        let narrow = ring(20, &[(0.0, -1.0), (1.0, -1.0), (1.0, 1.0), (0.0, 1.0)]);
        let wide = ring(20, &[(0.0, -1.0), (2.0, -1.0), (2.0, 1.0), (0.0, 1.0)]);
        for sign in [1.0, -1.0] {
            let tip = ring(10, &[(0.5, 0.0), (1.0, sign), (0.0, sign)]);
            both_orders(
                &tip,
                &narrow,
                0.0,
                &format!("a corner touching from y {sign:+}"),
            );
            let past = -sign * 0.5 * band.zero();
            let slab = ring(10, &[(0.0, past), (2.0, past), (2.0, sign), (0.0, sign)]);
            both_orders(
                &slab,
                &wide,
                2.0,
                &format!("an edge on the line from y {sign:+}"),
            );
        }
    }

    /// **The tilted read cuts a spline on its carrier, not its ball, in
    /// either direction.** The parabola `y = 1 − x²` as the quadratic
    /// Bézier over `(−1, 0), (0, 2), (1, 0)`, closed by its diameter, held
    /// along a plus half-edge and along a minus one (the arc walked east
    /// to west against its parameter). Cut by `x = c` the region covers
    /// `[0, 1 − c²]`, with no hole, at `c = 0.3, 0.5, 0.8`. The control
    /// net's ball, centred at `(0, 1)` with radius `√2`, would cover
    /// `[−0.32, 2.32]` at `x = 0.5`. Cut by `x = 1.5` it covers nothing,
    /// though the ball still reaches that line.
    #[test]
    fn the_tilted_cut_reads_a_spline_on_its_carrier() {
        use geom_core::spline::KnotVector;
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let (west, east) = (Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
        let parabola = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![west, Point3::new(0.0, 2.0, 0.0), east],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let up = Vec3::new(0.0, 1.0, 0.0);
        // A leaf's ball is within the band, and its cut lies within
        // twice its radius of the arc the ball holds.
        let slack = 4.0 * band.escalate();
        for plus in [true, false] {
            let wall = arc_and_chord(
                &parabola,
                (0.0, 1.0),
                (west, east),
                Vec3::new(0.0, 0.0, 1.0),
                plus,
            );
            for c in [0.3, 0.5, 0.8] {
                let got = wall
                    .cut(
                        geom::Line {
                            origin: Point3::new(c, 0.0, 0.0),
                            dir: geom::stated_direction(up),
                        },
                        band,
                    )
                    .unwrap();
                covers_exactly(
                    &got,
                    (0.0, 1.0 - c * c),
                    slack,
                    &format!("plus {plus}: the parabola at x = {c}"),
                );
            }
            let past = wall
                .cut(
                    geom::Line {
                        origin: Point3::new(1.5, 0.0, 0.0),
                        dir: geom::stated_direction(up),
                    },
                    band,
                )
                .unwrap();
            assert!(
                past.is_empty(),
                "plus {plus}: the parabola at x = 1.5 covers nothing, got {past:?}"
            );
        }
    }

    /// **A spline-bounded wall held against its parameter still
    /// crosses.** The parabola cap of the row above, held along a minus
    /// half-edge, against a rectangle in the plane `x = 0.5` covering
    /// `y ∈ [0.28, 0.34]` and `z ∈ [−1, 1]`. The two meet on the line
    /// `x = 0.5, z = 0`, where the cap covers `[0, 0.75]`, so the walls
    /// overlap by `0.06`. Refined with the window run the wrong way, the
    /// cap's cut had a hole over `[0.25, 0.375]` and the pair read clear.
    #[test]
    fn a_reversed_spline_wall_crossing_a_rectangle_refuses() {
        use geom_core::spline::KnotVector;
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let (west, east) = (Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
        let parabola = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![west, Point3::new(0.0, 2.0, 0.0), east],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let cap = arc_and_chord(
            &parabola,
            (0.0, 1.0),
            (west, east),
            Vec3::new(0.0, 0.0, 1.0),
            false,
        );
        let key = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let corners = [(0.28, -1.0), (0.34, -1.0), (0.34, 1.0), (0.28, 1.0)]
            .map(|(y, z)| Point3::new(0.5, y, z));
        let ring: Vec<(VertexKey, Point3<f64>)> =
            (0..4).map(|i| (key(10 + i as u64), corners[i])).collect();
        let rectangle = MovedWall {
            face: FaceKey::default(),
            solid: SolidKey::default(),
            origin: corners[0],
            normal: Vec3::new(1.0, 0.0, 0.0),
            edges: (0..4)
                .map(|i| BoundaryEdge {
                    edge: EdgeKey::default(),
                    start: ring[i],
                    end: ring[(i + 1) % 4],
                    curve: EdgeArc::Line,
                })
                .collect(),
            vertices: ring.iter().map(|r| r.0).collect(),
            lo: Point3::new(0.5, 0.28, -1.0),
            hi: Point3::new(0.5, 0.34, 1.0),
        };
        let cap = MovedWall {
            lo: Point3::new(-1.0, 0.0, 0.0),
            hi: Point3::new(1.0, 1.0, 0.0),
            ..cap
        };
        let got = walls_cross(&cap, &rectangle, band).unwrap();
        assert!(
            got.is_some_and(|o| (o - 0.06).abs() < 1e-9),
            "the walls overlap by 0.06, got {got:?}"
        );
    }

    /// **A spiric arc is cut on its carrier in either direction.** The
    /// oval the plane `x = 1/2` cuts from the torus `R = 2, r = 1` about
    /// `z`, over `v ∈ [0, π]` (from its outer to its inner point on
    /// `z = 0`, over the top), closed by its chord on `z = 0`, held along
    /// a plus half-edge and along a minus one. Cut by `y = c` the region
    /// covers `[0, sin v]` where `√((2 + cos v)² − 1/4) = c`, with no
    /// hole.
    #[test]
    fn the_tilted_cut_reads_a_spiric_on_its_carrier() {
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let (big, small, d) = (2.0_f64, 1.0_f64, 0.5_f64);
        let oval = geom::Curve3::Spiric {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
            offset: d,
        };
        let pi = core::f64::consts::PI;
        let wall = |plus| {
            arc_and_chord(
                &oval,
                (0.0, pi),
                (oval.eval(0.0), oval.eval(pi)),
                Vec3::new(1.0, 0.0, 0.0),
                plus,
            )
        };
        let slack = 4.0 * band.escalate();
        for plus in [true, false] {
            let wall = wall(plus);
            for c in [1.4, 2.0, 2.6] {
                let cos_v = ((c * c + d * d).sqrt() - big) / small;
                let top = small * (1.0 - cos_v * cos_v).sqrt();
                let got = wall
                    .cut(
                        geom::Line {
                            origin: Point3::new(d, c, 0.0),
                            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                        },
                        band,
                    )
                    .unwrap();
                covers_exactly(
                    &got,
                    (0.0, top),
                    slack,
                    &format!("plus {plus}: the oval at y = {c}"),
                );
            }
        }
    }

    /// **Nesting on a curved chart is read in the chart, at any width
    /// short of the period.** Two nested windows on a unit cylinder about
    /// `z`, each sampled as the loop it is (along its bottom, back along
    /// its top): the inner spans `0.8·w` and `z ∈ [0.2, 0.8]`, the outer
    /// `w` and `z ∈ [0, 1]`, about a centre `c`. Over widths from `0.4π`
    /// to just short of `2π`, about centres that put the windows across
    /// `u = π` (where the raw azimuth jumps a turn) and away from it, the
    /// inner is inside and the reverse question answers no. So is a pair
    /// whose outer reaches further past the inner on one side than the
    /// other. A run whose first point is on the axis has no `u`, and the
    /// read declines rather than guessing.
    #[test]
    fn nesting_on_a_cylinder_is_read_in_its_chart() {
        let band = Band::linear(Tol::witness()).unwrap();
        let cylinder = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let window = |u0: f64, u1: f64, z0: f64, z1: f64| -> Vec<geom_core::Point3<f64>> {
            let at = |u: f64, z: f64| geom_core::Point3::new(u.cos(), u.sin(), z);
            let n = 48;
            let mut out: Vec<_> = (0..=n)
                .map(|i| at(u0 + (u1 - u0) * f64::from(i) / f64::from(n), z0))
                .collect();
            out.extend((0..=n).map(|i| at(u1 - (u1 - u0) * f64::from(i) / f64::from(n), z1)));
            out
        };
        let pi = core::f64::consts::PI;
        let mut pairs = Vec::new();
        for w in [0.4 * pi, 0.9 * pi, 1.4 * pi, 1.8 * pi, 1.95 * pi] {
            for c in [1.0, pi, -2.5] {
                pairs.push((
                    window(c - 0.4 * w, c + 0.4 * w, 0.2, 0.8),
                    window(c - 0.5 * w, c + 0.5 * w, 0.0, 1.0),
                ));
            }
        }
        for w in [2.0, 3.0, 4.0, 5.0] {
            pairs.push((
                window(0.5, 0.5 + w, 0.2, 0.8),
                window(0.3, 0.7 + w, 0.0, 1.0),
            ));
        }
        for (i, (inner, outer)) in pairs.iter().enumerate() {
            assert_eq!(
                is_inner_of_concentric_pair(&cylinder, inner, outer, band),
                Ok(true),
                "pair {i}: in"
            );
            assert_eq!(
                is_inner_of_concentric_pair(&cylinder, outer, inner, band),
                Ok(false),
                "pair {i}: out"
            );
        }
        let on_axis = vec![geom_core::Point3::new(0.0, 0.0, 0.5)];
        assert!(matches!(
            chart_read(&cylinder, &[&on_axis, &pairs[0].0], band),
            Ok(None)
        ));
    }

    /// **The duplicate scan panics on a ring link that does not
    /// resolve**, where it stepped over it.
    #[test]
    fn the_duplicate_scan_panics_on_a_torn_ring_link() {
        use crate::live::OPERATORS_KEEP_LINKS;
        use crate::review_d18::{ROW_FOUR, assert_torn_op_panics, tear_ring};
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let face = body.faces().next().map(|(k, _)| k).unwrap();
        assert!(
            duplicate_in_loop(&body, face, &[]).is_none(),
            "a cube face has no slit"
        );
        let named = tear_ring(&mut body, face);
        assert_torn_op_panics(
            "duplicate_in_loop",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| duplicate_in_loop(b, face, &[]),
        );
    }

    /// A vertex whose orbit does not walk has no valence to answer, so
    /// the read panics naming the walk rather than answer zero, which
    /// the two-branch pole reading would take as "not the pole". A lone
    /// vertex meets no edge and answers zero.
    #[test]
    fn valence_panics_on_a_vertex_whose_orbit_does_not_walk() {
        let (body, halves, v) = crate::fixtures::torn_cube_closing_through_another_vertex();
        let report = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
            let _ = valence(&body, v);
        }));
        assert!(
            report.contains("orbit walk from") && report.contains(crate::body::WALKS_CLOSE),
            "the torn walk: {report}"
        );
        let cube = crate::test_support_fixtures::declined_cube::<f64>(Tol::witness()).body;
        let start = body.get_half_edge(halves[11]).unwrap().start;
        assert_eq!(start, v);
        assert_eq!(valence(&cube, v), 3, "the same vertex untorn");
        let lone = crate::fixtures::mvfs_state();
        assert_eq!(valence(&lone.body, lone.vertex), 0, "a lone vertex");
    }

    /// A torn operand is refused where the verb's operand is gated,
    /// naming the torn record, and so never reaches the verb.
    #[test]
    fn a_torn_operand_is_refused_at_the_gate_naming_the_record() {
        let tol = Tol::witness();
        let mut body = crate::test_support_fixtures::quad_prism(
            &crate::test_support_fixtures::UNIT_SQUARE,
            1.0,
            tol,
        );
        let face = body.faces().nth(2).unwrap().0;
        let dead = body.add_surface(geom::Surface::Plane {
            frame: geom::Frame::new(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
        });
        body.surfaces.remove(dead);
        body.get_face_mut(face).unwrap().surface = dead;
        let errors =
            crate::finish(crate::Built::of(body), tol).expect_err("a torn body is not finished");
        assert!(
            errors.contains(&crate::ValidationError::DanglingGeometry {
                from: EntityId::Face(face),
                to: crate::entity::GeomRef::Surface(dead),
            }),
            "{errors:?}"
        );
    }

    /// A neighbour is read through the mate's loop, and the face that
    /// loop names must list it: a loop torn to name another face would
    /// join two components through a loop that face does not own, so
    /// the hop panics naming the loop rather than counting it.
    #[test]
    fn face_neighbours_panics_on_a_loop_its_face_does_not_list() {
        let tol = Tol::witness();
        let mut body = crate::test_support_fixtures::quad_prism(
            &crate::test_support_fixtures::UNIT_SQUARE,
            1.0,
            tol,
        );
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let (torn, seed) = (faces[1], faces[0]);
        let neighbours = face_neighbours(&body, torn);
        let probe = *neighbours
            .iter()
            .find(|&&f| f != seed)
            .expect("a side face has a neighbour other than the seed");
        let outer = body.get_face(torn).unwrap().outer;
        body.get_loop_mut(outer).unwrap().face = seed;
        let report = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
            let _ = face_neighbours(&body, probe);
        }));
        assert!(
            report.contains(&format!(
                "loop {outer:?} names face {seed:?}, which does not list it"
            )),
            "{report}"
        );
    }

    /// A designation is the caller's key: a stale one stays typed.
    #[test]
    fn a_stale_designation_stays_typed() {
        let tol = Tol::witness();
        let body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let stale = FaceKey::default();
        assert!(matches!(
            shell_open(&finished("the brick", body, tol), 0.1, &[stale], tol, geom_core::WorkAllowance::ONE),
            Err(ShellError::OpenFaceStale { face }) if face == stale
        ));
    }

    /// **The speed bound reads the held knots and weights.** A cubic
    /// with an interior breakpoint held as the variable re-values its
    /// bound with it (`kept`), and so does one with a held weight; with
    /// the knot or weight read off the `f64` channel the bound would
    /// launder it.
    #[test]
    fn the_speed_bound_carries_a_held_knot_and_weight() {
        use crate::revalue_pin::{Revalued, S, revalued};
        use core::num::NonZeroUsize;
        let m = |n| NonZeroUsize::new(n).unwrap();
        let control = |c: f64| {
            [(0.0, 0.0), (1.0, 2.0), (2.0, -1.0), (3.0, 1.0), (4.0, 0.0)]
                .map(|(x, y)| geom_core::Point3::new(S::from_f64(x), S::from_f64(y * c), S::zero()))
                .to_vec()
        };
        let knot = revalued([0.4, 0.4 + 1.0e-3], |_, k| {
            let knots = geom_core::spline::Knots::new(
                vec![
                    (S::from_f64(0.0), m(4)),
                    (k, m(1)),
                    (S::from_f64(1.0), m(4)),
                ],
                3,
            )
            .unwrap();
            let c = geom::NurbsCurve3::new(knots, control(1.0), vec![S::one(); 5]).unwrap();
            vec![c.speed_upper_bound().get()]
        });
        assert_eq!(
            knot,
            Revalued {
                kept: 1,
                opaque: 0,
                laundered: 0,
            },
            "a held breakpoint"
        );
        let weight = revalued([0.6, 0.6 + 1.0e-3], |_, w| {
            let kv = geom_core::spline::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0, 1.0],
                3,
            )
            .unwrap();
            let one = S::one();
            let c = geom::NurbsCurve3::new(
                geom_core::spline::Knots::from(kv).fixture_at(S::from_f64),
                control(1.0),
                vec![one, one, w, one, one],
            )
            .unwrap();
            vec![c.speed_upper_bound().get()]
        });
        assert_eq!(
            weight,
            Revalued {
                kept: 1,
                opaque: 0,
                laundered: 0,
            },
            "a held weight"
        );
    }

    /// **The cavity's sentence for a tangent contact says which reading
    /// failed**: each [`crate::clearance::TangentReading`] in its own
    /// words, the depth's alone naming ε. Red if a sign failure is said as
    /// a crossing deeper than ε.
    #[test]
    fn a_tangent_contacts_cavity_sentence_says_which_reading_failed() {
        use crate::clearance::{EngineRefusal, SharedCell, TangentReading as T};
        for (failed, radius, phrase) in [
            (T::Unread, f64::INFINITY, "no certified enclosure"),
            (T::NotOneSign, f64::INFINITY, "is not one sign"),
            (T::AgainstTheParting, 1.0, "bends against the way they part"),
            (T::Deep, 1.0, "deeper than ε"),
        ] {
            let said = embedding_refusal_said(&EngineRefusal::TangentContact {
                a: crate::FaceKey::default(),
                b: crate::FaceKey::default(),
                shared: SharedCell::Vertex(crate::VertexKey::default()),
                radius,
                failed,
            });
            assert!(said.contains(phrase), "{failed:?}: {said}");
            assert_eq!(said.contains("ε"), failed == T::Deep, "{failed:?}: {said}");
        }
    }

    /// **The cavity's sentence for a touching pair the certificate did not
    /// discharge says whether the search's budget stopped it**, and then ends
    /// on the op's lever, as every spent budget does. Red where the budget is
    /// said of a pair no budget stopped, or of neither, or a spent one ends as
    /// not yet built.
    #[test]
    fn a_touching_pairs_cavity_sentence_says_a_spent_budget() {
        use crate::clearance::{CertificateArm, EngineRefusal, SharedCell};
        for spent in [None, Some(40)] {
            let refusal = EngineRefusal::Uncertified {
                a: crate::FaceKey::default(),
                b: crate::FaceKey::default(),
                shared: SharedCell::Vertex(crate::VertexKey::default()),
                arm: CertificateArm::Departure,
                spent,
            };
            let said = embedding_refusal_said(&refusal);
            assert_eq!(said.contains("budget"), spent.is_some(), "{said}");
            let ending = super::embedding_refusal_ending(&refusal, "the lever");
            assert_eq!(ending.contains("the lever"), spent.is_some(), "{ending}");
        }
    }
}

/// **The shell's gate reads the records its carry lands.**
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod gate_reads_carried_records {
    use super::{ShellError, shell, shell_open};
    use crate::validate::unconfirmed::{kiss_holding_a_false_record, the_false_record_alone};
    use geom_core::Tol;

    /// A finished operand holding a record with no touch behind it
    /// ([`kiss_holding_a_false_record`]), shelled: the outer walls keep
    /// their keys, so the record lands unread, and the thin solid's gate
    /// refuses it. Red where the gate takes its carried records on their
    /// word: the shell builds, holding the record.
    #[test]
    fn the_shell_refuses_a_carried_record_its_gate_does_not_confirm() {
        let tol = Tol::witness();
        let operand = kiss_holding_a_false_record(tol);
        match shell(&operand, 0.1, tol, geom_core::WorkAllowance::ONE) {
            Err(ShellError::NotValid { findings }) => {
                assert!(the_false_record_alone(&findings), "{findings:?}");
            }
            other => panic!("the shell refuses at its gate: {:?}", other.map(|_| ())),
        }
    }

    /// The same operand opened at one of the false record's own faces:
    /// the rim surgery divides that face, so the shell's carry puts the
    /// record to its pieces, which no reading covers, and refuses it
    /// before any gate ([`ShellError::Carry`]). Red where the shell finishes
    /// without carrying its operand's records: the open shell builds.
    #[test]
    fn the_shell_refuses_a_record_its_carry_reads_on_a_face_it_opens() {
        let tol = Tol::witness();
        let operand = kiss_holding_a_false_record(tol);
        let open = operand
            .records()
            .face_face()
            .map(|(a, _)| a)
            .next()
            .expect("the fixture's face-face record");
        match shell_open(&operand, 0.1, &[open], tol, geom_core::WorkAllowance::ONE) {
            Err(ShellError::Carry { refusal }) => assert!(
                format!("{refusal:?}").starts_with("Unread { record: 1,"),
                "{refusal:?}"
            ),
            other => panic!("the shell's carry refuses: {:?}", other.map(|_| ())),
        }
    }
}

/// **A corner whose root reads in the band keeps naming its face**: the
/// replace-face door refuses such a non-derived corner as a corner
/// section with the reading (`CornerVerdict::Undecided`), so the shell's
/// door names the vertex's face as the one that failed, where a bare
/// escalation names none.
///
/// Mutant: the band reading refused as a bare escalation (the face is
/// lost).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod a_band_corner_names_its_face {
    use super::offending_face;
    use crate::replace_face::ReplaceFaceError;

    #[test]
    fn a_corner_read_in_the_band_names_the_vertexs_face() {
        let prism = crate::test_support::prism::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            1.0,
            geom_core::Tol::witness(),
        );
        let (body, vertex) = (prism.body, prism.top[0]);
        let (edge, _) = body.edges().next().unwrap();
        let source = geom_core::k_stats::decide(
            geom_core::test_support::StandIn::Reading,
            geom_core::Margin::of(0.5e-9),
            geom_core::Band::new(1e-10, 1e-9).unwrap(),
        )
        .map_err(geom_core::Escalation::erased)
        .unwrap_err();
        let corner = ReplaceFaceError::CornerSection {
            vertex,
            edge,
            verdict: crate::offset_derive::CornerVerdict::Undecided { source },
        };
        assert!(
            offending_face(&body, &corner).is_some(),
            "the band-read corner names the vertex's face"
        );
        assert!(
            offending_face(&body, &ReplaceFaceError::Escalated { source }).is_none(),
            "a bare escalation names none"
        );
    }
}

/// REVIEW PROBE (12187): flat data in, the gate's own answers out.
#[allow(missing_docs, clippy::all, clippy::disallowed_methods)]
pub mod rv {
    use super::*;
    use geom_core::{Point3, Vec3};

    #[derive(Clone, Debug)]
    pub enum PCurve {
        Line,
        Carrier(geom::Curve3<f64>, (f64, f64), bool),
    }
    #[derive(Clone, Debug)]
    pub struct PEdge {
        pub edge: u64,
        pub start: (u64, Point3<f64>),
        pub end: (u64, Point3<f64>),
        pub curve: PCurve,
    }
    fn vk(n: u64) -> VertexKey {
        slotmap::KeyData::from_ffi((1u64 << 32) | n).into()
    }
    fn ek(n: u64) -> EdgeKey {
        slotmap::KeyData::from_ffi((1u64 << 32) | n).into()
    }
    pub fn wall(origin: Point3<f64>, normal: Vec3<f64>, es: &[PEdge]) -> MovedWall<f64> {
        let mut pts: Vec<Point3<f64>> = Vec::new();
        let mut vertices = Vec::new();
        let edges = es
            .iter()
            .map(|e| {
                pts.push(e.start.1);
                if !vertices.contains(&vk(e.start.0)) {
                    vertices.push(vk(e.start.0));
                }
                let curve = match &e.curve {
                    PCurve::Line => EdgeArc::Line,
                    PCurve::Carrier(c, (t0, t1), plus) => {
                        for i in 0..=64 {
                            pts.push(c.eval(t0 + (t1 - t0) * f64::from(i) / 64.0));
                        }
                        let (v0, v1) = if *plus {
                            (vk(e.start.0), vk(e.end.0))
                        } else {
                            (vk(e.end.0), vk(e.start.0))
                        };
                        match c {
                            geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_) => EdgeArc::Conic {
                                carrier: c.clone(),
                                from: (*t0, v0),
                                to: (*t1, v1),
                            },
                            _ => EdgeArc::Arc(ArcPiece::along(
                                c,
                                geom::carrier_speed::speed_sup(c),
                                None,
                                (*t0, *t1),
                                *plus,
                            )),
                        }
                    }
                };
                BoundaryEdge {
                    edge: ek(e.edge),
                    start: (vk(e.start.0), e.start.1),
                    end: (vk(e.end.0), e.end.1),
                    curve,
                }
            })
            .collect();
        let f = |g: fn(f64, f64) -> f64| {
            pts.iter().skip(1).fold(pts[0], |a, p| {
                Point3::new(g(a.x, p.x), g(a.y, p.y), g(a.z, p.z))
            })
        };
        MovedWall {
            face: FaceKey::default(),
            solid: SolidKey::default(),
            origin,
            normal,
            edges,
            vertices,
            lo: f(f64::min),
            hi: f(f64::max),
        }
    }
    /// The gate's answer: `Ok(None)` clear, `Ok(Some)` crosses, `Err` in band.
    pub fn pair(a: &MovedWall<f64>, b: &MovedWall<f64>, band: Band) -> Result<Option<f64>, String> {
        walls_cross(a, b, band).map_err(|e| format!("{e:?}"))
    }
    /// The wall's cut by the line through `o` along `d`.
    pub fn cut(
        a: &MovedWall<f64>,
        o: Point3<f64>,
        d: Vec3<f64>,
        band: Band,
    ) -> Result<Vec<(f64, f64)>, String> {
        a.cut(
            geom::Line {
                origin: o,
                dir: UnitVec3::along(d),
            },
            band,
        )
        .map_err(|e| format!("{e:?}"))
    }
}

/// REVIEW PROBE: which mutant runs, 0 for none.
#[allow(clippy::all, clippy::disallowed_methods)]
fn rvm() -> u32 {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| {
        std::env::var("RV_MUT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    })
}

/// REVIEW PROBE: this file's own rows on the walls, callable outside a test build.
#[allow(missing_docs, clippy::all, clippy::disallowed_methods, unused)]
pub mod rv_rows {
    use super::*;
    use geom_core::Tol;
    type Corner = (u64, (f64, f64), Option<(f64, f64)>);
    const SHALLOW: f64 = 1e-3;
    fn a_cut_beside_a_discs_crest_keeps_its_half_chord() {
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let key = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        for r in [1e2, 1e3] {
            let c = Point3::new(-3.25, 7.5 - r, 0.0);
            let frame = geom::Frame::new(c, z, Vec3::new(0.6, 0.8, 0.0));
            let carrier =
                geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(r)));
            let east = (key(1), carrier.eval(0.0));
            let u = carrier.conic().expect("a circle").plane_basis().0;
            let disc = MovedWall {
                face: FaceKey::default(),
                solid: SolidKey::default(),
                origin: c,
                normal: z,
                edges: vec![BoundaryEdge {
                    edge: EdgeKey::default(),
                    start: east,
                    end: east,
                    curve: EdgeArc::Conic {
                        carrier,
                        from: (0.0, east.0),
                        to: (core::f64::consts::TAU, east.0),
                    },
                }],
                vertices: Vec::new(),
                lo: c,
                hi: c,
            };
            for k in [10, 16, 20, 24] {
                let delta = (-f64::from(k)).exp2();
                // The stored circle's radius is `r·|u|`: half² is
                // `r²·(|u|² − 1) + δ·(2r − δ)`, the first term exact.
                let unit_less_one = {
                    let mut e = geom_core::exact::Expansion::dot([u.x, u.y, u.z], [u.x, u.y, u.z]);
                    e.add(-1.0);
                    e.estimate()
                };
                let half = (r * r * unit_less_one + delta * (2.0 * r - delta)).sqrt();
                let got = disc
                    .cut(
                        geom::Line {
                            origin: Point3::new(c.x, 7.5 - delta, 0.0),
                            dir: geom::stated_direction(x),
                        },
                        band,
                    )
                    .unwrap();
                let off = got
                    .iter()
                    .map(|&(lo, hi)| (lo + half).abs().max((hi - half).abs()))
                    .fold(0.0_f64, f64::max);
                assert!(
                    off <= 1e-15 * (r + 10.0),
                    "r {r:e}, δ {delta:e}: the cut's ends stand {off:e} off ±{half:e}"
                );
            }
        }
    }

    fn the_tilted_cut_reads_a_conic_at_its_roots() {
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let key = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let pi = core::f64::consts::PI;
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let wall = |edges| MovedWall {
            face: FaceKey::default(),
            solid: SolidKey::default(),
            origin: o,
            normal: z,
            edges,
            vertices: Vec::new(),
            lo: o,
            hi: o,
        };
        let frame = geom::Frame::new(o, z, x);
        let conic = |carrier, from, to| EdgeArc::Conic { carrier, from, to };
        let circle = |radius| {
            geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(radius)))
        };
        let close = |got: Vec<(f64, f64)>, want: &[(f64, f64)], what: &str| match want {
            [] => assert!(got.is_empty(), "{what}: got {got:?}"),
            [one] => covers_exactly(&got, *one, 1e-12, what),
            _ => unreachable!("each case covers one interval or none"),
        };

        let east = (key(1), Point3::new(1.0, 0.0, 0.0));
        let disc = wall(vec![BoundaryEdge {
            edge: EdgeKey::default(),
            start: east,
            end: east,
            curve: conic(circle(1.0), (0.0, east.0), (2.0 * pi, east.0)),
        }]);
        close(
            disc.cut(
                geom::Line {
                    origin: Point3::new(0.0, 0.6, 0.0),
                    dir: geom::stated_direction(x),
                },
                band,
            )
            .unwrap(),
            &[(-0.8, 0.8)],
            "the disc at y = 0.6",
        );
        close(
            disc.cut(
                geom::Line {
                    origin: Point3::new(0.0, 1.5, 0.0),
                    dir: geom::stated_direction(x),
                },
                band,
            )
            .unwrap(),
            &[],
            "the disc at y = 1.5",
        );

        let west = (key(2), Point3::new(-1.0, 0.0, 0.0));
        let half = wall(vec![
            BoundaryEdge {
                edge: EdgeKey::default(),
                start: east,
                end: west,
                curve: conic(circle(1.0), (0.0, east.0), (pi, west.0)),
            },
            BoundaryEdge {
                edge: EdgeKey::default(),
                start: west,
                end: east,
                curve: EdgeArc::Line,
            },
        ]);
        let top = 0.91_f64.sqrt();
        close(
            half.cut(
                geom::Line {
                    origin: Point3::new(0.3, 0.0, 0.0),
                    dir: geom::stated_direction(y),
                },
                band,
            )
            .unwrap(),
            &[(0.0, top)],
            "the half disc at x = 0.3",
        );
        close(
            half.cut(
                geom::Line {
                    origin: Point3::new(0.3, 0.0, 0.0),
                    dir: geom::stated_direction(-y),
                },
                band,
            )
            .unwrap(),
            &[(-top, 0.0)],
            "the half disc at x = 0.3, run down",
        );

        let tip = (key(3), Point3::new(2.0, 0.0, 0.0));
        let ellipse = wall(vec![BoundaryEdge {
            edge: EdgeKey::default(),
            start: tip,
            end: tip,
            curve: conic(
                geom::Curve3::Ellipse(geom::Ellipse::new(
                    frame,
                    geom_core::Size::fixture(2.0),
                    geom_core::Size::fixture(1.0),
                )),
                (0.0, tip.0),
                (2.0 * pi, tip.0),
            ),
        }]);
        let h = 0.75_f64.sqrt();
        close(
            ellipse
                .cut(
                    geom::Line {
                        origin: Point3::new(1.0, 0.0, 0.0),
                        dir: geom::stated_direction(y),
                    },
                    band,
                )
                .unwrap(),
            &[(-h, h)],
            "the ellipse at x = 1",
        );
    }

    fn a_piece_crossing_answers_past_a_piece_in_band() {
        let band = Band::linear(Tol::witness()).unwrap();
        let m = 0.5 * (band.zero() + band.escalate());
        let v = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let e = |n: u64| -> EdgeKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let ring = |k: u64, pts: [(f64, f64); 8]| -> Vec<(VertexKey, (f64, f64), EdgeKey)> {
            pts.iter()
                .enumerate()
                .map(|(i, &p)| (v(k + i as u64), p, e(k + i as u64)))
                .collect()
        };
        let a = ring(
            1,
            [
                (0.0, -1.0),
                (1.0, -1.0),
                (1.0, 1.0),
                (2.0, 1.0),
                (2.0, -1.0),
                (3.0, -1.0),
                (3.0, 2.0),
                (0.0, 2.0),
            ],
        );
        for (label, b) in [
            (
                "sliver late",
                ring(
                    21,
                    [
                        (-1.0, -1.0),
                        (0.8, -1.0),
                        (0.8, 1.0),
                        (3.0 - m, 1.0),
                        (3.0 - m, -1.0),
                        (3.5, -1.0),
                        (3.5, 2.0),
                        (-1.0, 2.0),
                    ],
                ),
            ),
            (
                "sliver early",
                ring(
                    41,
                    [
                        (1.0 - m, -1.0),
                        (1.5, -1.0),
                        (1.5, 1.0),
                        (2.2, 1.0),
                        (2.2, -1.0),
                        (4.0, -1.0),
                        (4.0, 2.0),
                        (1.0 - m, 2.0),
                    ],
                ),
            ),
        ] {
            let (wa, wb) = axis_walls(&a, &b);
            let got = walls_cross(&wa, &wb, band);
            assert!(
                matches!(got, Ok(Some(o)) if (o - 0.8).abs() < 1e-12),
                "{label}: {got:?}"
            );
        }
        let alone = ring(
            61,
            [
                (1.0 - m, -1.0),
                (1.5, -1.0),
                (1.5, 1.0),
                (1.6, 1.0),
                (1.6, -1.0),
                (1.7, -1.0),
                (1.7, 2.0),
                (1.0 - m, 2.0),
            ],
        );
        let (wa, wb) = axis_walls(&a, &alone);
        assert!(
            walls_cross(&wa, &wb, band).is_err(),
            "the sliver alone reads in band"
        );
    }

    fn axis_walls(
        on_z: &[(VertexKey, (f64, f64), EdgeKey)],
        on_y: &[(VertexKey, (f64, f64), EdgeKey)],
    ) -> (MovedWall<f64>, MovedWall<f64>) {
        use geom_core::{Point3, Vec3};
        let wall = |normal: Vec3<f64>,
                    ring: &[(VertexKey, (f64, f64), EdgeKey)],
                    lift: fn(f64, f64) -> Point3<f64>| {
            let at = |i: usize| (ring[i].0, lift(ring[i].1.0, ring[i].1.1));
            let edges = (0..ring.len())
                .map(|i| BoundaryEdge {
                    edge: ring[i].2,
                    start: at(i),
                    end: at((i + 1) % ring.len()),
                    curve: EdgeArc::Line,
                })
                .collect();
            let points: Vec<Point3<f64>> = (0..ring.len()).map(|i| at(i).1).collect();
            let fold = |f: fn(f64, f64) -> f64| {
                points.iter().skip(1).fold(points[0], |p, q| {
                    Point3::new(f(p.x, q.x), f(p.y, q.y), f(p.z, q.z))
                })
            };
            MovedWall {
                face: FaceKey::default(),
                solid: SolidKey::default(),
                origin: Point3::new(0.0, 0.0, 0.0),
                normal,
                edges,
                vertices: ring.iter().map(|r| r.0).collect(),
                lo: fold(f64::min),
                hi: fold(f64::max),
            }
        };
        (
            wall(Vec3::new(0.0, 0.0, 1.0), on_z, |x, y| {
                Point3::new(x, y, 0.0)
            }),
            wall(Vec3::new(0.0, 1.0, 0.0), on_y, |x, z| {
                Point3::new(x, 0.0, z)
            }),
        )
    }

    fn the_tilted_read_takes_an_adjacent_pair_less_its_common_edge() {
        let band = Band::linear(Tol::witness()).unwrap();
        let v = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let e = |n: u64| -> EdgeKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let (p, q) = (v(1), v(2));
        let common = e(1);
        let u_shape = [
            (p, (0.0, 0.0), common),
            (q, (1.0, 0.0), e(2)),
            (v(3), (1.0, 1.0), e(3)),
            (v(4), (2.0, 1.0), e(4)),
            (v(5), (2.0, -0.5), e(5)),
            (v(6), (3.0, -0.5), e(6)),
            (v(7), (3.0, 2.0), e(7)),
            (v(8), (0.0, 2.0), e(8)),
        ];
        let notched = |from: f64| {
            [
                (q, (1.0, 0.0), common),
                (p, (0.0, 0.0), e(12)),
                (v(13), (0.0, -2.0), e(13)),
                (v(14), (4.0, -2.0), e(14)),
                (v(15), (4.0, 0.5), e(15)),
                (v(16), (from, 0.5), e(16)),
                (v(17), (from, -1.0), e(17)),
                (v(18), (1.0, -1.0), e(18)),
            ]
        };
        let (a, b) = axis_walls(&u_shape, &notched(2.5));
        let got = walls_cross(&a, &b, band).unwrap();
        assert!(
            got.is_some_and(|o| (o - 0.5).abs() < 1e-12),
            "the walls cross over [2.5, 3], away from their edge: got {got:?}"
        );
        let (a, b) = axis_walls(&u_shape, &notched(3.5));
        assert_eq!(
            walls_cross(&a, &b, band).unwrap(),
            None,
            "[2, 3] and [3.5, 4] clear"
        );

        let below_z = [
            (p, (0.0, 0.0), common),
            (q, (1.0, 0.0), e(22)),
            (v(23), (1.0, -2.0), e(23)),
            (v(24), (0.0, -2.0), e(24)),
        ];
        let below_y = [
            (q, (1.0, 0.0), common),
            (p, (0.0, 0.0), e(32)),
            (v(33), (0.0, -2.0), e(33)),
            (v(34), (1.0, -2.0), e(34)),
        ];
        let (a, b) = axis_walls(&below_z, &below_y);
        assert_eq!(
            walls_cross(&a, &b, band).unwrap(),
            None,
            "both cuts are the common edge [0, 1], which is taken out"
        );
    }

    fn the_tilted_read_accepts_a_touch_only_at_a_shared_vertex() {
        let band = Band::linear(Tol::witness()).unwrap();
        let v = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let e = |n: u64| -> EdgeKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let corner = v(1);
        let triangle = [
            (corner, (-1.0, 0.0), e(1)),
            (v(2), (0.5, -1.0), e(2)),
            (v(3), (0.5, 1.0), e(3)),
        ];
        let notched = |at: f64| {
            [
                (corner, (-1.0, 0.0), e(11)),
                (v(12), (at, -1.0), e(12)),
                (v(13), (at, 1.0), e(13)),
                (v(14), (2.0, 1.0), e(14)),
                (v(15), (2.0, -2.0), e(15)),
                (v(16), (-1.5, -2.0), e(16)),
            ]
        };
        let (a, b) = axis_walls(&triangle, &notched(0.5));
        assert_eq!(
            walls_cross(&a, &b, band).unwrap(),
            Some(0.0),
            "the walls touch at 0.5, away from their shared vertex"
        );
        let (a, b) = axis_walls(&triangle, &notched(0.75));
        assert_eq!(
            walls_cross(&a, &b, band).unwrap(),
            None,
            "the walls meet only at their shared vertex"
        );
    }

    fn corner_walls(on_z: &[Corner], on_y: &[Corner]) -> (MovedWall<f64>, MovedWall<f64>) {
        use geom_core::{Point3, Vec3};
        let vertex = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let edge = |n: u64| -> EdgeKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let wall = |normal: Vec3<f64>,
                    ring: &[Corner],
                    first: u64,
                    lift: fn((f64, f64)) -> Point3<f64>| {
            let at = |i: usize| {
                let (n, p, _) = ring[i % ring.len()];
                (vertex(n), lift(p))
            };
            let edges = (0..ring.len())
                .map(|i| {
                    let (start, end) = (at(i), at(i + 1));
                    let curve = ring[i].2.map_or(EdgeArc::Line, |by| {
                        let arc = geom::Curve3::Nurbs(std::sync::Arc::new(
                            geom::NurbsCurve3::new(
                                geom_core::spline::KnotVector::clamped(
                                    vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                                    2,
                                )
                                .unwrap(),
                                vec![start.1, lift(by), end.1],
                                vec![1.0; 3],
                            )
                            .unwrap(),
                        ));
                        EdgeArc::Arc(ArcPiece::along(
                            &arc,
                            geom::carrier_speed::speed_sup(&arc),
                            None,
                            (0.0, 1.0),
                            true,
                        ))
                    });
                    BoundaryEdge {
                        edge: edge(first + i as u64),
                        start,
                        end,
                        curve,
                    }
                })
                .collect();
            MovedWall {
                face: FaceKey::default(),
                solid: SolidKey::default(),
                origin: Point3::new(0.0, 0.0, 0.0),
                normal,
                edges,
                vertices: ring.iter().map(|c| vertex(c.0)).collect(),
                lo: Point3::new(-2.0, -2.0, -2.0),
                hi: Point3::new(2.0, 2.0, 2.0),
            }
        };
        (
            wall(Vec3::new(0.0, 0.0, 1.0), on_z, 1, |(x, y)| {
                Point3::new(x, y, 0.0)
            }),
            wall(Vec3::new(0.0, 1.0, 0.0), on_y, 101, |(x, z)| {
                Point3::new(x, 0.0, z)
            }),
        )
    }

    fn a_corner_on_the_line_counts_once_at_its_own_place() {
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let slack = 1e-3 * band.zero();
        let line = geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        };
        let cut = |ring: &[Corner]| corner_walls(ring, ring).0.cut(line, band).unwrap();
        for off in [0.5 * band.zero(), 0.0, -0.5 * band.zero()] {
            for arc in [true, false] {
                let by = arc.then_some((0.5, 0.5 * SHALLOW));
                let what = format!("corner {off:e} off, arc {arc}");
                let rise = 2.0 * SHALLOW;
                let through = [
                    (1, (0.0, off), by),
                    (2, (1.0, rise), None),
                    (3, (1.0, -1.0), None),
                ];
                covers_exactly(
                    &cut(&through),
                    (0.0, 1.0),
                    slack,
                    &format!("{what}: through"),
                );
                let touch = [
                    (1, (0.0, off), by),
                    (2, (1.0, rise), None),
                    (3, (1.0, 1.0), None),
                ];
                covers_exactly(&cut(&touch), (0.0, 0.0), slack, &format!("{what}: touch"));
                let dip = [
                    (1, (0.0, off), by),
                    (2, (1.0, rise), None),
                    (3, (1.0, -1.0), None),
                    (4, (-1.0, -1.0), None),
                    (5, (-1.0, 1.0), None),
                ];
                covers_exactly(&cut(&dip), (-1.0, 1.0), slack, &format!("{what}: dip"));
            }
        }
    }

    fn a_shallow_arc_at_a_corner_is_no_crossing() {
        let band = Band::linear(Tol::witness()).unwrap();
        let arc = Some((0.5, 0.5 * SHALLOW));
        let ring = |last: f64| {
            [
                (1, (0.0, 0.0), arc),
                (2, (1.0, 2.0 * SHALLOW), None),
                (3, (1.0, last), None),
            ]
        };
        let shared = [
            (1, (0.0, 0.0), None),
            (12, (1.0, -1.0), None),
            (13, (1.0, 1.0), None),
        ];
        let from = 200.0 * band.zero();
        let own = [
            (11, (from, -1.0), None),
            (12, (1.0, -1.0), None),
            (13, (1.0, 1.0), None),
            (14, (from, 1.0), None),
        ];
        for (what, other) in [("shared", &shared[..]), ("one wall's own", &own[..])] {
            for swap in [false, true] {
                let read = |last: f64| {
                    let (a, b) = corner_walls(&ring(last), other);
                    let (a, b) = if swap { (b, a) } else { (a, b) };
                    walls_cross(&a, &b, band).unwrap()
                };
                assert_eq!(read(1.0), None, "{what}, swapped {swap}: a touch");
                let got = read(-1.0);
                assert!(
                    got.is_some_and(|o| (o - 1.0).abs() <= from + band.escalate()),
                    "{what}, swapped {swap}: into the face, got {got:?}"
                );
            }
        }
    }

    fn only_a_band_deep_overlap_is_a_touch_at_the_corner() {
        let band = Band::linear(Tol::witness()).unwrap();
        let zero = band.zero();
        let other = |from: f64, to: f64| {
            [
                (11, (from, -1.0), None),
                (12, (to, -1.0), None),
                (13, (to, 1.0), None),
                (14, (from, 1.0), None),
            ]
        };
        let read = |ring: &[Corner], from: f64, to: f64| {
            let (a, b) = corner_walls(ring, &other(from, to));
            walls_cross(&a, &b, band).unwrap()
        };
        let under = -0.9 * zero;
        let shallow = [
            (1, (0.0, under), Some((0.5, under + 0.5 * SHALLOW))),
            (2, (1.0, 2.0 * SHALLOW), None),
            (3, (0.0, 1.0), None),
        ];
        assert_eq!(read(&shallow, 200.0 * zero, 1.0), None, "a band deep");

        // `y = −s·x·(1 − x/back)`, deepest at `s·back/4`.
        let back = 400.0 * zero / SHALLOW;
        let top = 12.0 * SHALLOW * back;
        let deep = [
            (1, (0.0, 0.0), Some((2.0 * back, -2.0 * SHALLOW * back))),
            (2, (4.0 * back, top), None),
            (3, (0.0, top), None),
        ];
        let got = read(&deep, 0.5 * back, 4.0 * back);
        assert!(
            got.is_some_and(|o| o > band.escalate()),
            "a hundred deep, back at {back:e}: {got:?}"
        );
    }

    fn an_arc_that_crosses_the_line_is_cut_beside_its_crossing() {
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let line = geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        };
        for by in [-0.2, -0.13, -0.07, 0.03, 0.08, 0.11, 0.17, 0.21] {
            // `y = −0.3 + (0.6 + 2·by)·x − 2·by·x²`, by its root in `[0, 1]`.
            let slope: f64 = 0.6 + 2.0 * by;
            let at = 0.6 / (slope + (slope * slope - 2.4 * by).sqrt());
            let ring = [
                (1, (0.0, -0.3), Some((0.5, by))),
                (2, (1.0, 0.3), None),
                (3, (1.0, -1.0), None),
            ];
            let cut = corner_walls(&ring, &ring).0.cut(line, band).unwrap();
            let steep = slope - 4.0 * by * at;
            let reach = (band.escalate() + band.zero()) / steep + band.zero();
            covers_exactly(&cut, (at, 1.0), reach, &format!("by {by}"));
        }
    }

    fn an_arc_that_meets_the_line_again_is_read_there() {
        let band = Band::linear(Tol::witness()).unwrap();
        let back = [
            (1, (0.0, 0.0), Some((0.55, 0.55))),
            (2, (1.1, -0.05), None),
            (3, (1.1, 1.0), None),
            (4, (0.0, 1.0), None),
        ];
        let at_the_end = [
            (11, (1.075, -1.0), None),
            (12, (1.5, -1.0), None),
            (13, (1.5, 1.0), None),
            (14, (1.075, 1.0), None),
        ];
        let (a, b) = corner_walls(&back, &at_the_end);
        let got = walls_cross(&a, &b, band).unwrap();
        assert!(
            got.is_some_and(|o| (o - 0.025).abs() < 1e-6),
            "the arc comes back over the line: {got:?}"
        );
        let under_the_arc = [
            (11, (0.5, -1.0), None),
            (12, (0.6, -1.0), None),
            (13, (0.6, 1.0), None),
            (14, (0.5, 1.0), None),
        ];
        let (a, b) = corner_walls(&back, &under_the_arc);
        assert_eq!(
            walls_cross(&a, &b, band).unwrap(),
            None,
            "the face is above the arc, and the line under it"
        );
        let along = [
            (1, (0.0, 0.0), Some((0.5, 0.0))),
            (2, (1.0, 1.0), None),
            (3, (0.0, 1.0), None),
        ];
        let from = (0.5 * band.zero()).sqrt();
        let near = [
            (11, (from, -1.0), None),
            (12, (1.0, -1.0), None),
            (13, (1.0, 1.0), None),
            (14, (from, 1.0), None),
        ];
        let (a, b) = corner_walls(&along, &near);
        let got = walls_cross(&a, &b, band);
        assert!(
            !matches!(got, Ok(None)),
            "an arc along the line is not cleared: {got:?}"
        );
    }

    fn covers_exactly(got: &[(f64, f64)], (lo, hi): (f64, f64), slack: f64, what: &str) {
        let mut sorted = got.to_vec();
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(
            !sorted.is_empty() && (sorted[0].0 - lo).abs() <= slack,
            "{what}: starts at {lo}, got {sorted:?}"
        );
        let mut reach = sorted[0].1;
        for &(a, b) in &sorted[1..] {
            assert!(
                a <= reach + slack,
                "{what}: a hole before {a}, got {sorted:?}"
            );
            reach = reach.max(b);
        }
        assert!(
            (reach - hi).abs() <= slack,
            "{what}: ends at {hi}, got {sorted:?}"
        );
    }

    fn arc_and_chord(
        carrier: &geom::Curve3<f64>,
        params: (f64, f64),
        (a, b): (geom_core::Point3<f64>, geom_core::Point3<f64>),
        normal: geom_core::Vec3<f64>,
        plus: bool,
    ) -> MovedWall<f64> {
        let key = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let (a, b) = ((key(1), a), (key(2), b));
        let (start, end) = if plus { (a, b) } else { (b, a) };
        MovedWall {
            face: FaceKey::default(),
            solid: SolidKey::default(),
            origin: a.1,
            normal,
            edges: vec![
                BoundaryEdge {
                    edge: EdgeKey::default(),
                    start,
                    end,
                    curve: EdgeArc::Arc(ArcPiece::along(
                        carrier,
                        geom::carrier_speed::speed_sup(carrier),
                        carrier
                            .cover_over(geom::cover::ParamWindow::new(params.0, params.1))
                            .ok()
                            .map(|c| c.ball()),
                        params,
                        plus,
                    )),
                },
                BoundaryEdge {
                    edge: EdgeKey::default(),
                    start: end,
                    end: start,
                    curve: EdgeArc::Line,
                },
            ],
            vertices: vec![a.0, b.0],
            lo: a.1,
            hi: b.1,
        }
    }

    fn weighted_parabola(w: f64) -> geom::Curve3<f64> {
        use geom_core::Point3;
        geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
                    .unwrap(),
                vec![
                    Point3::new(-1.0, 0.0, 0.0),
                    Point3::new(0.0, 2.0, 0.0),
                    Point3::new(1.0, 0.0, 0.0),
                ],
                vec![1.0, w, 1.0],
            )
            .unwrap(),
        ))
    }

    fn the_spline_speed_bound_covers_a_strongly_rational_arc() {
        use geom_core::Point3;
        let spline = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 0.1, 0.0),
                Point3::new(-0.6, 1.7, 0.0),
            ],
            vec![1.0, 4.0, 0.57],
        )
        .unwrap();
        let bound = spline.speed_upper_bound().get();
        let fastest = (0..=20_000)
            .map(|k| spline.deriv(k as f64 / 20_000.0).norm())
            .fold(0.0_f64, f64::max);
        assert!(fastest > 23.9, "the arc peaks near 23.95, got {fastest}");
        assert!(
            bound >= fastest,
            "the bound {bound} covers the fastest sample {fastest}"
        );
    }

    fn a_rational_spline_piece_is_read_in_its_control_ball() {
        let carrier = weighted_parabola(40.0);
        let geom::Curve3::Nurbs(spline) = &carrier else {
            unreachable!("built a spline")
        };
        let speed = spline.speed_upper_bound();
        let hull = carrier
            .cover_over(geom::cover::ParamWindow::new(0.0, 1.0))
            .ok()
            .map(|c| c.ball());
        let piece = ArcPiece::along(&carrier, speed, hull, (0.0, 1.0), true);
        let (centre, radius) = piece.ball();
        assert!(
            speed.get() * 0.5 > 50.0,
            "the speed ball is wide, radius {}",
            speed.get() * 0.5
        );
        // The cover's ball is the meet's: no wider than the control net's
        // `√2` about `(0, 1)`, and narrower where the window's pieces'
        // box is (`geom::cover::Cover::ball`).
        assert!(
            radius <= 2.0_f64.sqrt() + 1e-12 && centre.x.abs() < 1e-12,
            "the piece is read in its cover's ball, at most the control ball's √2, got \
             {centre:?}, {radius}"
        );
        for k in 0..=2_000 {
            let p = carrier.eval(f64::from(k) / 2_000.0);
            assert!(
                (p - centre).norm() <= radius + 1e-12,
                "the piece's point {p:?} lies outside its ball about {centre:?}, radius {radius}"
            );
        }
    }

    fn a_contact_on_the_line_is_read_from_either_side_in_either_order() {
        let band = Band::linear(Tol::witness()).unwrap();
        let v = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let e = |n: u64| -> EdgeKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let ring = |base: u64, pts: &[(f64, f64)]| -> Vec<(VertexKey, (f64, f64), EdgeKey)> {
            pts.iter()
                .enumerate()
                .map(|(i, &p)| (v(base + i as u64), p, e(base + i as u64)))
                .collect()
        };
        let both_orders = |on_z: &[(VertexKey, (f64, f64), EdgeKey)],
                           on_y: &[(VertexKey, (f64, f64), EdgeKey)],
                           want: f64,
                           what: &str| {
            let (a, b) = axis_walls(on_z, on_y);
            for (first, second, order) in [(&a, &b, "a, b"), (&b, &a, "b, a")] {
                let got = walls_cross(first, second, band).unwrap();
                assert!(
                    got.is_some_and(|o| (o - want).abs() < 1e-12),
                    "{what}, order {order}: overlap {want}, got {got:?}"
                );
            }
        };
        let narrow = ring(20, &[(0.0, -1.0), (1.0, -1.0), (1.0, 1.0), (0.0, 1.0)]);
        let wide = ring(20, &[(0.0, -1.0), (2.0, -1.0), (2.0, 1.0), (0.0, 1.0)]);
        for sign in [1.0, -1.0] {
            let tip = ring(10, &[(0.5, 0.0), (1.0, sign), (0.0, sign)]);
            both_orders(
                &tip,
                &narrow,
                0.0,
                &format!("a corner touching from y {sign:+}"),
            );
            let past = -sign * 0.5 * band.zero();
            let slab = ring(10, &[(0.0, past), (2.0, past), (2.0, sign), (0.0, sign)]);
            both_orders(
                &slab,
                &wide,
                2.0,
                &format!("an edge on the line from y {sign:+}"),
            );
        }
    }

    fn the_tilted_cut_reads_a_spline_on_its_carrier() {
        use geom_core::spline::KnotVector;
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let (west, east) = (Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
        let parabola = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![west, Point3::new(0.0, 2.0, 0.0), east],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let up = Vec3::new(0.0, 1.0, 0.0);
        // A leaf's ball is within the band, and its cut lies within
        // twice its radius of the arc the ball holds.
        let slack = 4.0 * band.escalate();
        for plus in [true, false] {
            let wall = arc_and_chord(
                &parabola,
                (0.0, 1.0),
                (west, east),
                Vec3::new(0.0, 0.0, 1.0),
                plus,
            );
            for c in [0.3, 0.5, 0.8] {
                let got = wall
                    .cut(
                        geom::Line {
                            origin: Point3::new(c, 0.0, 0.0),
                            dir: geom::stated_direction(up),
                        },
                        band,
                    )
                    .unwrap();
                covers_exactly(
                    &got,
                    (0.0, 1.0 - c * c),
                    slack,
                    &format!("plus {plus}: the parabola at x = {c}"),
                );
            }
            let past = wall
                .cut(
                    geom::Line {
                        origin: Point3::new(1.5, 0.0, 0.0),
                        dir: geom::stated_direction(up),
                    },
                    band,
                )
                .unwrap();
            assert!(
                past.is_empty(),
                "plus {plus}: the parabola at x = 1.5 covers nothing, got {past:?}"
            );
        }
    }

    fn a_reversed_spline_wall_crossing_a_rectangle_refuses() {
        use geom_core::spline::KnotVector;
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let (west, east) = (Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
        let parabola = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![west, Point3::new(0.0, 2.0, 0.0), east],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let cap = arc_and_chord(
            &parabola,
            (0.0, 1.0),
            (west, east),
            Vec3::new(0.0, 0.0, 1.0),
            false,
        );
        let key = |n: u64| -> VertexKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let corners = [(0.28, -1.0), (0.34, -1.0), (0.34, 1.0), (0.28, 1.0)]
            .map(|(y, z)| Point3::new(0.5, y, z));
        let ring: Vec<(VertexKey, Point3<f64>)> =
            (0..4).map(|i| (key(10 + i as u64), corners[i])).collect();
        let rectangle = MovedWall {
            face: FaceKey::default(),
            solid: SolidKey::default(),
            origin: corners[0],
            normal: Vec3::new(1.0, 0.0, 0.0),
            edges: (0..4)
                .map(|i| BoundaryEdge {
                    edge: EdgeKey::default(),
                    start: ring[i],
                    end: ring[(i + 1) % 4],
                    curve: EdgeArc::Line,
                })
                .collect(),
            vertices: ring.iter().map(|r| r.0).collect(),
            lo: Point3::new(0.5, 0.28, -1.0),
            hi: Point3::new(0.5, 0.34, 1.0),
        };
        let cap = MovedWall {
            lo: Point3::new(-1.0, 0.0, 0.0),
            hi: Point3::new(1.0, 1.0, 0.0),
            ..cap
        };
        let got = walls_cross(&cap, &rectangle, band).unwrap();
        assert!(
            got.is_some_and(|o| (o - 0.06).abs() < 1e-9),
            "the walls overlap by 0.06, got {got:?}"
        );
    }

    fn the_tilted_cut_reads_a_spiric_on_its_carrier() {
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let (big, small, d) = (2.0_f64, 1.0_f64, 0.5_f64);
        let oval = geom::Curve3::Spiric {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
            offset: d,
        };
        let pi = core::f64::consts::PI;
        let wall = |plus| {
            arc_and_chord(
                &oval,
                (0.0, pi),
                (oval.eval(0.0), oval.eval(pi)),
                Vec3::new(1.0, 0.0, 0.0),
                plus,
            )
        };
        let slack = 4.0 * band.escalate();
        for plus in [true, false] {
            let wall = wall(plus);
            for c in [1.4, 2.0, 2.6] {
                let cos_v = ((c * c + d * d).sqrt() - big) / small;
                let top = small * (1.0 - cos_v * cos_v).sqrt();
                let got = wall
                    .cut(
                        geom::Line {
                            origin: Point3::new(d, c, 0.0),
                            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                        },
                        band,
                    )
                    .unwrap();
                covers_exactly(
                    &got,
                    (0.0, top),
                    slack,
                    &format!("plus {plus}: the oval at y = {c}"),
                );
            }
        }
    }

    pub fn all() -> Vec<(&'static str, fn())> {
        vec![
            (
                "a_cut_beside_a_discs_crest_keeps_its_half_chord",
                a_cut_beside_a_discs_crest_keeps_its_half_chord as fn(),
            ),
            (
                "the_tilted_cut_reads_a_conic_at_its_roots",
                the_tilted_cut_reads_a_conic_at_its_roots as fn(),
            ),
            (
                "a_piece_crossing_answers_past_a_piece_in_band",
                a_piece_crossing_answers_past_a_piece_in_band as fn(),
            ),
            (
                "the_tilted_read_takes_an_adjacent_pair_less_its_common_edge",
                the_tilted_read_takes_an_adjacent_pair_less_its_common_edge as fn(),
            ),
            (
                "the_tilted_read_accepts_a_touch_only_at_a_shared_vertex",
                the_tilted_read_accepts_a_touch_only_at_a_shared_vertex as fn(),
            ),
            (
                "a_corner_on_the_line_counts_once_at_its_own_place",
                a_corner_on_the_line_counts_once_at_its_own_place as fn(),
            ),
            (
                "a_shallow_arc_at_a_corner_is_no_crossing",
                a_shallow_arc_at_a_corner_is_no_crossing as fn(),
            ),
            (
                "only_a_band_deep_overlap_is_a_touch_at_the_corner",
                only_a_band_deep_overlap_is_a_touch_at_the_corner as fn(),
            ),
            (
                "an_arc_that_crosses_the_line_is_cut_beside_its_crossing",
                an_arc_that_crosses_the_line_is_cut_beside_its_crossing as fn(),
            ),
            (
                "an_arc_that_meets_the_line_again_is_read_there",
                an_arc_that_meets_the_line_again_is_read_there as fn(),
            ),
            (
                "the_spline_speed_bound_covers_a_strongly_rational_arc",
                the_spline_speed_bound_covers_a_strongly_rational_arc as fn(),
            ),
            (
                "a_rational_spline_piece_is_read_in_its_control_ball",
                a_rational_spline_piece_is_read_in_its_control_ball as fn(),
            ),
            (
                "a_contact_on_the_line_is_read_from_either_side_in_either_order",
                a_contact_on_the_line_is_read_from_either_side_in_either_order as fn(),
            ),
            (
                "the_tilted_cut_reads_a_spline_on_its_carrier",
                the_tilted_cut_reads_a_spline_on_its_carrier as fn(),
            ),
            (
                "a_reversed_spline_wall_crossing_a_rectangle_refuses",
                a_reversed_spline_wall_crossing_a_rectangle_refuses as fn(),
            ),
            (
                "the_tilted_cut_reads_a_spiric_on_its_carrier",
                the_tilted_cut_reads_a_spiric_on_its_carrier as fn(),
            ),
        ]
    }
}
