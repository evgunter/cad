//! **The material decides the edges where coincident sheets meet on a
//! line** (`crates/topo/README.md`, tier 3: where more than two sheets
//! meet on a line, the material decides the edges, and no face passes
//! through an edge's material wedge). Three operations on the result
//! build what it decides, and the closing also deletes the chart cuts
//! the kernel made for its own reasons (*Closing a cut*, below):
//!
//! - **Parting** ([`part_riders`]) makes two edges of one, where an edge
//!   lies in a face whose material crosses its wedge.
//! - **Merging** ([`merge_slivers`]) makes one edge of two, where a face
//!   of no area runs between them and nothing else lies on their line.
//! - **Closing** ([`close_struts`]) makes no edge of two, where the
//!   result keeps one face on both sides of them.
//!
//! # Parting
//!
//! The join pairs each operand's own faces into an edge. Where an edge of
//! one operand lies in a face of the other and both its faces leave the
//! line on that face's material side (a V-trench whose keel rests on a
//! floor), the result's material about the line is two wedges, each
//! between the face and one of the edge's faces, and the edge as the join
//! leaves it claims the face's empty side as well. [`part_riders`] reads
//! every such edge of the result and builds two coincident distinct
//! edges, face | wall and wall | face, carried by the face as
//!
//! - a zero-area ring, where neither end lies on the face's boundary,
//!   the face a plane;
//! - two faces, where the edge is a closed conic inside a face: its
//!   vertex parts into one per edge, and the circle that bounds the disc
//!   bounds a piece of its own;
//! - a slit of the loop an end lies on, that end parted into one vertex
//!   per wedge;
//! - a slit of the loop a vertex on an end's point lies on, the two
//!   joined ([`Parted::fused`]);
//! - two faces, where both ends lie on one loop of the face: each end
//!   parts or joins, and the face parts along the line.
//!
//! Where the face is parted in two, each ring of it goes to the piece that
//! holds it ([`super::fate::home_whole_rings`]): a hole of the operand's, or the slit that
//! an edge parted earlier left. With the records carried over each parting
//! ([`over_parting`]), the body is one whichever edge is parted first.
//!
//! An end joins rather than parts where it is not the face's own vertex
//! but another on its point, a vertex-vertex record between them. That
//! is where the edge runs on past the face ([`divide`]): the edge, and the
//! face's boundary edge it crosses, a line or a conic, are each divided
//! where the two meet, at a crossing an edge-edge record names, or the
//! edge alone where a vertex-on-edge record puts a corner of the face on
//! it; the record becomes one between the two vertices. An edge lying
//! partly in several faces is divided against all of them at once.
//! Beyond the face the walls the edge runs on between join its two
//! wedges, so the material at the crossing is one cone, and one vertex.
//!
//! The same holds where an edge lying wholly in the face ends at a vertex
//! a record puts on the face's corner: the two vertices' cones are one
//! once the line parts. An end a record puts inside an edge of the
//! face's boundary rests on a vertex there: the boundary edge is divided
//! at the end's point, and the record becomes one between the two
//! vertices ([`rest_on_boundary`]).
//!
//! Where the face's loops pass the vertex an end lies on or joins more
//! than once, a vertex on a wrap edge both of whose halves bound the
//! face, the end parts or joins at the pass whose corner holds the way
//! the edge leaves it ([`pass_into`]). A closed edge whose vertex joins
//! one runs once round the face from one pass to the other: its start
//! joins at the one, and its end parts off at the other as a copy, which
//! divides the face. The material there is two cones, one a wedge's, so
//! the vertex is two.
//!
//! A ring or a slit puts the edge, its twin and their ends on the face's
//! boundary, after the Boolean's carry placed its records: a vertex that
//! rested on the face at an end's point rests on that end now. So every
//! record naming such a face is read again once the parting is built,
//! the face divided into itself and those cells, and lands on each pair
//! whose interiors meet (`[topology.records]`'s carry), except a record
//! naming a parted edge or a divided end, which its twin holds too, by
//! hand ([`over_parting`]). That is done after each parting, before the next
//! edge is read, so that its records name the piece of a face it lies in.
//!
//! A line's two coincident edges on a plane floor are recorded, an
//! edge–edge record (Ev, PR 5967 decision 2) citing what decided the
//! line in the face
//! ([`line_backing`]): its edge-on-face record, or both its ends'
//! placements, since a line's residual on the plane is affine, each end
//! by a vertex-on-face record, a vertex-vertex record to a vertex of the
//! face's loops, or as one of those vertices itself. A vertex that an
//! earlier parting put on the loops keeps the decisions that put it there,
//! whose record the parting dropped as structure ([`Settled`]). A line whose
//! ends are both the face's own vertices, with nothing cited, came in with an
//! operand that holds no record of its touch (a body read from a STEP file):
//! the parting's own row of it is cited, as an arc's is. A line with an end that
//! nothing decides refuses ([`EdgeInFaceGap::Unbacked`]).
//!
//! Where it reads an edge whose material parts it and the parting is not
//! built, the Boolean refuses ([`EdgeInFaceGap`]) rather than leave the
//! one edge: an edge one of whose faces is tangent to the face leaves a
//! cusp per edge, whose reading on a line of coincident edges is not
//! built ([`EdgeInFaceGap::Tangent`]). On a curved face the partings
//! build where, all made, they divide it, each edge's two copies
//! bounding two of its faces; one that leaves a slit or a zero-area ring
//! there, which is not measured, refuses ([`EdgeInFaceGap::CurvedFace`]),
//! as does a division into two pieces of the result that touch only
//! along it, whose curved faces the census does not read
//! ([`EdgeInFaceGap::PartsTouch`]). An arc's
//! two coincident edges, or a line's on a curved floor, are recorded, an
//! edge–edge record citing the parting's own row of the edge lying in
//! the face ([`edge_on_face`]): their ends do not decide their interior.
//! The row names the input edge and the input face whose carriers the
//! reading read, as every row of the op names its inputs' cells; an edge
//! the op minted, on no input edge, refuses
//! ([`EdgeInFaceGap::MintedEdge`]). A line's on a plane cite its ends
//! where those cite anything ([`line_backing`], above). The
//! reading
//! ([`holding`]) finds an edge whose carrier lies on the face's surface,
//! a line on a plane, cylinder or cone, a circle or an ellipse on a
//! plane, a quadric or a torus, and a spline on a plane, where an
//! edge-on-face record names the pair or the face holds a piece of it
//! between the crossings its records name, whatever piece holds its
//! midpoint. Where the carrier's place on the face is not read (a carrier
//! against a spline face, or a spline or spiric carrier, that the face's
//! surface neither holds nor clears along its whole length nor meets at
//! isolated points only, and that is not shown to meet a spline chart
//! along one end at most), an edge anything
//! relates to the face (an end on it, a crossing of its loops, a record
//! of the pair) is taken to lie in it, and refuses where both its faces
//! go into the face's material ([`EdgeInFaceGap::SplineFace`],
//! [`EdgeInFaceGap::CarrierUnread`]). An edge it does not find, one
//! touching the face where no record names it, stays
//! one edge: the result gate's line reading
//! ([`crate::census::line_wedges`]) refuses it where its wedges overlap
//! another edge's on the line, and it ships otherwise.
//!
//! The parting is Euler surgery on the result. `mef` in the wall the
//! edge's plus half runs in mints the second edge, and the two-edge face
//! between them; `kfmrh` makes that face a ring of the floor, or, at an
//! end on the floor's boundary, a `mev_null` parts the end and `kef`
//! merges the two-edge face's loop into the floor's, as the zip parts a
//! pinch (`zip::split_cones`). At a joined end a null joint (`crate::null::NoCarrier::Joint`) fuses
//! the end into the vertex of the floor's loop (`zip::fuse_by_joint`):
//! `mekr` where the two lie on two loops, `mef` where on one, which
//! divides the floor. An end a record puts inside an edge of the floor's
//! boundary is first given that vertex: the boundary edge is split at the
//! end's point ([`rest_on_boundary`]). A closed edge's ring of the floor
//! parts at its one vertex ([`divide_closed`]: `mev_null` across the
//! fan, `kemr`), and `mfkrh` makes the disc's circle a face. A closed
//! edge joined twice at one vertex the floor's loop passes twice joins
//! its start by the fuse, and its end parts off at the other pass as a
//! copy (`mev_null` across the fan from that pass to the twin, `kemr`,
//! `mfkrh`), which divides the floor. The two edges are then described
//! on the faces they bound.
//!
//! # Merging
//!
//! A sliver ([`sliver_halves`]) is a face with no rings whose outline is
//! two distinct straight edges: one segment run twice, a face of no area,
//! so no sheet. The join leaves one where it cuts a face flush with the
//! other operand along two coincident edges and keeps the piece between
//! them: across a slit whose face the other solid glues away
//! (`join::fold_record`, `join::resolve_roles_geometric`), and
//! along a pinch line two operands' faces meet on. [`merge_slivers`]
//! runs in the output stage, after the coplanar merge. Where no other
//! edge lies along the sliver's line, the only sheets there are the two
//! faces beyond its edges, and they pair into one edge between them:
//! `kef` kills one edge with the sliver, and the other is described on
//! the two faces. A sliver whose line holds another edge is left for the
//! result gate, whose line reading refuses its overlapping wedges.
//!
//! # Closing
//!
//! Merging's mirror: where the result keeps a slit's face F on both
//! sides of the slit's line and drops both walls, F continues across the
//! line, a half-turn of material about it, and no edge lies there. The
//! zip glues F's half of each of the slit's two edges to the other
//! operand's section strut along the line (`zip::kill_pair`), so the
//! strut survives with F on both sides and a free end that bounds
//! nothing. [`close_struts`] runs in the output stage, before the
//! coplanar merge, whose entry gate refuses a strut, and deletes the
//! struts the zip reported, and its seam edges, that F lies on both
//! sides of, each with its free end, a ring closed whole with its lone
//! vertex too ([`crate::strut`], the delete the merge runs on its own
//! dangling seam edges). Where the slit runs on past both ends of the
//! stretch the other operand fills, the edge F lies on both sides of
//! there has no free end: it is no strut but a stretch of the slit
//! closed across, and deleting it parts the slit's loop in two (`kemr`,
//! [`part_mid_slit`]). F's region is unchanged by each step. A strut
//! the zip kept between two walls is a reflex edge of the result, and
//! stays.
//!
//! # Closing a cut
//!
//! A cut the kernel makes for its own reasons is no edge of the result:
//! a wall keeps the cuts its author wrote, and the kernel adds none
//! (`docs/DESIGN.md`, `[edges]`).
//! The sphere cut-ins (`ops::apply_cut_ins`) cut a face along its chart's
//! meridian through a section circle no edge reaches, so that the
//! re-entered op's crossing layer meets the circle, and the re-entered op
//! is handed each cut (`ops::Pass::CutIn`). The output stage reads
//! every edge of the result split off one ([`CutRoots`]) and
//! [`close_cuts`] deletes each, after the struts and before the
//! coplanar merge: `kef` where it lies between two faces, `kev` where an
//! end dangles, and `kemr` where one face lies on both sides and neither
//! end is free, which leaves the section circle a ring of the face
//! ([`part_cut`]). Each step leaves the face's region as it was, so the
//! face is the cut face again, its own seam or wrap edge kept, and the
//! edge join then removes the circle's crossings.

use geom_brep::variety::{Piece, Variety};
use std::collections::{BTreeMap, BTreeSet};

use geom_brep::curve_pair::{Hit, MeetFault, MeetKind, Span, SpanEnd, meet};
use geom_core::ladder::{Aborts, Refusal, climb_any};
use geom_core::{Band, Decide, Margin, Point3, Real, Sign, Tol};

use super::ops::{
    CrossingOf, DoorInBand, OpContacts, PieceRead, ReadBack, VertexContact, piece_reading,
};
use super::refusal_routes::AskedReading;
use super::{BooleanDecision, BooleanError, Coincide, DeclarationRead};
use crate::Cell;
use crate::body::Body;
use crate::coincidence::{Cited, Cites};
use crate::contact_records::{Contact, ContactKind, ContactPairError, ContactRecords};
use crate::contain::ContainError;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::euler::{FaceSurface, MefSite, MevSite, NewCurve};
use crate::lineage::{Fusions, LineageRows};
use crate::live::proven;
use crate::rows::SlitRead;

/// Why an edge of the result lying in one of its faces is not parted
/// ([`BooleanError::EdgeInFace`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// Every case is a construction gap with no lever but the kernel's own
/// defects ([`EdgeInFaceGap::is_defect`]): nothing a person does differs
/// by case, and the refusal's sentence names it. A Rust caller
/// can already name and match it, since `pncad` re-exports `topo`
/// whole.
///
/// **The falsifier is a caller that acts on the case by itself**: a
/// driver that moves an end off the face's boundary when it reads
/// [`EdgeInFaceGap::EndOnBoundary`], say. Then carry it and delete this
/// paragraph and the disposition row with it.
#[derive(Clone, Debug, PartialEq)]
pub enum EdgeInFaceGap {
    /// The face the edge lies in has no normal at its carrier's foot of
    /// the edge's midpoint, or one of the edge's own faces none at the
    /// midpoint, to read the side by. Among the edge's own faces, an
    /// approximating one has none, nor has a spline one but where the face
    /// is a plane and the edge a side of the spline's chart
    /// ([`spline_wall_inside`]).
    NoNormal,
    /// One of the edge's faces is tangent to the face along the line,
    /// so each of the two edges would bound a cusp, a wedge of no angle
    /// (D1's doubled cusp), whose reading on a line of coincident edges
    /// is not built.
    Tangent,
    /// One of the edge's own faces, a spline wall, is not shown to keep to
    /// one side of the face all along the edge: its control points beside the
    /// edge stand on both ([`spline_wall_inside`]). The wall may turn, or it
    /// may keep to one side and only its control points not
    /// (`work/sectarms/a-wall-that-keeps-to-one-side-refuses-by-its-control-points.md`).
    SideTurns,
    /// The face is no plane, and the partings in it, all made, leave a
    /// slit or a zero-area ring there rather than divide it: the edge's
    /// two copies bound one face. A slit meshes (the chart lane takes a
    /// face that passes one point at two vertices); a zero-area ring is
    /// not measured by the curved mass-properties lane
    /// (`work/nearpoint/a-zero-area-ring-in-a-cylinder-face-measures-degenerate.md`).
    /// It retires when that row closes: the parting itself builds there.
    CurvedFace,
    /// Which side of a closed edge inside the face the disc it parts off
    /// lies on is not read: a side reads zero within the band (an edge
    /// no larger than the band's order, or an outline vertex on the
    /// edge's plane), or the face is a torus, which the edge's plane cuts
    /// in more than the edge ([`disc_loop`]).
    DiscSide,
    /// The parting divides a curved face between two pieces of the
    /// result that touch only along its two edges, and the census does
    /// not read whether curved faces of two pieces touch
    /// (`work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md`).
    PartsTouch,
    /// The face is a spline whose chart the curve × face table's arm does
    /// not read meeting the edge's carrier at isolated points only, nor is
    /// it shown to meet it along one end at most: whether the chart holds a
    /// piece of the carrier is not read
    /// ([`carrier_on_surface`]).
    SplineFace,
    /// The edge's carrier is not certified off the face's surface over its
    /// whole length, and nothing reads it on: the carrier is a spline
    /// that no plane holds all of or a spiric, or the surface a spindle
    /// sheet, against which no carrier is read, or the pair's pose has no
    /// closed form that the band holds. Whether it lies in the face along
    /// some piece is not read ([`carrier_on_surface`]).
    CarrierUnread,
    /// An end the parting would divide into one vertex per wedge touches
    /// an edge's interior, and the census does not read that touch at
    /// the copies.
    DividedEndTouched,
    /// An end of the edge lies on the face's loops more than once and
    /// which pass it leaves into is not read ([`pass_into`]), or two
    /// partings at one edge left it on neither's floor ([`floors`]).
    Shared,
    /// The edge's faces go into the material of two faces that it lies in,
    /// wholly in one of them, so the material of the two overlaps along it.
    /// No Boolean result holds that: a kernel defect.
    MaterialOverlaps,
    /// The edge lies in the face along part of its length and runs on
    /// past the face's boundary, and no record names a crossing of the
    /// two, or one names an edge of the boundary the edge meets other
    /// than once ([`divide`]). Or the edge crosses the boundary at the
    /// middle of a piece, where no record names the crossing, and the
    /// face holds the piece halfway from there to one of its ends
    /// ([`holding`], which samples no other point).
    Unrecorded,
    /// A record names a crossing of the edge with an edge of the face's
    /// boundary whose meeting with it the curve-pair reader does not
    /// settle in closed form or by its walk ([`divide`]).
    CrossedCurve,
    /// A record names an edge of the face's boundary on the edge's own
    /// carrier, so the two run along each other rather than cross.
    Overlap,
    /// A record names two of the edges [`divide`] divides, as other than a
    /// crossing of them, so which of their pieces hold it is not read; or the
    /// vertex that a record rests on a divided edge reads off its inside.
    Unplaced,
    /// Two crossings of the face's boundary, or a crossing and a vertex
    /// resting on the edge, lie at one point along the edge, which
    /// [`divide`] would divide it at once.
    AtACrossing,
    /// No edge-on-face record names the line in the face, and an end of it is
    /// neither on the face's loops nor put on the face by a record
    /// ([`line_backing`]), so nothing decides its two copies one locus. No
    /// suite reaches it, and such a line is a defect of the records it was read
    /// by; it is pinned only at [`line_backing`]'s own reading.
    Unbacked,
    /// The edge lies on no edge of the op's inputs: the op minted it in
    /// an operand's clone (a chord or a section edge the insertion
    /// minted), so the parting's row of it in the face has no input cell
    /// to name it by ([`crate::coincidence`]). No suite reaches it, and
    /// it is plausibly unreachable from operands at rest: such an edge
    /// lying in a third face is three faces of the two operands meeting
    /// along one line.
    MintedEdge,
    /// The edge, or the face it lies in, reads back to no cell of the
    /// op's inputs, and the op minted no such edge in an operand's
    /// clone: a later stage minted it on an input cell along a lineage
    /// the parting's reading does not follow. A kernel defect.
    LineageUnread,
    /// An end of the edge touches the face's boundary inside one of its
    /// edges, and the parting does not divide that edge there
    /// ([`rest_on_boundary`]): several records put the end on the
    /// boundary, the end's point reads off the edge's interior, or the
    /// edge is one an earlier parting made; or the edge's own end meets
    /// the boundary there and no record rests it ([`crossing_named`]).
    EndOnBoundary,
    /// Both ends of the edge lie on one hole of the face, which the
    /// parting would divide into a hole and a piece of face.
    Pocket,
    /// The edge's two faces leave the line on opposite sides of the
    /// face: the face crosses the edge's material, which no Boolean
    /// result holds. A kernel defect.
    Crossed,
    /// A cell the parting minted, the edge's twin or a divided end's
    /// copy, is incident to the cell a record of its original names, so
    /// the twin cannot hold the record. The parting never makes that: a
    /// kernel defect.
    TwinIncident,
    /// A piece of an edge [`divide`] left is read again as running past
    /// the face it was divided against. The division drops the
    /// edge-on-face record that read so, and the pieces' ends lie on the
    /// face by records or not at all: a kernel defect.
    Redivided,
    /// A point [`divide`] divided the edge at, where it meets the face's
    /// boundary, bounds no piece of it read as lying in the face: the
    /// edge touches a corner of the face from outside, say, which a
    /// vertex-on-edge record names as it names a crossing.
    Unjoined,
    /// The containment door does not place the midpoint of a piece of
    /// the edge, whose carrier lies on the face's surface, against the
    /// face's region: its refusal, carried whole, or `None` where a
    /// curved face's region gives no verdict.
    Unread(Option<ContainError>),
}

impl EdgeInFaceGap {
    /// Whether the case is the kernel's own defect rather than a
    /// parting not built: no Boolean result holds it.
    pub const fn is_defect(&self) -> bool {
        matches!(
            self,
            Self::Crossed
                | Self::MaterialOverlaps
                | Self::TwinIncident
                | Self::Redivided
                | Self::LineageUnread
        )
    }

    /// The words a refusal says it in: after "where" for a construction
    /// gap, after "and" for a defect.
    pub(super) const fn words(&self) -> &'static str {
        match self {
            Self::NoNormal => {
                "the face has no normal at its carrier's foot of the edge's midpoint, or one of \
                 the edge's own faces none (a spline face the edge does not bound along a side \
                 of its chart, or beside a curved face, among them), to read the side by"
            }
            Self::Shared => {
                "an end of the edge lies on the face's boundary more than once and the pass it \
                 leaves into is not read, or two faces are parted at the one edge"
            }
            Self::MaterialOverlaps => {
                "the edge's faces go into the material of two faces it lies in, wholly in one of \
                 them"
            }
            Self::Tangent => {
                "one of the edge's faces is tangent to the face along it, so each of the two \
                 edges would bound a cusp, which the reading of a line of coincident edges does \
                 not cover"
            }
            Self::SideTurns => {
                "one of the edge's faces, a spline wall, is not shown to leave the edge to one \
                 side of the face all along it"
            }
            Self::CurvedFace => {
                "the parting would leave a slit or a zero-area ring in the curved face rather than \
                 divide it, and a zero-area ring in a curved face is not measured \
                 (`work/nearpoint/a-zero-area-ring-in-a-cylinder-face-measures-degenerate.md`)"
            }
            Self::DiscSide => {
                "which side of the closed edge lying in the face the disc it bounds lies on reads \
                 within the band, or the face is a torus"
            }
            Self::PartsTouch => {
                "the parting divides the curved face between two pieces of the result that touch \
                 only along it, and whether curved faces of two pieces touch is not read"
            }
            Self::SplineFace => {
                "the face is a spline, and whether its chart holds a piece of the edge's carrier \
                 is not read"
            }
            Self::CarrierUnread => {
                "the edge's carrier is not read on or off the face's surface along its length"
            }
            Self::DividedEndTouched => {
                "an end the parting would divide touches an edge, which the census does not read \
                 at the end's copies"
            }
            Self::Unrecorded => {
                "the edge runs on past the face's boundary and no record names where it crosses it"
            }
            Self::CrossedCurve => {
                "the edge crosses the face's boundary at an edge whose meeting with it is not read"
            }
            Self::Overlap => "the edge runs along an edge of the face's boundary",
            Self::Unplaced => {
                "a record names the edge, or an edge of the face's boundary it crosses, in a way \
                 that puts it on none of the pieces the parting would divide it into"
            }
            Self::AtACrossing => {
                "two of the points the edge would be divided at, where it crosses the face's \
                 boundary or where a vertex rests on it, lie at one point"
            }
            Self::MintedEdge => {
                "the edge is one the operation minted, on no edge of its inputs, so the row of it \
                 lying in the face names no cell the operation read"
            }
            Self::LineageUnread => {
                "the edge or the face reads back to no cell of the operation's inputs along the \
                 lineage the parting follows"
            }
            Self::EndOnBoundary => {
                "an end of the edge touches the inside of an edge of the face, and that edge is \
                 not divided there: more than one record puts the end on the face's boundary, \
                 or none rests it there, the end reads off the edge's interior, or the edge is \
                 one an earlier parting made"
            }
            Self::Pocket => "both ends of the edge lie on one hole of the face",
            Self::Unbacked => {
                "no record puts the edge in the face, and an end of it is neither on the face's \
                 boundary nor put in the face by a record"
            }
            Self::Crossed => "the edge's faces leave the line on opposite sides of the face",
            Self::TwinIncident => {
                "a cell the parting minted is incident to the cell a record of its original \
                 names"
            }
            Self::Redivided => {
                "a piece of the edge, divided where it crosses the face's boundary, is read \
                 again as running past the face"
            }
            Self::Unjoined => {
                "a point it is divided at, where it meets the face's boundary, bounds no piece of \
                 it lying in the face"
            }
            Self::Unread(_) => {
                "the face's region does not place the midpoint of a piece of the edge, whose \
                 carrier lies on the face's surface"
            }
        }
    }
}

/// One vertex a parting made of an end it divided ([`Parted::copies`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct EndCopy {
    /// The vertex made.
    pub(super) copy: VertexKey,
    /// The end it copies.
    pub(super) end: VertexKey,
    /// How many of the parting's own fusions ([`Parted::fused`]) came
    /// before it.
    pub(super) after: usize,
}

/// One edge the material parted ([`part_riders`]).
#[derive(Clone, Debug)]
pub(super) struct Parted {
    /// The edge as the join left it, now face | one wall.
    pub(super) kept: EdgeKey,
    /// Its coincident twin, face | the other wall.
    pub(super) minted: EdgeKey,
    /// The face it lay in.
    pub(super) face: FaceKey,
    /// The face the parting divided off `face`, where both ends lay on
    /// its boundary.
    pub(super) divided: Option<FaceKey>,
    /// The edge's ends, each joined end as the vertex it joined.
    pub(super) ends: (VertexKey, VertexKey),
    /// Each end the parting divided: one vertex per wedge, on the end's
    /// point key.
    pub(super) copies: Vec<EndCopy>,
    /// Each end the parting joined to the vertex of the face's loop on
    /// its point, as `(dead, kept)`.
    pub(super) fused: Fusions,
}

/// The operands `[a, b]` of `op` whose own material its result is made of. The
/// walls that a cut's tool leaves bound the target's, so two solids of the tool
/// bound one material there.
pub(super) fn kept_material<T: geom_core::Real>(
    op: super::BooleanOp,
    [a, b]: [&Body<T>; 2],
) -> [Option<&Body<T>>; 2] {
    [Some(a), (op != super::BooleanOp::Subtract).then_some(b)]
}

/// **Whether `edge` and `face` can bound one material**, which alone can part
/// the edge there. They do not where they are on two shells, each of another
/// solid of one operand of `kept`, as `read_back` takes them to it: an operand
/// may hold two solids that overlap, and an edge of one with its walls inside
/// the other is each solid's own boundary. Two of one shell are one material
/// whatever they came from, and so may be two of two operands. An edge where a
/// wall of one operand meets one of the other's may bound the face's material
/// with either, so both are asked.
fn of_one_material<T, F>(
    body: &Body<T>,
    (read_back, kept): (&ReadBack<F>, [Option<&Body<T>>; 2]),
    edge: EdgeKey,
    face: FaceKey,
) -> bool
where
    T: geom_core::Real,
    F: Fn(Cell) -> Result<super::ops::End, super::ops::Unspelled>,
{
    let Some(edge) = body.get_edge(edge) else {
        return true;
    };
    let walls = [edge.he_plus, edge.he_minus].map(|he| body.face_of_half_edge(he));
    let shell = |f| body.get_face(f).map(|f| f.shell);
    let of = |f| match read_back.input_end(Cell::Face(f)) {
        Ok((operand, Cell::Face(own))) => {
            let solid = kept[operand.index()]?.solid_of_face(own)?;
            Some((operand, solid))
        }
        _ => None,
    };
    let with = |wall| {
        shell(wall) == shell(face)
            || match (of(wall), of(face)) {
                (Some((x, p)), Some((y, q))) => x != y || p == q,
                _ => true,
            }
    };
    walls.into_iter().any(|wall| wall.is_none_or(with))
}

/// **Parts every edge of `body` lying in one of its faces whose material
/// both of the edge's faces leave the line into**, and returns the
/// records that hold after it: the edge-on-face and vertex-on-face
/// records the parting makes structure are dropped, and the edge and
/// its twin, two coincident lines, are recorded edge–edge, citing the
/// decisions that put the line in the face ([`line_backing`]), those that an
/// earlier parting made structure among them ([`Settled`]); a record of a joined end is its
/// kept vertex's, a record of the edge, or of an end it divides, is held
/// by the twin too, and any other record naming a face the parting rode
/// in is read again on what it left of the face, before the next edge is
/// read ([`over_parting`]). Each
/// cell it mints is written into the op's read-back `read_back`
/// ([`ReadBack::minted_edge`], [`ReadBack::minted_face`]), which reads it
/// as the cell it was minted from from then on.
///
/// An edge lies in a face `f` it does not bound where its carrier lies
/// on `f`'s surface and an edge-on-face record names the pair, or `f`
/// holds a piece of it between the crossings of `f`'s loops its records
/// name ([`riders`], [`holding`]). One that runs on past `f`, or whose
/// records name a crossing, is divided where it crosses `f`'s boundary
/// first ([`divide`]), and its pieces read again. An edge whose faces both
/// leave the line on `f`'s empty side touches `f` from outside its wedge,
/// and stays one edge in contact with it. So does an edge of one solid that
/// lies in a face of another it overlaps ([`of_one_material`]): `kept` is each
/// operand whose solids' own material the result is made of
/// ([`kept_material`]).
///
/// # Errors
///
/// [`BooleanError::Escalated`] where a reading is in band;
/// [`BooleanError::EdgeInFace`] where the parting is not built
/// ([`EdgeInFaceGap`]); the Euler operators',
/// the splits' and the re-description's refusals.
pub(super) fn part_riders<T, F>(
    body: &mut Body<T>,
    (contacts, points): (&OpContacts, &BTreeMap<VertexKey, Point3<T>>),
    (rows, read_back): (&mut Vec<crate::Coincidence>, &mut ReadBack<F>),
    kept: [Option<&Body<T>>; 2],
    band: Band,
    tol: Tol,
) -> Result<Partings, BooleanError>
where
    T: Decide + crate::props::AtRestPolicy,
    F: Fn(Cell) -> Result<super::ops::End, super::ops::Unspelled>,
{
    read_back.debug_every_cell_reads_back(body);
    let mut parted = Vec::new();
    // Every edge read so far, parted or not.
    let mut read: BTreeSet<EdgeKey> = BTreeSet::new();
    // The records as the divisions and the partings so far leave them:
    // each crossing a vertex-vertex record between its two vertices, and
    // each record of a parting's cells on the cells it left
    // ([`over_parting`]).
    let mut records = contacts.records().clone();
    // Each vertex a division made where vertices had stood, with those.
    let mut stood: Vec<(VertexKey, Vec<VertexKey>)> = Vec::new();
    // Each piece a division left, with the face it was divided against.
    let mut pieces: BTreeSet<(EdgeKey, FaceKey)> = BTreeSet::new();
    // Each crossing's vertex on the edge a division divided, with the
    // edge and the face it ran past: each is joined by a parting.
    let mut crossings: Vec<(VertexKey, EdgeKey, FaceKey)> = Vec::new();
    let mut fused = Fusions::new(LineageRows::Fusions);
    // Each parting's two coincident edges, the face it lay in, and what
    // backs them.
    let mut coincident: Vec<(EdgeKey, EdgeKey, FaceKey, Cites)> = Vec::new();
    // What put each parted edge's ends on the face it lay in.
    let mut settled = Settled::default();
    // Each parting in a curved face: its two edges and the face's surface.
    let mut curved: Vec<(EdgeKey, EdgeKey, crate::geometry::SurfaceKey)> = Vec::new();
    // Read again after each parting: a parting that divides a face
    // gives one of its pieces a new key, which a later edge lying in
    // that piece is read against, by records that name it.
    while let Some((edge, faces)) = riders(body, &records, band)?
        .into_iter()
        .find(|(e, _)| !read.contains(e))
    {
        read.insert(edge);
        let mut parting = Vec::new();
        for LiesIn { face, held } in faces {
            if !of_one_material(body, (read_back, kept), edge, face) {
                continue;
            }
            if let Some(tangent) = walls_inside(body, edge, face, band)? {
                parting.push((face, tangent, held.divides, held.lies));
            }
        }
        let (face, flat, divides, lies) = match parting[..] {
            [] => continue,
            [one] => one,
            // Pieces of the edge lie in several faces, across their
            // boundaries: divided against all of them at once, its pieces
            // are read again.
            [first, ..] if parting.iter().all(|&(_, _, divides, _)| divides) => first,
            // Wholly in one of several: beside the edge there, material
            // lies behind that face and behind another, on the side both
            // the edge's faces take, so the two overlap. A result holds no
            // such pair, and a face that does not hold the edge is not
            // among these: the records name each piece of a face that an
            // earlier parting divided ([`over_parting`]).
            [(face, ..), ..] => {
                return Err(BooleanError::EdgeInFace {
                    edge,
                    face,
                    gap: EdgeInFaceGap::MaterialOverlaps,
                });
            }
        };
        let refused = |gap| BooleanError::EdgeInFace { edge, face, gap };
        if flat {
            return Err(refused(EdgeInFaceGap::Tangent));
        }
        if divides {
            if pieces.contains(&(edge, face)) {
                return Err(refused(EdgeInFaceGap::Redivided));
            }
            let against: Vec<FaceKey> = parting.iter().map(|&(f, ..)| f).collect();
            let division = divide(
                body,
                (&mut records, contacts, points),
                edge,
                &against,
                band,
                tol,
            )?;
            for &row in &division.minted {
                read_back.minted_edge(row)?;
            }
            pieces.extend(
                division
                    .pieces
                    .iter()
                    .flat_map(|&piece| against.iter().map(move |&f| (piece, f))),
            );
            for c in &division.crossings {
                stood.extend(c.stood(edge));
            }
            crossings.extend(division.crossings.iter().map(|c| (c.on_edge, edge, face)));
            // The edge's key holds its first piece, read again with the
            // others.
            read.remove(&edge);
            continue;
        }
        let (start, end) = crate::query::edge_ends(body, edge);
        for v in [start, end] {
            if touches_boundary_between(body, &records, v, face) {
                let made: BTreeSet<EdgeKey> = parted
                    .iter()
                    .flat_map(|p: &Parted| [p.kept, p.minted])
                    .collect();
                let piece =
                    rest_on_boundary(body, &mut records, (v, face), &made, refused, band, tol)?;
                read_back.minted_edge(piece)?;
            }
        }
        if [start, end]
            .into_iter()
            .any(|v| on_face_loops(body, face, v) && touches_an_edge(&records, v))
        {
            return Err(refused(EdgeInFaceGap::DividedEndTouched));
        }
        let mut joined = Vec::new();
        for v in [start, end] {
            if on_face_loops(body, face, v) {
                continue;
            }
            match joins(body, &records, v, face)[..] {
                [] => {}
                [w] => joined.push((v, w)),
                _ => return Err(refused(EdgeInFaceGap::Shared)),
            }
        }
        let floor = proven(&body.faces, face, EntityId::Face).surface;
        let curved_floor = !matches!(
            body.proven_face(face).expect_described(),
            geom::Surface::Plane { .. }
        );
        let ends = [start, end].map(|v| {
            let on_loops = |v| on_face_loops(body, face, v);
            end_backing(&records, v, face, &joined, on_loops, &settled.on(v, floor))
        });
        // The edge's two coincident edges are recorded (Ev, PR 5967
        // decision 2), citing what decided the edge in the face, read
        // before the parting divides it. By the floor's kind:
        // - on a plane, a line's residual is affine, so its edge-on-face
        //   record or both its ends' placements decide it
        //   ([`line_backing`]), and where those are the face's own vertices
        //   and cite nothing, the parting's own row of it does;
        // - an arc, or a line on a curved floor, is not decided by its
        //   ends: the parting's own row of it ([`edge_on_face`]), with an
        //   edge-on-face record of it where one names it.
        let own = || {
            // The row's cells: the input edge and face whose carriers the
            // reading read ([`super::ops::output_input_end`]), each read
            // as the cell of the body as it came in that it was minted
            // from.
            let unspelled = |why| {
                refused(match why {
                    super::ops::Unspelled::Minted => EdgeInFaceGap::MintedEdge,
                    super::ops::Unspelled::Lineage => EdgeInFaceGap::LineageUnread,
                })
            };
            let on_edge = read_back.input_end(Cell::Edge(edge)).map_err(unspelled)?;
            // Only an edge reads as minted (the ledger's incidence lists
            // the clone's edges), so a face read back to none is a
            // lineage gap.
            let on_face = read_back
                .input_end(Cell::Face(face))
                .map_err(|_| refused(EdgeInFaceGap::LineageUnread))?;
            Ok::<_, BooleanError>(Backed::Own {
                spelled: super::ops::spell(
                    [on_edge, on_face],
                    &[],
                    crate::Relation::OnCarrier,
                    |end| (end, None),
                )?,
                recorded: records
                    .rows()
                    .iter()
                    .filter(|r| r.record.cells() == [Cell::Edge(edge), Cell::Face(face)])
                    .map(|r| r.cites.clone())
                    .collect(),
            })
        };
        let backed = if crate::census::edge_is_line(body, edge) && !curved_floor {
            match line_backing(&records, edge, face, &ends) {
                Placing::Cited(cites) => Backed::Ends {
                    cites,
                    along: Cites::of(
                        naming(&records, Cell::Edge(edge), Cell::Face(face))
                            .flat_map(|r| r.cites.iter()),
                    ),
                },
                Placing::Uncited => own()?,
                Placing::Undecided => return Err(refused(EdgeInFaceGap::Unbacked)),
            }
        } else {
            own()?
        };
        let p = part(body, edge, face, &joined, band, tol)?;
        read_back.minted_edge((p.parted.minted, edge))?;
        if let Some(divided) = p.parted.divided {
            read_back.minted_face((divided, face))?;
        }
        // Read once every parting is made: a slit one makes in a curved
        // face, a later one ending on it may close into a division.
        if curved_floor {
            curved.push((p.parted.kept, p.parted.minted, floor));
        }
        let kept = p.parted.kept;
        // What cites the edge in the face, and of that what is about the edge
        // and not about one of its ends.
        let (cites, along) = match backed {
            Backed::Ends { cites, along } => (cites, along),
            Backed::Own { spelled, recorded } => {
                let line = crate::census::edge_is_line(body, kept);
                let row = edge_on_face(spelled, lies, line, rows);
                let cites = recorded
                    .iter()
                    .fold(Cites::decided(row), |all, c| all.union(c));
                (cites.clone(), Some(cites))
            }
        };
        // An end that no decision of its own puts on the face lies there by the
        // edge's, and one that is the face's own vertex by none.
        let placed = ends.map(|end| match end {
            Placing::Cited(own) => Some(own),
            Placing::Uncited => None,
            Placing::Undecided => along.clone(),
        });
        coincident.push((kept, p.parted.minted, face, cites));
        fused.extend(&p.parted.fused)?;
        settled.put(p.parted.ends, floor, placed);
        records = over_parting(body, &records, &p.parted, band)?;
        parted.push(p.parted);
    }
    // A slit or a zero-area ring in a curved face is not measured
    // (`work/nearpoint/a-zero-area-ring-in-a-cylinder-face-measures-degenerate.md`):
    // the partings there build only where, all made, the two edges of
    // each bound two faces of its surface, which the face is divided into.
    for &(kept, minted, surface) in &curved {
        let [a, b] = floors(body, [kept, minted], surface)?;
        if a == b {
            return Err(BooleanError::EdgeInFace {
                edge: kept,
                face: a,
                gap: EdgeInFaceGap::CurvedFace,
            });
        }
    }
    // A crossing no parting joined leaves two vertices where the material
    // is one cone. A division's crossing is joined by the parting of a
    // later piece, so it is checked here, once every parting is made. An
    // end rested on a boundary edge is not listed: the parting of its own
    // edge joins it in the same pass, since `joins` finds the vertex the
    // rest made on the face's loop, and `part` fuses the two or refuses.
    if let Some(&(_, edge, face)) = crossings.iter().find(|&&(v, ..)| fused.get(v).is_none()) {
        return Err(BooleanError::EdgeInFace {
            edge,
            face,
            gap: EdgeInFaceGap::Unjoined,
        });
    }
    if parted.is_empty() {
        read_back.debug_every_cell_reads_back(body);
        return Ok((parted, records, stood));
    }
    let worklist: Vec<EdgeKey> = parted.iter().flat_map(|p| [p.kept, p.minted]).collect();
    crate::describe::describe_edges(body, worklist, &[], band, tol)
        .map_err(super::ops::of_describe)?;
    let shells: Vec<crate::entity::ShellKey> = body
        .solids()
        .flat_map(|(_, solid)| solid.shells.clone())
        .collect();
    for shell in shells {
        body.movefac(shell)?;
    }
    // A curved face divided between two pieces of the result that touch
    // only along the parting: the census does not read whether curved
    // faces of two pieces touch.
    for &(kept, minted, surface) in &curved {
        let pieces = floors(body, [kept, minted], surface)?;
        let [a, b] = pieces.map(|f| proven(&body.faces, f, EntityId::Face).shell);
        if a != b {
            return Err(BooleanError::EdgeInFace {
                edge: kept,
                face: pieces[0],
                gap: EdgeInFaceGap::PartsTouch,
            });
        }
    }
    for (a, b, face, cites) in coincident {
        // The twin the parting minted bounds the floor and the other
        // wall, between the kept edge's ends or their copies: never the
        // kept edge itself nor incident to it, as for every other twin.
        let contact = Contact::new(body, Cell::Edge(a), Cell::Edge(b)).map_err(|_| {
            BooleanError::EdgeInFace {
                edge: a,
                face,
                gap: EdgeInFaceGap::TwinIncident,
            }
        })?;
        records.push(Cited::new(contact, cites));
    }
    read_back.debug_every_cell_reads_back(body);
    Ok((parted, records, stood))
}

/// The face of `surface` each of `edges`, an edge a parting left, bounds
/// beside its wall: the floor, or the piece of it a division left.
///
/// # Errors
///
/// [`EdgeInFaceGap::Shared`] where an edge bounds no face of `surface`:
/// the pass made another parting at it, and its floor is on another's
/// side.
fn floors<T: Decide>(
    body: &Body<T>,
    [kept, minted]: [EdgeKey; 2],
    surface: crate::geometry::SurfaceKey,
) -> Result<[FaceKey; 2], BooleanError> {
    let floor = |edge| {
        let d = proven(&body.edges, edge, EntityId::Edge);
        let [plus, minus] = [d.he_plus, d.he_minus].map(|he| body.face_of_linked(he));
        [plus, minus]
            .into_iter()
            .find(|&f| proven(&body.faces, f, EntityId::Face).surface == surface)
            .ok_or(BooleanError::EdgeInFace {
                edge,
                face: plus,
                gap: EdgeInFaceGap::Shared,
            })
    };
    Ok([floor(kept)?, floor(minted)?])
}

/// **What put a vertex on a face's loops**: the decisions an earlier
/// parting made structure when it put the vertex there ([`part_riders`]).
/// The record that cited them is dropped with it, so a line that ends there
/// reads them here and not among the records.
///
/// An entry says that the decisions put the vertex on the surface, by the
/// surface's stored key, which every piece of a divided face keeps and which is
/// never compared by its values. It does not say on whose boundary the vertex
/// is: two faces that are no pieces of one may lie on one surface, and only a
/// face's own loops say that the vertex is on them. So an entry is read only
/// for a vertex of the face's loops ([`end_backing`]).
///
/// **An entry is of its own vertex alone.** An end is there by its own
/// decisions; without any, by those of the edge as a whole, an edge-on-face
/// record's or the parting's own row's; and never by the other end's. A vertex that
/// was the face's own has no entry: no decision put it there. Nor has a copy that a
/// parting made of the vertex, or the vertex that it is joined to later: a line
/// that ends there cites what else decides it, or takes the parting's own row
/// ([`Placing::Uncited`]).
#[derive(Default)]
struct Settled(Vec<(VertexKey, crate::geometry::SurfaceKey, Cites)>);

impl Settled {
    /// The decisions that put `v` on the loops of a face of `surface`.
    fn on(&self, v: VertexKey, surface: crate::geometry::SurfaceKey) -> Vec<&Cites> {
        self.0
            .iter()
            .filter(|&&(w, s, _)| (w, s) == (v, surface))
            .map(|(.., cites)| cites)
            .collect()
    }

    /// After a parting that put `ends` on the loops of a face of `surface`, by
    /// the decisions `placed`, an end each: `None` for one that was the face's own.
    fn put(
        &mut self,
        ends: (VertexKey, VertexKey),
        surface: crate::geometry::SurfaceKey,
        placed: [Option<Cites>; 2],
    ) {
        let ends = [ends.0, ends.1].into_iter().zip(placed);
        self.0
            .extend(ends.filter_map(|(v, cites)| Some((v, surface, cites?))));
    }
}

/// The records of the pair `x`, `y`, in either order.
fn naming(records: &ContactRecords, x: Cell, y: Cell) -> impl Iterator<Item = &Cited<Contact>> {
    records.rows().iter().filter(move |r| {
        let [p, q] = r.record.cells();
        (p, q) == (x, y) || (p, q) == (y, x)
    })
}

/// **Whether the end `v` of a line is decided on `face`, and by what**: by a
/// vertex-on-face record, by a vertex-vertex record (`joined`, as
/// `(end, vertex)`) to a vertex itself on the face's loops or on a
/// vertex-on-face record, or as a vertex of the face's own loops
/// (`on_loops`), with the decisions that put it there where an earlier
/// parting did (`settled`). A vertex off the loops takes nothing from `settled`.
fn end_backing(
    records: &ContactRecords,
    v: VertexKey,
    face: FaceKey,
    joined: &[(VertexKey, VertexKey)],
    on_loops: impl Fn(VertexKey) -> bool,
    settled: &[&Cites],
) -> Placing {
    let on_face = |v: VertexKey| naming(records, Cell::Vertex(v), Cell::Face(face));
    let tied = joined
        .iter()
        .filter(|&&(end, w)| end == v && (on_loops(w) || on_face(w).next().is_some()))
        .flat_map(|&(end, w)| naming(records, Cell::Vertex(end), Cell::Vertex(w)));
    let own = on_loops(v);
    let settled = if own { settled } else { &[] };
    let cites = on_face(v)
        .chain(tied)
        .map(|r| &r.cites)
        .chain(settled.iter().copied())
        .flat_map(Cites::iter);
    match Cites::of(cites) {
        Some(cites) => Placing::Cited(cites),
        None if own => Placing::Uncited,
        None => Placing::Undecided,
    }
}

/// **What decides line `edge` in plane face `face`**, `ends` what decides
/// each of its ends there ([`end_backing`]). An edge-on-face record of the
/// pair decides it. Otherwise both ends must be decided ON, since a line's
/// residual on a plane is affine. The cites are every decision those cite,
/// which become structure as the parting puts the edge and its ends on
/// the face's boundary ([`Settled`]).
///
/// **Where both ends are vertices of the face's own loops and nothing is cited,
/// the parting decides the line itself** ([`Placing::Uncited`]): the operand
/// came in with the touch and with no record of it. A record is made by the
/// operation that decides a touch, and a body read from a STEP file was decided by
/// none; the gate at rest lets such a touch by where the edge's ends lie on the
/// face's own boundary.
fn line_backing(
    records: &ContactRecords,
    edge: EdgeKey,
    face: FaceKey,
    ends: &[Placing; 2],
) -> Placing {
    let mut line = naming(records, Cell::Edge(edge), Cell::Face(face)).peekable();
    if line.peek().is_none() && ends.contains(&Placing::Undecided) {
        return Placing::Undecided;
    }
    let ends = ends.iter().filter_map(Placing::cites);
    Cites::of(line.map(|r| &r.cites).chain(ends).flat_map(Cites::iter))
        .map_or(Placing::Uncited, Placing::Cited)
}

/// **What puts an end of a line on a plane face ([`end_backing`]), or the line in
/// it ([`line_backing`]).**
#[derive(Clone, Debug, PartialEq)]
enum Placing {
    /// These decisions.
    Cited(Cites),
    /// The operand's own structure, which cites no decision: the end is a vertex
    /// of the face's own loops, and the line has two such ends. The parting then
    /// decides the line itself ([`edge_on_face`]).
    Uncited,
    /// Nothing.
    Undecided,
}

impl Placing {
    /// The decisions, where there are any.
    fn cites(&self) -> Option<&Cites> {
        match self {
            Self::Cited(cites) => Some(cites),
            Self::Uncited | Self::Undecided => None,
        }
    }
}

/// **`records` carried over one parting** (`[topology.records]`'s carry),
/// made before the next edge is read: a record is read by the keys it
/// names, and a parting leaves the face's key on one of its pieces, its
/// outline's order saying which, so a record that still named the key
/// would put what it holds on a face that may not hold it.
///
/// - A record of a joined end is the kept vertex's. One that the joint
///   made structure, its two vertices one or one bounding the other, is
///   dropped, as is a record of the parted edge or of an end of it on the
///   face it lay in.
/// - **A record naming that face is read again on it as it is now**: the
///   face divided into itself, the piece the parting divided off it, and
///   the cells the parting put on its boundary (the edge, its twin, their
///   ends and the ends' copies). It lands on every pair of images whose
///   interiors meet. A vertex resting on the face at the point of an end
///   lands on that end, the vertex pair.
/// - A record naming the edge or a divided end goes to its twin too, by
///   hand, at one point or along one line
///   (`work/heldrecords/the-parting-carries-its-twins-and-joined-ends-by-hand.md`).
///
/// # Errors
///
/// [`BooleanError::CarryRefused`] ([`super::RefusedRow::PartingReread`]) for a
/// record the carry refuses, a stale one among them;
/// [`EdgeInFaceGap::TwinIncident`] for a twin's contact that is none.
fn over_parting<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    records: &ContactRecords,
    parted: &Parted,
    band: Band,
) -> Result<ContactRecords, BooleanError> {
    let (edge, face) = (parted.kept, parted.face);
    let (start, end) = parted.ends;
    let own = [Cell::Vertex(start), Cell::Vertex(end), Cell::Edge(edge)];
    let twins: Vec<(Cell, Cell)> = core::iter::once((Cell::Edge(edge), Cell::Edge(parted.minted)))
        .chain(
            parted
                .copies
                .iter()
                .map(|c| (Cell::Vertex(c.end), Cell::Vertex(c.copy))),
        )
        .collect();
    let settle = |c: Cell| match c {
        Cell::Vertex(v) => Cell::Vertex(parted.fused.survivor(v)),
        c => c,
    };
    let mut kept = ContactRecords::default();
    let mut reread: Vec<([Cell; 2], usize)> = Vec::new();
    for (index, row) in records.rows().iter().enumerate() {
        let [x, y] = row.record.cells();
        let record = if (settle(x), settle(y)) == (x, y) {
            row.record
        } else {
            match Contact::new(body, settle(x), settle(y)) {
                Ok(contact) => contact,
                Err(ContactPairError::OneCell(_) | ContactPairError::Incident(_)) => continue,
            }
        };
        let cells = record.cells();
        if cells.contains(&Cell::Face(face)) {
            if !cells.iter().any(|c| own.contains(c)) {
                reread.push((cells, index));
            }
            continue;
        }
        kept.push(Cited::new(record, row.cites.clone()));
        for &(of, twin) in &twins {
            let Some(k) = cells.iter().position(|&c| c == of) else {
                continue;
            };
            // The twin is a cell the parting minted: the copy of an end,
            // which takes none of the edges the record's other cell
            // touched in their interiors, or the second edge, on the
            // kept edge's ends or their copies, which bounds the floor
            // and a wall the kept edge bounded before. So it is neither
            // the other cell nor incident to it, and a refusal here is
            // the parting's own defect.
            let contact =
                Contact::new(body, twin, cells[1 - k]).map_err(|_| BooleanError::EdgeInFace {
                    edge,
                    face,
                    gap: EdgeInFaceGap::TwinIncident,
                })?;
            kept.push(Cited::new(contact, row.cites.clone()));
        }
    }
    if reread.is_empty() {
        return Ok(kept);
    }
    let minted: BTreeSet<Cell> = own
        .into_iter()
        .chain(twins.iter().map(|&(_, twin)| twin))
        .collect();
    let pieces = core::iter::once(face)
        .chain(parted.divided)
        .map(Cell::Face)
        .collect();
    let divided = (Cell::Face(face), pieces, minted.into_iter().collect());
    for row in read_on_pieces(body, records, divided, &reread, band)? {
        kept.push(row);
    }
    Ok(kept)
}

/// **The records `rows` of `records` that name `cell`, read on what
/// [`part_riders`] divided it into**: `(cell, pieces, minted)`, its pieces,
/// the one that kept its key among them, and the cells minted between them
/// in its interior. Each row is `(cells, index)`, its two cells as they are
/// now and its place in `records`, and lands with its own cites on every
/// pair of images whose interiors meet.
///
/// # Errors
///
/// [`BooleanError::CarryRefused`] ([`super::RefusedRow::PartingReread`]) for a
/// record the carry refuses, a stale one among them.
pub(super) fn read_on_pieces<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    records: &ContactRecords,
    (cell, pieces, minted): (Cell, Vec<Cell>, Vec<Cell>),
    rows: &[([Cell; 2], usize)],
    band: Band,
) -> Result<Vec<Cited<Contact>>, BooleanError> {
    let division = crate::lineage::Division {
        pieces,
        minted,
        removed: Vec::new(),
    };
    let lineage = crate::Lineage::new()
        .with(cell, crate::Fate::Divided(division))
        .unwrap_or_else(|e| unreachable!("one cell is stated once: {e:?}"));
    let cells: Vec<[Cell; 2]> = rows.iter().map(|&(cells, _)| cells).collect();
    let landed = crate::contact_records::landings(
        &cells,
        &lineage,
        (&[body], &[]),
        &mut crate::contact_records::Confirms::new(1),
        band,
        T::region_lane(),
    )
    .map_err(|refusal| {
        let index = rows[refusal.record() as usize].1;
        BooleanError::CarryRefused {
            row: super::RefusedRow::PartingReread,
            refusal: refusal.renumbered(crate::coincidence::index(index)),
        }
    })?;
    // No landing is on two minted cells
    // ([`crate::CarryRefusal::MintedMeeting`]): one cell is divided, and a
    // record names it once.
    Ok(landed
        .into_iter()
        .map(|l| Cited::new(l.pair, records.rows()[rows[l.row].1].cites.clone()))
        .collect())
}

/// One sliver the output stage merged away ([`merge_slivers`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Sliver {
    /// The face of no area between the two edges.
    pub(super) face: FaceKey,
    /// The edge killed with it.
    pub(super) killed: EdgeKey,
    /// The one edge left between the two walls.
    pub(super) kept: EdgeKey,
}

impl Sliver {
    /// The lineage rows of the merge, `(dead, holder)`: the killed edge
    /// and the sliver lie along the kept edge.
    pub(super) fn substitutions(&self) -> [(Cell, Cell); 2] {
        [
            (Cell::Edge(self.killed), Cell::Edge(self.kept)),
            (Cell::Face(self.face), Cell::Edge(self.kept)),
        ]
    }
}

/// **The two halves of `face`'s outline where `face` is a sliver**: no
/// rings, and an outline of two distinct straight edges, one segment run
/// twice. `None` for any other face.
///
/// # Panics
///
/// Where `face`, a face of `body` both callers enumerate, or a record on
/// the walk of its outline does not resolve ([`crate::live::FaceView::edges`]).
pub(super) fn sliver_halves<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<[HalfEdgeKey; 2]> {
    if !proven(&body.faces, face, EntityId::Face).rings.is_empty() {
        return None;
    }
    let [h, k] = body.proven_face(face).edges()[..] else {
        return None;
    };
    (h.edge != k.edge
        && [h, k]
            .iter()
            .all(|e| crate::census::edge_is_line(body, e.edge)))
    .then_some([h.half, k.half])
}

/// **Merges the two edges of each sliver alone on its line into one**
/// (module docs, *Merging*): for each sliver ([`sliver_halves`]) whose
/// two halves' mates lie in two distinct faces other than it, and whose
/// line holds no other edge ([`crate::census::line_holds_another_edge`]),
/// `kef` kills the second half's edge with the sliver, and the first
/// half's edge, now between the two faces, is described on them.
///
/// # Errors
///
/// [`BooleanError::Escalated`] ([`super::BooleanDecision::LineEdges`])
/// where whether an edge lies on the sliver's line is in band, as the
/// result gate's line reading escalates it; [`BooleanError::JoinDesync`]
/// where `kef` kills a face other than the sliver; the Euler operator's
/// and the re-description's refusals.
pub(super) fn merge_slivers<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    band: Band,
    tol: Tol,
) -> Result<Vec<Sliver>, BooleanError> {
    let mut slivers = Vec::new();
    let mut read: BTreeSet<FaceKey> = BTreeSet::new();
    loop {
        let next = body.faces().find_map(|(f, _)| {
            if read.contains(&f) {
                return None;
            }
            let halves = sliver_halves(body, f)?;
            let walls = halves.map(|x| body.mate(x).and_then(|m| body.face_of_half_edge(m)));
            match walls {
                [Some(a), Some(b)] if a != b && a != f && b != f => Some((f, halves)),
                _ => None,
            }
        });
        let Some((face, [keep, kill])) = next else {
            return Ok(slivers);
        };
        read.insert(face);
        let kept = proven(&body.half_edges, keep, EntityId::HalfEdge).edge;
        let killed = proven(&body.half_edges, kill, EntityId::HalfEdge).edge;
        // question-mark: not-a-search — every sliver is closed or left by its own reading.
        let alone = !crate::census::line_holds_another_edge(body, [kept, killed], band)
            .map_err(super::ops::collinear_escalated)?;
        if !alone {
            continue;
        }
        let done = body.kef_minting(kill, tol)?;
        if done.killed_face != face || done.killed_edge != killed {
            return Err(BooleanError::JoinDesync {
                what: "the sliver's kef killed another face or edge",
            });
        }
        // question-mark: not-a-search — every kept edge is described.
        crate::describe::describe_edges(body, [kept], &[], band, tol)
            .map_err(super::ops::of_describe)?;
        slivers.push(Sliver { face, killed, kept });
    }
}

/// One edge the output stage closed its face across ([`close_struts`],
/// [`close_cuts`]), by how it went.
#[derive(Clone, Debug)]
pub(super) enum ClosedStrut {
    /// A strut, deleted with its free end and, where both its ends were
    /// free, the other ([`crate::strut`]).
    Pruned {
        /// The face the strut lay in.
        face: FaceKey,
        /// The edge.
        edge: EdgeKey,
        /// The vertices deleted with it, the free end first.
        vertices: Vec<VertexKey>,
    },
    /// A slit's stretch or a cut's piece with one face on both sides and
    /// no free end, deleted by parting the face's loop ([`part_mid_slit`],
    /// [`part_cut`]).
    Parted {
        /// The face on both sides of the edge.
        face: FaceKey,
        /// The edge.
        edge: EdgeKey,
    },
    /// A cut's piece between two pieces of one face, deleted with one of
    /// them, whose rings move to the other first (`kef`).
    Merged {
        /// The piece that survives.
        face: FaceKey,
        /// The edge.
        edge: EdgeKey,
        /// The piece deleted with the edge.
        absorbed: FaceKey,
    },
}

impl ClosedStrut {
    /// The deleted edge.
    pub(super) fn edge(&self) -> EdgeKey {
        match *self {
            Self::Pruned { edge, .. } | Self::Parted { edge, .. } | Self::Merged { edge, .. } => {
                edge
            }
        }
    }

    /// The lineage rows of the closing, `(dead, holder)`: the edge, the
    /// vertices deleted with it and the piece deleted with it lie in the
    /// face that holds their place.
    pub(super) fn substitutions(&self) -> Vec<(Cell, Cell)> {
        let (face, dead): (FaceKey, Vec<Cell>) = match self {
            Self::Pruned {
                face,
                edge,
                vertices,
            } => (
                *face,
                core::iter::once(Cell::Edge(*edge))
                    .chain(vertices.iter().map(|&v| Cell::Vertex(v)))
                    .collect(),
            ),
            Self::Parted { face, edge } => (*face, vec![Cell::Edge(*edge)]),
            Self::Merged {
                face,
                edge,
                absorbed,
            } => (*face, vec![Cell::Edge(*edge), Cell::Face(*absorbed)]),
        };
        dead.into_iter().map(|d| (d, Cell::Face(face))).collect()
    }
}

/// **Closes a face across each of `candidates` it lies on both sides
/// of** (module docs, *Closing*): `candidates` are the zip's section
/// struts and seam edges (`ops::finish_output`). Each whose two halves
/// bound one face and that has a free end is a strut, deleted with its
/// free end ([`crate::strut`]), in the order given and again after each,
/// so a chain goes one free end at a time. Once none is left, one with
/// no free end, the slit's edges running on past both its ends, is a
/// stretch of the slit closed across, and its delete parts the slit in
/// two ([`part_mid_slit`]). An edge between two faces is left as it is.
///
/// # Errors
///
/// [`BooleanError::CurvedFaceClosesAcrossSlit`] where a strut's free end is
/// where its curved face's chart is singular, or the strut is that face's
/// whole outline ([`crate::strut::StrutRefusal`]);
/// [`BooleanError::SlitFaceClosesMidSlit`] where a stretch does not part
/// its loop into a ring of the slit ([`part_mid_slit`]);
/// [`BooleanError::JoinDesync`] where a strut with both ends free is a
/// plane face's outline, which the zip never leaves; the Euler operators'
/// refusals.
pub(super) fn close_struts<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    candidates: &[EdgeKey],
    tol: Tol,
) -> Result<Vec<ClosedStrut>, BooleanError> {
    let one_face = |body: &Body<T>, edge: EdgeKey| body.both_sides_face(edge).flatten();
    let band = Band::linear(tol)?;
    let mut closed = Vec::new();
    loop {
        let open: Vec<(EdgeKey, FaceKey)> = candidates
            .iter()
            .filter_map(|&edge| one_face(body, edge).map(|face| (edge, face)))
            .collect();
        let next = open
            .iter()
            .find_map(|&(edge, face)| body.toward_free_end(edge).map(|t| (edge, face, t)));
        let Some((edge, face, toward_free)) = next else {
            let Some(&(edge, face)) = open.first() else {
                return Ok(closed);
            };
            part_mid_slit(body, face, edge, tol)?;
            closed.push(ClosedStrut::Parted { face, edge });
            continue;
        };
        let plan =
            body.plan_strut_prune(face, toward_free, band)
                .map_err(|refusal| match refusal {
                    crate::strut::StrutRefusal::Singular | crate::strut::StrutRefusal::Curved => {
                        BooleanError::CurvedFaceClosesAcrossSlit { face, edge }
                    }
                    crate::strut::StrutRefusal::LoneOutline => BooleanError::JoinDesync {
                        what: "a strut the zip kept with both ends free is its face's outline",
                    },
                })?;
        let vertices = body.prune_strut(&plan)?;
        closed.push(ClosedStrut::Pruned {
            face,
            edge,
            vertices,
        });
    }
}

/// **The chart cuts a door made for its own reasons**, in the result's
/// keys, which the output stage closes ([`close_cuts`]).
#[derive(Clone, Debug, Default)]
pub(super) struct CutRoots {
    /// Each cut's edge and every edge split off one before the graft:
    /// every edge split off one of these is a piece of the cut.
    pub(super) edges: BTreeSet<EdgeKey>,
    /// The operands' own edges and every edge split off one before the
    /// graft: an author's, which the closing leaves.
    pub(super) authored: BTreeSet<EdgeKey>,
    /// The faces the cuts divided that the operands held before them.
    pub(super) held: BTreeSet<FaceKey>,
    /// The surfaces of the faces the cuts divided.
    pub(super) surfaces: BTreeSet<crate::geometry::SurfaceKey>,
}

/// **Whether `edge`'s split chain reaches `set`**: `edge` itself, or the
/// edge `parents` (child → parent) records it split from, and so on.
///
/// # Panics
///
/// Where the records cycle: each names an edge split before it.
pub(super) fn split_reaches(
    parents: &BTreeMap<EdgeKey, EdgeKey>,
    edge: EdgeKey,
    set: &BTreeSet<EdgeKey>,
) -> bool {
    let root = crate::split_lineage_root(edge, |k| parents.get(&k).copied(), |k| set.contains(&k))
        .unwrap_or_else(|cycle| unreachable!("{cycle}: each record names an edge split before it"));
    set.contains(&root)
}

/// `seeds`, with every edge `parents` (child → parent) records whose split
/// chain reaches one ([`split_reaches`]).
pub(super) fn split_descent(
    parents: &BTreeMap<EdgeKey, EdgeKey>,
    seeds: &[EdgeKey],
) -> BTreeSet<EdgeKey> {
    let seeds: BTreeSet<EdgeKey> = seeds.iter().copied().collect();
    parents
        .keys()
        .copied()
        .filter(|&e| split_reaches(parents, e, &seeds))
        .chain(seeds.iter().copied())
        .collect()
}

impl CutRoots {
    /// Every live edge of `body` that is a cut's piece, through
    /// `split_from` (child → parent), in arena order.
    pub(super) fn pieces<T: geom_core::Real>(
        &self,
        body: &Body<T>,
        split_from: &BTreeMap<EdgeKey, EdgeKey>,
    ) -> Vec<EdgeKey> {
        if self.edges.is_empty() {
            return Vec::new();
        }
        body.edges()
            .map(|(e, _)| e)
            .filter(|&e| split_reaches(split_from, e, &self.edges))
            .collect()
    }

    /// **The edges a surviving cut would leave** (module docs, *Closing
    /// a cut*), read without the cuts' own keys: each live edge of `body`
    /// both of whose sides lie on the surface of a face a cut divided
    /// (one face, or two pieces of it), that is no seam the op minted
    /// between its operands (`section`) and no author's edge
    /// ([`Self::authored`], through `split_from`). A cut piece the chase
    /// into the result's keys missed is all three; a seam, a wrap edge and
    /// an operand's own edge between two of its faces are none.
    pub(super) fn left_standing<T: geom_core::Real>(
        &self,
        body: &Body<T>,
        split_from: &BTreeMap<EdgeKey, EdgeKey>,
        section: &BTreeSet<EdgeKey>,
    ) -> Vec<EdgeKey> {
        if self.surfaces.is_empty() {
            return Vec::new();
        }
        let surface = |h: HalfEdgeKey| {
            let face = proven(&body.loops, half(body, h).parent_loop, EntityId::Loop).face;
            proven(&body.faces, face, EntityId::Face).surface
        };
        body.edges()
            .filter(|&(e, d)| {
                let s = surface(d.he_plus);
                s == surface(d.he_minus)
                    && self.surfaces.contains(&s)
                    && !section.contains(&e)
                    && !split_reaches(split_from, e, &self.authored)
            })
            .map(|(e, _)| e)
            .collect()
    }
}

/// **Deletes every piece of a chart cut the result holds** (module docs,
/// *Closing a cut*): `pieces` are the edges the op split off the cuts a
/// door made for its own reasons (`ops::finish_output`), `held` the
/// faces the operands held before those cuts, `section` the edges the op
/// minted between its operands. Each step deletes one live piece, the
/// first in this order of preference, and the reading starts again:
///
/// - a piece between two faces goes with one of them (`kef`). Where it bounds
///   one of them as a hole, the other lies in that hole and goes: its outline
///   closes the hole up, and its own holes are the survivor's. Where it is on
///   both outlines, the face that survives is the one in `held`, a key the
///   operand had before the cut, where exactly one side is; where neither or
///   both are, the face on the piece's plus half. The dying face's rings move to the
///   survivor first (`ring_move`), as the coplanar merge drains an
///   absorbed face, since `kef` takes a face without rings. Either way
///   the closing's substitution row reads the dying key onto the
///   survivor ([`ClosedStrut::Merged`]), so a record on either piece
///   lands on the one face;
/// - a piece one of whose ends dangles goes with that end (`kev`,
///   [`crate::strut`]), unless that end is a pole of the face's chart or
///   the piece is a curved face's whole outline, which refuse. Two meridians of
///   one sphere meet only at its poles, which keep their own seam or wrap
///   edge, so no measured sphere cut leaves one;
/// - a piece with one face on both sides and no free end parts that
///   face's loop (`kemr`, [`part_cut`]).
///
/// The face is the cut face again, its region unchanged by each step:
/// one face across every piece, and each section circle that crossed
/// the cut a ring of it, whose crossings the edge join then removes.
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] where a piece lies between faces on two
/// surfaces, or as [`part_cut`], which answers
/// [`BooleanError::CutOutlineUndecided`] where no part of a face bounded
/// by section circles alone has its chart pole beyond it, and where a piece
/// bounds a hole of both its faces, so neither outline is known to be the
/// joined face's;
/// [`BooleanError::JoinDesync`] where a
/// piece with both ends free is a plane face's outline, and
/// [`BooleanError::CurvedFaceClosesAcrossSlit`] where a dangling piece
/// stays in a curved face ([`crate::strut::StrutRefusal`]); the Euler operators' refusals.
pub(super) fn close_cuts<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    pieces: &[EdgeKey],
    held: &BTreeSet<FaceKey>,
    section: &BTreeSet<EdgeKey>,
    band: Band,
    tol: Tol,
) -> Result<Vec<ClosedStrut>, BooleanError> {
    let mut closed = Vec::new();
    loop {
        let live: Vec<EdgeKey> = pieces
            .iter()
            .copied()
            .filter(|&e| body.get_edge(e).is_some())
            .collect();
        let Some(&first) = live.first() else {
            return Ok(closed);
        };
        let face_of = |body: &Body<T>, h: HalfEdgeKey| {
            proven(&body.loops, half(body, h).parent_loop, EntityId::Loop).face
        };
        let between = live.iter().find_map(|&edge| {
            let e = proven(&body.edges, edge, EntityId::Edge);
            let (p, m) = (e.he_plus, e.he_minus);
            let (fp, fm) = (face_of(body, p), face_of(body, m));
            (fp != fm).then_some((edge, [(p, fp), (m, fm)]))
        });
        if let Some((edge, sides)) = between {
            let surface = |f| proven(&body.faces, f, EntityId::Face).surface;
            if surface(sides[0].1) != surface(sides[1].1) {
                return Err(BooleanError::JoinDesync {
                    what: "a chart cut's piece lies between faces on two surfaces",
                });
            }
            let outlines = sides.map(|(h, face)| {
                half(body, h).parent_loop == proven(&body.faces, face, EntityId::Face).outer
            });
            let [(_, kept), (he, dying)] = match outlines {
                [true, false] => [sides[1], sides[0]],
                [false, true] => [sides[0], sides[1]],
                [true, true] if held.contains(&sides[1].1) && !held.contains(&sides[0].1) => {
                    [sides[1], sides[0]]
                }
                [true, true] => [sides[0], sides[1]],
                [false, false] => {
                    return Err(BooleanError::CutOutlineUndecided { face: sides[0].1 });
                }
            };
            let rings = proven(&body.faces, dying, EntityId::Face).rings.clone();
            for ring in rings {
                body.ring_move_minting(ring, kept, tol)?;
            }
            let done = body.kef_minting(he, tol)?;
            if done.killed_face != dying || done.killed_edge != edge {
                return Err(BooleanError::JoinDesync {
                    what: "a chart cut's kef killed another face or edge",
                });
            }
            closed.push(ClosedStrut::Merged {
                face: kept,
                edge,
                absorbed: dying,
            });
            continue;
        }
        let one_face = |edge: EdgeKey| {
            let e = proven(&body.edges, edge, EntityId::Edge);
            face_of(body, e.he_plus)
        };
        if let Some((edge, toward_free)) = live
            .iter()
            .find_map(|&edge| body.toward_free_end(edge).map(|t| (edge, t)))
        {
            let face = one_face(edge);
            let plan = body
                .plan_strut_prune(face, toward_free, band)
                .map_err(|refusal| match refusal {
                    crate::strut::StrutRefusal::Singular | crate::strut::StrutRefusal::Curved => {
                        BooleanError::CurvedFaceClosesAcrossSlit { face, edge }
                    }
                    crate::strut::StrutRefusal::LoneOutline => BooleanError::JoinDesync {
                        what: "a chart cut's piece with both ends free is its face's outline",
                    },
                })?;
            let vertices = body.prune_strut(&plan)?;
            closed.push(ClosedStrut::Pruned {
                face,
                edge,
                vertices,
            });
            continue;
        }
        let face = one_face(first);
        // question-mark: not-a-search — every piece of a cut is closed, so a refusal on one is the
        // op's.
        part_cut(body, first, (section, pieces), band, tol)?;
        closed.push(ClosedStrut::Parted { face, edge: first });
    }
}

/// The half-edge `h` resolves to, which every caller read off a live edge
/// or loop.
fn half<T: geom_core::Real>(body: &Body<T>, h: HalfEdgeKey) -> &crate::entity::HalfEdge {
    proven(&body.half_edges, h, EntityId::HalfEdge)
}

/// **Deletes a cut's piece between section circles and the rest of its
/// face**: `edge`, both of whose halves bound one face in one loop and
/// neither of whose ends is free, deleted with `kemr`. The loop parts in
/// two, and `kemr` makes one part a new ring of the face: the part every
/// edge of which is in `section` or is another of the cut's `pieces`,
/// the circles a cut ran through and the pieces between them, where only
/// one part is. Where both are, the face holds no edge of its own
/// boundary there, so its chart's seam and poles lie outside it, beyond
/// one loop, or on it: the part with the chart's pole beyond one of its
/// circles keeps the outline ([`pole_beyond`]), or, where neither has, the one
/// part with a vertex at a pole ([`at_a_pole`]). Where the loop is a ring,
/// both parts are rings whichever is new. No edge is minted, so the
/// face's surface does not matter.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where the pole's side of a circle is in
/// band ([`pole_beyond`]), or a vertex's place at a pole is ([`at_a_pole`]);
/// [`BooleanError::CutOutlineUndecided`] where both parts of the outline are
/// circles and which keeps the outline is not decided: both have a pole beyond
/// them, or not one has and neither or both have a vertex at a pole (a circle
/// through the chart's poles that no vertex marks);
/// [`BooleanError::JoinDesync`] where the halves lie in two loops, or
/// where of the outline neither part is circles: a cut runs through the
/// circles that crossed it to the face's boundary, so a piece left with
/// one face on both sides joins circles to the rest; `kemr`'s refusals.
fn part_cut<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    (section, pieces): (&BTreeSet<EdgeKey>, &[EdgeKey]),
    band: Band,
    tol: Tol,
) -> Result<(), BooleanError> {
    let e = proven(&body.edges, edge, EntityId::Edge);
    let (plus, minus) = (e.he_plus, e.he_minus);
    let lp = half(body, plus).parent_loop;
    if half(body, minus).parent_loop != lp {
        return Err(BooleanError::JoinDesync {
            what: "a chart cut's piece with one face on both sides lies in two of its loops",
        });
    }
    let face = proven(&body.loops, lp, EntityId::Loop).face;
    let outline = proven(&body.faces, face, EntityId::Face).outer;
    let cycle = body.loop_cycle(plus).ok_or(BooleanError::JoinDesync {
        what: "a chart cut's piece's loop does not walk",
    })?;
    let at = cycle
        .iter()
        .position(|&h| h == minus)
        .ok_or(BooleanError::JoinDesync {
            what: "a chart cut's piece's two halves in one loop do not walk to each other",
        })?;
    // Each side: the halves strictly between one half and the other, in
    // `next` order.
    let (after_plus, after_minus) = (&cycle[1..at], &cycle[at + 1..]);
    let circle = |hs: &[HalfEdgeKey]| {
        !hs.is_empty()
            && hs.iter().all(|&h| {
                let e = half(body, h).edge;
                section.contains(&e) || pieces.contains(&e)
            })
    };
    let (he1, he2) = match (circle(after_plus), circle(after_minus)) {
        (true, false) => (plus, minus),
        (false, true) => (minus, plus),
        _ if lp != outline => (plus, minus),
        (true, true) => match (
            pole_beyond(body, face, (after_plus, after_minus), section, band)?,
            pole_beyond(body, face, (after_minus, after_plus), section, band)?,
        ) {
            (false, true) => (plus, minus),
            (true, false) => (minus, plus),
            (false, false) => match (
                at_a_pole(body, face, after_plus, band)?,
                at_a_pole(body, face, after_minus, band)?,
            ) {
                (false, true) => (plus, minus),
                (true, false) => (minus, plus),
                _ => return Err(BooleanError::CutOutlineUndecided { face }),
            },
            (true, true) => return Err(BooleanError::CutOutlineUndecided { face }),
        },
        _ => {
            return Err(BooleanError::JoinDesync {
                what: "a chart cut's piece with one face on both sides joins no section \
                       circles to the rest of the face's outline",
            });
        }
    };
    body.kemr_minting(he1, he2, tol)?;
    Ok(())
}

/// **Deletes a slit's stretch closed across**: `edge`, both of whose
/// halves bound `face` in one loop and neither of whose ends is free,
/// deleted with `kemr`. The loop parts in two, and `kemr` makes one part
/// a new ring of `face`: the part that is a slit's run, each of its
/// halves run back by another of its halves between the same two
/// vertices. Of the outline, the other part keeps the outline, so
/// neither part being a run refuses; of a ring, both parts are rings of
/// `face` whichever is new, so a part that is no run is taken too. No
/// edge is minted, so the face's surface does not matter.
///
/// # Errors
///
/// [`BooleanError::SlitFaceClosesMidSlit`] where the halves lie in two
/// loops, or where neither part of the outline is a run; `kemr`'s
/// refusals.
fn part_mid_slit<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    edge: EdgeKey,
    tol: Tol,
) -> Result<(), BooleanError> {
    let gap = BooleanError::SlitFaceClosesMidSlit { face, edge };
    let outline = proven(&body.faces, face, EntityId::Face).outer;
    let e = proven(&body.edges, edge, EntityId::Edge);
    let (plus, minus) = (e.he_plus, e.he_minus);
    let half = |h: HalfEdgeKey| proven(&body.half_edges, h, EntityId::HalfEdge);
    let lp = half(plus).parent_loop;
    if half(minus).parent_loop != lp {
        return Err(gap);
    }
    let cycle = body.loop_cycle(plus).ok_or(BooleanError::JoinDesync {
        what: "a slit's stretch's loop does not walk",
    })?;
    let at = cycle
        .iter()
        .position(|&h| h == minus)
        .ok_or(BooleanError::JoinDesync {
            what: "a slit's stretch's two halves in one loop do not walk to each other",
        })?;
    // Each side: the halves strictly between one half and the other, in
    // `next` order.
    let (after_plus, after_minus) = (&cycle[1..at], &cycle[at + 1..]);
    let ends = |h: HalfEdgeKey| (half(h).start, body.proven_half_edge_end(h));
    let run_back = |hs: &[HalfEdgeKey]| {
        !hs.is_empty()
            && hs.iter().all(|&h| {
                let (a, b) = ends(h);
                hs.iter().any(|&k| k != h && ends(k) == (b, a))
            })
    };
    let (he1, he2) = if run_back(after_plus) {
        (plus, minus)
    } else if lp != outline || run_back(after_minus) {
        (minus, plus)
    } else {
        return Err(gap);
    };
    body.kemr_minting(he1, he2, tol)?;
    Ok(())
}

/// **Whether the chart's pole of `face`'s sphere or spheroid lies beyond
/// `part`**: beyond one of its circles (each edge of `part` in `section` on a
/// circle, or on an ellipse of a spheroid), on the far side of the circle's plane from `other`, the
/// rest of the face's loop. The face lies on `other`'s side of each of
/// `part`'s circles, which it does not cross, so a pole beyond one lies
/// in the region that circle cuts off the face.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where the pole or `other`'s first
/// vertex lies in band of a circle's plane, and no other circle has the
/// pole beyond it.
fn pole_beyond<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    (part, other): (&[HalfEdgeKey], &[HalfEdgeKey]),
    section: &BTreeSet<EdgeKey>,
    band: Band,
) -> Result<bool, BooleanError> {
    let (frame, polar) = match *body.proven_face(face).expect_described() {
        geom::Surface::Sphere { frame, radius } => (frame, radius.get()),
        geom::Surface::Spheroid { frame, radii } => (frame, radii.polar_radius()),
        _ => {
            return Err(BooleanError::JoinDesync {
                what: "a chart cut's face is on no sphere and no spheroid",
            });
        }
    };
    // Either pole serves: the face holds no edge of its own boundary
    // here, so its chart's seam, which joins the two poles, lies outside
    // it, both poles beyond one loop.
    let pole = frame.origin() + frame.axis() * polar;
    let Some(&first) = other.first() else {
        return Err(BooleanError::JoinDesync {
            what: "a chart cut's piece parts its loop with nothing on one side",
        });
    };
    let inside = body.resolve_vertex_point(half(body, first).start, crate::live::Proven);
    let side = |p: Point3<T>, at: Point3<T>, normal: geom_core::Vec3<T>| {
        crate::validate::decide(
            SlitRead::ClosePoleSide,
            Margin::of(normal.dot(p - at)),
            band,
        )
        .map_err(BooleanError::from)
    };
    // A circle read in band may not be the one the pole lies beyond, so
    // its reading is kept until every other circle has been read.
    let mut in_band = None;
    for &h in part {
        let e = half(body, h).edge;
        if !section.contains(&e) {
            continue;
        }
        let Some(carrier) = body
            .edge(e)
            .and_then(|view| view.certified())
            .map(|c| c.carrier().clone())
        else {
            continue;
        };
        let Some(section) = carrier.conic() else {
            continue;
        };
        let (at, normal) = (
            body.resolve_vertex_point(half(body, h).start, crate::live::Proven),
            section.axis(),
        );
        match (side(inside, at, normal), side(pole, at, normal)) {
            (Ok(Sign::Positive), Ok(Sign::Negative)) | (Ok(Sign::Negative), Ok(Sign::Positive)) => {
                return Ok(true);
            }
            (Err(e), _) | (_, Err(e)) => {
                in_band.get_or_insert(e);
            }
            _ => {}
        }
    }
    in_band.map_or(Ok(false), Err)
}

/// **Whether `part` of `face`'s loop has a vertex at a pole of its sphere.**
///
/// The face holds no edge of its own boundary here ([`part_cut`]), so its
/// chart's seam, which joins the two poles, runs outside it. A pole at a
/// vertex of `part` alone is a point of `part` and not of the other part,
/// and the seam leaves it into the region that `part` bounds off the face.
/// That region and the one beyond the other part are apart, and the seam
/// crosses neither boundary, so the seam and both poles lie beyond `part` or on
/// it: `part` is the outline. Which part looks like the hole says nothing,
/// since on a sphere either loop is as much the outer one. Where both parts
/// have a vertex at a pole the regions beyond them meet there, and the seam may
/// leave into either.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where a vertex is in band of a pole and no other
/// vertex of `part` is at one.
fn at_a_pole<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    part: &[HalfEdgeKey],
    band: Band,
) -> Result<bool, BooleanError> {
    use geom_brep::chart_singularity::{singular_points, vertex_at_singular_point};
    let poles = singular_points(body.proven_face(face).expect_described());
    let mut in_band = None;
    for &h in part {
        let vertex = body.resolve_vertex_point(half(body, h).start, crate::live::Proven);
        for &(_, pole) in &poles {
            match vertex_at_singular_point(vertex, pole, band) {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(diag) => {
                    in_band.get_or_insert(AskedReading::of_cut_at_a_pole(diag).raise());
                }
            }
        }
    }
    in_band.map_or(Ok(false), Err)
}

/// A face an edge lies in ([`riders`]).
#[derive(Clone, Copy)]
struct LiesIn {
    /// The face.
    face: FaceKey,
    /// How it holds the edge ([`holding`]).
    held: Held,
}

/// **How a face holds an edge lying in it** ([`holding`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Held {
    /// Whether [`divide`] divides the edge against it before it is
    /// parted.
    divides: bool,
    /// The margin of the reading that put the edge on the face's surface
    /// ([`Placed::On`]).
    lies: geom_core::MarginDiag,
}

/// **The other straight edges between the points edge `e` runs between**,
/// where `e` is straight. Two lines through the same two points are one, so
/// such an edge lies along `e` whole, whichever operation left the two there.
/// A curve is not told by its ends, and has none.
///
/// The ends are one where they are one vertex, or a record puts the two at one
/// point. An edge that an edge-edge record names with `e` (`named`) may stand
/// at ends no record names, a run of two edges answering for its ends, so
/// each of its ends is read against `e`'s. Two straight edges whose ends are
/// each within the band's zero of the other's are one line to within it all
/// along, even where the two share neither end. An end in band is not told,
/// and `e` is asked of that edge's faces as of any other.
fn twins<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    contacts: &ContactRecords,
    (e, named): (EdgeKey, &[&Contact]),
    band: Band,
) -> BTreeSet<EdgeKey> {
    let straight = |x: EdgeKey| {
        let curve = body.edge(x).and_then(|x| x.certified());
        curve.is_some_and(|c| matches!(c.carrier(), geom::Curve3::Line(_)))
    };
    let (a, b) = crate::query::edge_ends(body, e);
    if a == b || !straight(e) {
        return BTreeSet::new();
    }
    let at = |v: VertexKey| -> BTreeSet<EdgeKey> {
        core::iter::once(v)
            .chain(partners(contacts, v))
            .flat_map(|x| body.edges_of_vertex(x).unwrap_or_default())
            .collect()
    };
    let between = at(a).intersection(&at(b)).copied().collect::<Vec<_>>();
    let recorded = named.iter().filter_map(|record| match record.kind() {
        ContactKind::EdgeEdge(x, y) => Some(if x == e { y } else { x }),
        _ => None,
    });
    let recorded = recorded.filter(|&x| ends_at_the_ends_of(body, x, e, band));
    between
        .into_iter()
        .chain(recorded)
        .filter(|&x| x != e && straight(x))
        .collect()
}

/// Whether edge `x` runs between the two points edge `e` does, each of its
/// ends decided at another of `e`'s.
fn ends_at_the_ends_of<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    x: EdgeKey,
    e: EdgeKey,
    band: Band,
) -> bool {
    let Some((carrier, (t0, t1))) = span_of(body, e) else {
        return false;
    };
    let span = Span::new(&carrier, (t0, t1));
    let end = |v: VertexKey| {
        let at = crate::readback::vertex_point(body, v).ok()?;
        match span.contact(at, geom::mid_param(t0, t1), band) {
            Ok(Some(Hit::End(end))) => Some(end),
            Ok(Some(Hit::On { .. }) | None) | Err(_) => None,
        }
    };
    let (p, q) = crate::query::edge_ends(body, x);
    matches!((end(p), end(q)), (Some(p), Some(q)) if p != q)
}

/// Every edge of `body` lying in faces that neither it nor one of its
/// [`twins`] bounds, with those faces ([`part_riders`]'s reading), in edge
/// order, each with whether [`divide`] divides the edge against it first
/// ([`holding`]).
///
/// A face is asked of an edge where something names the two: both of
/// the edge's ends lie on it, by structure, by a vertex-on-face record,
/// by a vertex-vertex record with a vertex of its loops, or by a
/// vertex-on-edge record on an edge of its loops (a curved face carries
/// no edge-on-face record of a curved edge, so one whose ends rest on its
/// boundary is named by those alone); an edge-on-face record names the
/// pair; or a record names a crossing of the edge with the face's loops, an
/// edge-edge record with an edge of them or a vertex-on-edge record of a
/// vertex of them on the edge. A closed edge is asked as an open one is:
/// its ends are one vertex, so the faces both its ends lie on are the
/// faces that vertex lies on.
fn riders<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    contacts: &ContactRecords,
    band: Band,
) -> Result<Vec<(EdgeKey, Vec<LiesIn>)>, BooleanError> {
    let vf: BTreeSet<(VertexKey, FaceKey)> = contacts.vertex_face().collect();
    let ve: BTreeSet<(VertexKey, EdgeKey)> = contacts.vertex_edge().collect();
    let ef: BTreeSet<(EdgeKey, FaceKey)> = contacts.edge_face().collect();
    let edge_faces = |g: EdgeKey| {
        crate::readback::edge_sides(body, g)
            .map(|sides| {
                let (p, q) = sides.faces();
                [p, q]
            })
            .into_iter()
            .flatten()
    };
    let on = |v: VertexKey| -> BTreeSet<FaceKey> {
        core::iter::once(v)
            .chain(partners(contacts, v))
            .flat_map(|x| body.faces_of_vertex(x).unwrap_or_default())
            .chain(vf.iter().filter(|&&(w, _)| w == v).map(|&(_, f)| f))
            .chain(
                ve.iter()
                    .filter(|&&(w, _)| w == v)
                    .flat_map(|&(_, g)| edge_faces(g)),
            )
            .collect()
    };
    // The records naming a crossing of each edge: an edge-edge record
    // of it, or a vertex-on-edge record on it.
    let mut crossing: BTreeMap<EdgeKey, Vec<&Contact>> = BTreeMap::new();
    for row in contacts.rows() {
        match row.record.kind() {
            ContactKind::EdgeEdge(x, y) => {
                crossing.entry(x).or_default().push(&row.record);
                crossing.entry(y).or_default().push(&row.record);
            }
            ContactKind::VertexEdge(_, g) => crossing.entry(g).or_default().push(&row.record),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for (e, _) in body.edges() {
        let (a, b) = crate::query::edge_ends(body, e);
        let named = crossing.get(&e).map_or(&[][..], Vec::as_slice);
        let Ok(sides) = crate::readback::edge_sides(body, e) else {
            continue;
        };
        let (fa, fb) = sides.faces();
        let both: BTreeSet<FaceKey> = on(a).intersection(&on(b)).copied().collect();
        let recorded: BTreeSet<FaceKey> = ef
            .iter()
            .filter(|&&(g, _)| g == e)
            .map(|&(_, f)| f)
            .collect();
        let mut faces = both.clone();
        faces.extend(recorded.iter().copied());
        faces.extend(crossed_faces(body, named, e));
        faces.remove(&fa);
        faces.remove(&fb);
        // An edge lies in no face a twin bounds: their one line runs along
        // that face's boundary.
        if !faces.is_empty() {
            for bounded in twins(body, contacts, (e, named), band)
                .into_iter()
                .flat_map(edge_faces)
            {
                faces.remove(&bounded);
            }
        }
        // A face on the surface one of the edge's own faces lies on is
        // another piece of that sheet, which the edge bounds rather than
        // lies in.
        let sheet = |f: FaceKey| body.get_face(f).map(|d| d.surface);
        faces.retain(|&f| sheet(f).is_none() || ![sheet(fa), sheet(fb)].contains(&sheet(f)));
        let mut lies_in = Vec::new();
        for f in faces {
            let names = Names {
                ends: both.contains(&f),
                record: recorded.contains(&f),
            };
            if let Some(held) = holding(body, (contacts, named), e, f, names, band)? {
                lies_in.push(LiesIn { face: f, held });
            }
        }
        if !lies_in.is_empty() {
            out.push((e, lies_in));
        }
    }
    Ok(out)
}

/// The faces the records `named`, those naming a crossing of edge `e`,
/// name it with: each face of an edge an edge-edge record pairs with
/// `e`, and of a vertex a vertex-on-edge record rests on `e`.
fn crossed_faces<T: Decide>(body: &Body<T>, named: &[&Contact], e: EdgeKey) -> BTreeSet<FaceKey> {
    let mut out = BTreeSet::new();
    for record in named {
        match record.kind() {
            ContactKind::EdgeEdge(x, y) => {
                let g = if x == e { y } else { x };
                if let Ok(sides) = crate::readback::edge_sides(body, g) {
                    let (p, q) = sides.faces();
                    out.extend([p, q]);
                }
            }
            ContactKind::VertexEdge(v, _) => {
                out.extend(body.faces_of_vertex(v).unwrap_or_default());
            }
            _ => {}
        }
    }
    out
}

/// What names an edge and a face [`riders`] asks of it.
#[derive(Clone, Copy)]
struct Names {
    /// Both of the edge's ends lie on the face.
    ends: bool,
    /// An edge-on-face record names the pair.
    record: bool,
}

/// **Whether edge `e` lies in face `f` along some piece of its length**,
/// and if so whether [`divide`] divides it against `f` first (`Some`
/// with that).
///
/// The edge's carrier lies on `f`'s surface ([`carrier_on_surface`]),
/// and the records naming a crossing of the edge with `f`'s loops ([`cuts`])
/// cut it into pieces each wholly in `f` or wholly out of it. The edge
/// lies in `f` where an edge-on-face record names the pair (its
/// interior meets `f`'s, and a carrier on `f`'s surface meets it along
/// a piece), or where `f` holds the midpoint of one of the pieces. A
/// piece whose midpoint lies on `f`'s boundary is asked again at its
/// quarter points, and refuses where `f` holds one or one is not read. It
/// is divided first unless both its ends lie on `f` and no record
/// names a crossing, read or not.
///
/// **A crossing that is not read** ([`Cuts::unread`]) leaves open where the
/// edge leaves `f`, so it refuses wherever the parting would be asked,
/// whatever names the pair: where a piece reads in `f`, [`divide`] reads
/// its record again and refuses; where none does, the reading here
/// refuses, unless the edge's faces go out of `f`'s material.
///
/// Those points are a sample. A piece that crosses `f`'s boundary with no
/// record naming the crossing can lie in `f` between them, and is then
/// taken as out of `f`
/// (`work/sectarms/an-edge-on-a-faces-boundary-at-three-sampled-points-is-taken-as-out-of-the-face.md`).
///
/// Where whether the carrier lies on `f`'s surface is in band, the
/// edge's faces are read against `f` first ([`walls_inside`]): the
/// reading matters only where both go into `f`'s material. Where they
/// leave the line on opposite sides of `f`, the edge lying in `f` would
/// be the kernel defect [`EdgeInFaceGap::Crossed`], so it does not lie
/// there.
///
/// Where the carrier's place on `f`'s surface is not read (a carrier on a
/// spline face, or a spline or spiric carrier, certified neither on it
/// nor off it, [`Placed::Unread`]), the edge is taken to lie in `f`
/// wherever anything relates the two (an end on `f`, a crossing of its
/// loops, a record of the pair: every face [`riders`] asks about), never
/// on a sampled point of it, and the faces are then read as for an
/// in-band carrier: where both go into `f`'s material the edge refuses
/// with the reading's gap ([`EdgeInFaceGap::SplineFace`],
/// [`EdgeInFaceGap::CarrierUnread`]); otherwise it does not lie in `f`.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where whether `f` holds a piece's midpoint
/// is in band and something other than a crossing names the pair; or
/// where whether the carrier lies on `f`'s surface is in band, both the
/// edge's faces go into `f`'s material and something other than a
/// crossing names the pair.
/// [`BooleanError::EdgeInFace`] with [`EdgeInFaceGap::Unread`] where the
/// containment door does not place a piece's midpoint and no piece reads
/// in `f`, in the same cases as an in-band midpoint; with
/// [`EdgeInFaceGap::SplineFace`] or [`EdgeInFaceGap::CarrierUnread`]
/// where an unread carrier's edge has both its faces going into `f`'s
/// material; with [`EdgeInFaceGap::Unrecorded`], or the reading's own
/// refusal, where a piece's midpoint lies on `f`'s boundary, `f` holds a
/// quarter point of it or one is not read, and the edge's faces do not go
/// out of `f`'s material. [`crossing_named`]'s refusal where a crossing is
/// not read (its gap, or in band), no piece reads in `f`, and the edge's
/// faces do not go out of `f`'s material. [`walls_inside`]'s refusals but
/// `Crossed`, where it reads the faces.
fn holding<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (contacts, named): (&ContactRecords, &[&Contact]),
    e: EdgeKey,
    f: FaceKey,
    names: Names,
    band: Band,
) -> Result<Option<Held>, BooleanError> {
    let Some((carrier, (t0, t1))) = span_of(body, e) else {
        return Ok(None);
    };
    // A face only a crossing names, which a reading in band or the door
    // cannot place the edge in, is not asked: nothing else says the edge
    // lies in it. An unread crossing is not passed over so: it says that
    // the edge passes the face's boundary, at a point no piece is cut at.
    let crossed_only = !names.ends && !names.record;
    let unplaced = |read: BooleanError| match read {
        BooleanError::Escalated(..)
        | BooleanError::EdgeInFace {
            gap: EdgeInFaceGap::Unread(_),
            ..
        } if crossed_only => Ok(None),
        read => Err(read),
    };
    let unread = |why| BooleanError::EdgeInFace {
        edge: e,
        face: f,
        gap: EdgeInFaceGap::Unread(why),
    };
    // Where the edge lies matters only where both its faces go into the
    // face's material: where they do not, the parting is not asked
    // whatever `read` left open.
    let unless_out =
        |read: BooleanError, refuse: &dyn Fn(_) -> _| match walls_inside(body, e, f, band) {
            Ok(Some(_)) => refuse(read),
            // A definite `Crossed` cannot hold of an edge lying in the face's
            // interior: a face of the edge leaving on the material side would
            // part two sectors of the face's material, which no solid holds.
            // So the edge does not lie in the face.
            Ok(None)
            | Err(BooleanError::EdgeInFace {
                gap: EdgeInFaceGap::Crossed,
                ..
            }) => Ok(None),
            // The walls' own refusals (a wall tangent to the face, a wall
            // with no normal) presuppose the edge lies in the face; where
            // that is what is unread, the refusal is the unread one.
            Err(_) if matches!(read, BooleanError::EdgeInFace { .. }) => Err(read),
            Err(other) => Err(other),
        };
    // A screw's section says that the two cross, where a search of a wall
    // that they come to at a slant may not tell it.
    if super::reduce::crosses_by_the_section((body, e), f, band) {
        return Ok(None);
    }
    let on = match carrier_on_surface(body, &carrier, (t0, t1), f, band) {
        Ok(Placed::On(lies)) => Ok(Some(lies)),
        Ok(Placed::Off | Placed::EndOnly) => Ok(None),
        // Nothing says the edge lies along no piece of the face, and
        // something relates the two (an end on it, a crossing of its
        // boundary, a record of the pair): it is read as an in-band
        // carrier is, and refuses where both its faces go into the
        // face's material. No point of it is sampled to say otherwise.
        Ok(Placed::Unread(gap)) => Err(BooleanError::EdgeInFace {
            edge: e,
            face: f,
            gap,
        }),
        Err(read) => Err(read),
    };
    let lies = match on {
        Ok(Some(lies)) => lies,
        Ok(None) => return Ok(None),
        Err(read) => return unless_out(read, &unplaced),
    };
    let along = Span::new(&carrier, (t0, t1));
    let Cuts { at, unread: missed } = cuts(body, contacts, named, e, f, &along, band)?;
    // An edge with an unread crossing is divided first too: [`divide`]
    // reads the crossing again and refuses, where parting the edge whole
    // would pass it over.
    let divided = !names.ends || !at.is_empty() || missed.is_some();
    let held = Held {
        divides: divided,
        lies,
    };
    if names.record {
        return Ok(Some(held));
    }
    let ends: Vec<T> = core::iter::once(t0)
        .chain(at.into_iter().rev())
        .chain(core::iter::once(t1))
        .collect();
    // Whether the face holds the point is read here first, so the door's
    // margin in band is the operands' geometry.
    let read = |t| piece_reading(body, f, carrier.eval(t), band, DoorInBand::Containment);
    let mut on_boundary: Vec<T> = Vec::new();
    let of_middle = |piece: &[T]| {
        let reading = read(geom::mid_param(piece[0], piece[1]));
        if matches!(reading, Ok(PieceRead::OnBoundary)) {
            on_boundary.extend_from_slice(piece);
        }
        reading
    };
    match pieces_hold(ends.windows(2), of_middle) {
        Ok(true) => return Ok(Some(held)),
        // The pieces run between the crossings that are read, so past an
        // unread one, none of them in the face does not say that the edge
        // lies out of it.
        Ok(false) => {
            if let Some(read) = missed {
                return unless_out(read, &Err);
            }
        }
        Err(stop) => {
            let read = stop.kept(unread)?;
            return match missed {
                Some(missed) => unless_out(missed, &Err),
                None => unplaced(read),
            };
        }
    }
    // A middle on `f`'s boundary does not say that the piece is out of
    // `f`: the piece may cross the boundary there with no record naming
    // the crossing. It is asked again halfway to each of its ends. One on
    // the boundary at all three is taken to run along an edge of `f`: two
    // edges on one locus, the census's to read
    // (`CensusContact::EdgeEdgeOverlap`). Three points do not prove it: a
    // boundary that touches the piece at just those reads the same.
    let beside = on_boundary.chunks_exact(2).flat_map(|piece| {
        let middle = geom::mid_param(piece[0], piece[1]);
        [piece[0], piece[1]].map(|end| geom::mid_param(end, middle))
    });
    let refusal = match pieces_hold(beside, read) {
        Ok(false) => return Ok(None),
        Ok(true) => BooleanError::EdgeInFace {
            edge: e,
            face: f,
            gap: EdgeInFaceGap::Unrecorded,
        },
        Err(stop) => stop.kept(unread)?,
    };
    unless_out(refusal, &Err)
}

/// **Whether `f` holds one of [`holding`]'s pieces**, in piece order, each
/// read by `read`: a piece it holds answers, past a piece kept ahead of it
/// ([`climb_any`]: any piece in the face says the edge lies in it). One
/// question, [`SlitRead::EdgeInFace`]: which piece it was, [`holding`] does
/// not ask.
///
/// # Errors
///
/// No piece is held and one is not read: the one [`PieceUnread::standing`]
/// ranks first. Or a piece's refusal of the whole query.
fn pieces_hold<P>(
    pieces: impl IntoIterator<Item = P>,
    mut read: impl FnMut(P) -> Result<PieceRead, BooleanError>,
) -> Result<bool, PieceStop> {
    // any-climb: pin — an_unread_piece_refuses_ahead_of_an_earlier_in_band_one
    climb_any(
        SlitRead::EdgeInFace,
        pieces,
        |p| match read(p) {
            Ok(PieceRead::In) => Ok(true),
            Ok(PieceRead::NotIn | PieceRead::OnBoundary) => Ok(false),
            Ok(PieceRead::Unread(why)) => Err(PieceUnread::Door(why)),
            Err(read) => Err(PieceUnread::Read(read)),
        },
        PieceUnread::standing,
    )
    .map_err(PieceStop::of)
}

/// How the reading of an edge's pieces stopped ([`pieces_hold`]).
#[derive(Debug)]
enum PieceStop {
    /// No piece is in the face, and one was not placed.
    Kept(PieceUnread),
    /// A refusal of the whole query, whatever another piece reads.
    Query(PieceUnread),
}

impl PieceStop {
    fn of(why: PieceUnread) -> Self {
        match why.standing() {
            Ok(_) => Self::Kept(why),
            Err(Aborts) => Self::Query(why),
        }
    }

    /// The refusal of the piece that was not placed, which says nothing of the
    /// edge where nothing else says that it lies in the face, a door's by
    /// `unread`.
    ///
    /// # Errors
    ///
    /// A refusal of the whole query.
    fn kept(
        self,
        unread: impl FnOnce(Option<ContainError>) -> BooleanError,
    ) -> Result<BooleanError, BooleanError> {
        let refused = |why| match why {
            PieceUnread::Door(why) => unread(why),
            PieceUnread::Read(read) => read,
        };
        match self {
            Self::Kept(why) => Ok(refused(why)),
            Self::Query(why) => Err(refused(why)),
        }
    }
}

/// Why a piece of an edge was not placed against a face ([`pieces_hold`]).
#[derive(Debug)]
enum PieceUnread {
    /// The containment door places no point of the piece: its refusal, or
    /// `None` where a curved region gives no verdict.
    Door(Option<ContainError>),
    /// The reading's own refusal.
    Read(BooleanError),
}

impl PieceUnread {
    /// How the refusal stands in the ladder: a piece the door could not
    /// place as the door's refusal states ([`ContainError::refusal`], the
    /// one table [`super::fate`]'s ring rehoming reads too), a limit ahead
    /// of a piece read in band, and a refusal of the whole query (a corrupt
    /// face, two readings of an arc's end that contradict) an abort; a
    /// curved region that gives no verdict a limit; the read's own refusal
    /// as the Boolean states it ([`BooleanError::refusal`]).
    fn standing(&self) -> Result<Refusal, Aborts> {
        match self {
            Self::Door(Some(why)) => why.refusal(),
            Self::Door(None) => Ok(Refusal::Limit),
            Self::Read(read) => read.refusal(),
        }
    }
}

/// Where records cut an edge along a face's boundary ([`cuts`]).
struct Cuts<T> {
    /// The edge's parameters at the crossings read, from its far end back.
    at: Vec<T>,
    /// The refusal of the first record whose crossing is not read: a gap
    /// of the reader's, or a crossing or its order along the edge in band.
    /// The edge then crosses the boundary at a point `at` lacks, so its
    /// pieces do not say where it lies ([`holding`]).
    unread: Option<BooleanError>,
}

/// Where along `along`, edge `e`'s span, the records `named` place a
/// crossing of `e` with `f`'s loops, each read as [`divide`] reads it
/// ([`crossing_named`]). A shared run ([`EdgeInFaceGap::Overlap`]) is no
/// unread crossing: where the edge leaves it for `f`, a vertex-on-edge
/// record names the boundary edge's end there.
fn cuts<T: geom::StoresFoot>(
    body: &Body<T>,
    contacts: &ContactRecords,
    named: &[&Contact],
    e: EdgeKey,
    f: FaceKey,
    along: &Span<'_, T>,
    band: Band,
) -> Result<Cuts<T>, BooleanError> {
    let loops = [(f, body.proven_face(f).edge_set())];
    let mut at: Vec<T> = Vec::new();
    let mut unread = None;
    for record in named {
        let crossings = match crossing_named(body, contacts, record, e, &loops, along, band) {
            Ok(crossings) => crossings,
            Err(BooleanError::EdgeInFace {
                gap: EdgeInFaceGap::Overlap,
                ..
            }) => continue,
            Err(read @ (BooleanError::EdgeInFace { .. } | BooleanError::Escalated { .. })) => {
                unread.get_or_insert(read);
                continue;
            }
            Err(other) => return Err(other),
        };
        // From the far end back; a point read twice is one cut.
        for crossing in crossings {
            let at_one_point = || BooleanError::EdgeInFace {
                edge: e,
                face: f,
                gap: EdgeInFaceGap::AtACrossing,
            };
            match slot_from_far_end(
                along.carrier(),
                at.iter().copied(),
                crossing.at,
                at_one_point,
                band,
            ) {
                Ok(slot) => at.insert(slot, crossing.at),
                Err(BooleanError::EdgeInFace { .. }) => {}
                Err(read @ BooleanError::Escalated { .. }) => {
                    unread.get_or_insert(read);
                }
                Err(other) => return Err(other),
            }
        }
    }
    Ok(Cuts { at, unread })
}

/// **Where an edge's carrier lies against a face's surface**
/// ([`carrier_on_surface`]).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Placed {
    /// On the surface over the whole span, at the margin the pose's
    /// `Lies` carries (the within-band reader's), which a parting of a
    /// curve cites ([`edge_on_face`]).
    On(geom_core::MarginDiag),
    /// Off it along every piece of the span.
    Off,
    /// Along one end of the face's spline chart at most ([`chart_beside`]),
    /// so inside no face on the chart. Whether it is on that end is not
    /// said.
    EndOnly,
    /// Not read: the gap a reader that needs the answer refuses with.
    Unread(EdgeInFaceGap),
}

/// **Where edge carrier `carrier`, over `(t0, t1)`, lies against face
/// `f`'s surface** ([`Placed`]): on it, off it along every piece, or
/// unread. A line, a circle or an ellipse against a plane, a sphere, a
/// spheroid, a cylinder of either section, a cone or a torus is read by the
/// curve × face pose ([`geom_brep::curve_face::pose()`], the one reading of whether a span
/// lies on a surface): `Lies` is on; `Apart`, `Tangent`, `Through` and
/// `Isolated` are off; a rung read in band escalates as the coincidence;
/// a pose with no closed form (a refused meter, an arm not built) is unread
/// ([`EdgeInFaceGap::CarrierUnread`]). No line lies along a piece of a
/// sphere or a spheroid, or of any torus, a quartic, which meets a line in
/// four points at most: off, by degree, before any pose.
///
/// A spiric lies in its own plane, so against a plane it reads by the
/// spiric × plane arm's pose, as a conic does. A spline can lie on a
/// surface along part of its length only, so no point of it says where
/// the rest lies: the curve × face table's composite door reads its whole
/// span ([`spline_on_analytic`]), on a plane that holds all of it, and
/// off an analytic surface that every piece of it is clear of or crosses
/// at isolated points, as a spline ending on a plane is. A spiric lies
/// along no piece of a sphere, a cylinder or a cone by degree, and on a
/// ring torus lies along a piece only where along all of it; either way
/// it reads off where a point of its span reads off
/// ([`spiric_on_curved`]). A spline the door places neither way (on its
/// own curved surface, touching a surface, or in a plane along part of
/// its span) is unread ([`EdgeInFaceGap::CarrierUnread`]); nothing reads
/// a spiric on a curved surface. Any carrier against a spline face reads
/// off where the curve × face table's spline-face arm meets it with the
/// chart at isolated transverse points only ([`chart_crosses`]), is told
/// where the two meet along an end of the chart at most
/// ([`chart_beside`]), and is unread otherwise
/// ([`EdgeInFaceGap::SplineFace`]). The rider reading and the germ's
/// closed-edge reading (`sectors::closed_reach`) both ask here.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where the pose reads a rung in band;
/// [`BooleanError::ClassificationInvariant`] for the pose's fault.
pub(super) fn carrier_on_surface<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    f: FaceKey,
    band: Band,
) -> Result<Placed, BooleanError> {
    let surface = body.proven_face(f).expect_described();
    conic_or_line_on(carrier, (t0, t1), surface, band)
}

/// [`carrier_on_surface`] on `surface` itself.
fn conic_or_line_on<T: crate::props::AtRestPolicy>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Placed, BooleanError> {
    match (carrier, surface) {
        // No line lies along any piece of a sphere or a spheroid, which it
        // meets in two points at most, or of any torus (a quartic meets a
        // line in four points at most): a degree argument, as for a spiric
        // on a quadric below, so no pose is asked.
        (
            geom::Curve3::Line(_),
            geom::Surface::Sphere { .. }
            | geom::Surface::Spheroid { .. }
            | geom::Surface::Torus { .. },
        ) => Ok(Placed::Off),
        (
            geom::Curve3::Line(_) | geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..),
            geom::Surface::Plane { .. },
        ) => carrier_pose(carrier, (t0, t1), surface, band),
        // A conic on a torus is read as on any curved quadric: the pose's
        // `Lies` is the within-band reader's, which reads a Villarceau
        // circle on its torus, so no second reading of `Lies` stands here.
        (
            geom::Curve3::Line(_) | geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..),
            geom::Surface::Sphere { .. }
            | geom::Surface::Spheroid { .. }
            | geom::Surface::Cylinder { .. }
            | geom::Surface::Cone(_),
        )
        | (geom::Curve3::Line(_), geom::Surface::EllipticCylinder { .. })
        | (geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..), geom::Surface::Torus { .. }) => {
            carrier_pose(carrier, (t0, t1), surface, band)
        }
        // Where a conic meets this wall is not what is asked: it lies along no
        // piece of the wall where a point of it is off.
        (
            geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..),
            geom::Surface::EllipticCylinder { .. },
        ) => conic_on_elliptic(carrier, (t0, t1), surface, band),
        (
            &geom::Curve3::Spiric { offset, .. },
            geom::Surface::Sphere { .. }
            | geom::Surface::Cylinder { .. }
            | geom::Surface::Cone(_)
            | geom::Surface::Torus { .. },
        ) => spiric_on_curved(carrier, (t0, t1), offset, surface, band),
        // A carrier the table reads by the spiric × plane door: its pose,
        // in the plane where it lies and otherwise meeting it at four
        // points at most.
        _ if geom_brep::curve_face::route(carrier.kind(), surface.kind()).door
            == geom_brep::curve_face::Door::SpiricPlane =>
        {
            carrier_pose(carrier, (t0, t1), surface, band)
        }
        (geom::Curve3::Spiric { .. } | geom::Curve3::Nurbs(_), _)
            if surface.spline_chart().is_none() =>
        {
            Ok(spline_on_analytic(carrier, (t0, t1), surface, band))
        }
        _ => Ok(match surface.spline_chart() {
            Some(chart) if chart_crosses(carrier, (t0, t1), (surface, chart), band) => Placed::Off,
            Some(chart) if chart_beside(carrier, chart, band) => Placed::EndOnly,
            Some(_) => Placed::Unread(EdgeInFaceGap::SplineFace),
            // A spindle sheet, or a spline or a spiric against a spheroid,
            // which no arm above reads.
            None => Placed::Unread(EdgeInFaceGap::CarrierUnread),
        }),
    }
}

/// **Whether `carrier` meets spline `chart`, `surface`'s, at isolated points
/// only over `(t0, t1)`**: a flat curve against a screw's wall by the wall's
/// row at its height ([`geom_brep::screw_stand::crosses_a_row`]), and
/// otherwise the curve × face table's spline-face arm
/// ([`geom_brep::NurbsLane::chart_meetings`]) read every box of the span
/// and the chart clear of the band or holding one transverse meeting, so
/// no piece of the span lies on the chart. A refusal, or a scalar with
/// no certified lane, is no reading that the carrier is on. The arm is
/// read on the scalar's certifying lane and not through
/// [`geom_brep::curve_face::cross()`], whose spline-face method reads a
/// line alone.
fn chart_crosses<T: crate::props::AtRestPolicy>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    (surface, chart): (&geom::Surface<T>, &geom::NurbsSurface<T>),
    band: Band,
) -> bool {
    if geom_brep::screw_stand::crosses_a_row(surface, (carrier, (t0, t1)), band).is_some() {
        return true;
    }
    geom::surfaces::screw::screw_took_general_route(surface, "a curve against a face");
    let route = geom_brep::curve_face::route(carrier.kind(), geom::SurfaceKind::Nurbs);
    route.implemented
        && route.door == geom_brep::curve_face::Door::SplineFace
        && matches!(
            T::spline_chart_meetings(carrier, (t0.min(t1), t0.max(t1)), chart, band, None),
            Some(Ok(_))
        )
}

/// **Whether spline `chart` meets `carrier` along one end of the chart at
/// most**, as a loft's wall meets its end rim: a plane holds the carrier,
/// every control point of the chart off that end is definitely on one side
/// of it, and none of the end is on the other. The carrier then lies inside
/// no face on the chart, whatever its trim and whatever the edge's span.
///
/// A point of the chart is the weighted mean of its control points, the
/// weights positive ([`geom::NurbsSurface::new`] refuses any other), and the
/// points off an end have no share on that end alone. So the chart meets the
/// plane on that end, an edge of its domain, which no face on it holds
/// inside.
///
/// The end itself is read to the band's zero, and so is a spline carrier. How
/// far the end falls short of the plane and how far the carrier leaves it come
/// off the height of the points off the end before that is read. A chart that
/// leaves the plane at a grazing angle stays within the band of it for a
/// stretch past its end, and the answer says nothing of that stretch
/// (`work/sectarms/a-wall-that-grazes-its-end-plane-is-beside-an-edge-within-the-band-of-it.md`).
///
/// A conic is held by its own plane. A line is held by a pencil of them,
/// and the one tried stands square between the outermost two ways from the
/// line to the points off the end and to those of the end that are clear of
/// the line. A plane that parts them from the line exists where the ways fit
/// in half a turn, and then this one does, up to the band: where the points
/// stand within some bands of every plane that would do, this one can read
/// in the band, and the answer is no.
///
/// A spline lies in the hull of its control points, so a plane that holds
/// those holds it. Where they all lie on their chord the pencil about the
/// chord is tried, as for a line. Where one is clear of the chord, the plane
/// through the chord and the farthest of them is, and it has to hold the
/// others. Between the two, where the farthest is in the band, the plane would
/// turn on its noise, and the answer is no. A spline whose ends meet has no
/// chord and is not read, nor is any other carrier.
fn chart_beside<T: Decide>(
    carrier: &geom::Curve3<T>,
    chart: &geom::NurbsSurface<T>,
    band: Band,
) -> bool {
    let (nu, nv) = chart.control_counts();
    let net = chart.control();
    let parted = |on_end: &dyn Fn(usize, usize) -> bool| {
        let (end, off): (Vec<_>, Vec<_>) = (0..net.len()).partition(|&k| on_end(k / nv, k % nv));
        let points = |of: Vec<usize>| of.into_iter().map(|k| net[k]).collect::<Vec<_>>();
        points_beside(carrier, &points(end), &points(off), band)
    };
    parted(&|iu, _| iu == 0)
        || parted(&|iu, _| iu + 1 == nu)
        || parted(&|_, iv| iv == 0)
        || parted(&|_, iv| iv + 1 == nv)
}

/// [`chart_beside`] for one end: its control points, and the chart's others.
fn points_beside<T: Decide>(
    carrier: &geom::Curve3<T>,
    end: &[Point3<T>],
    off: &[Point3<T>],
    band: Band,
) -> bool {
    let read = |h: T| crate::validate::decide(SlitRead::RiderOnCurved, Margin::of(h), band);
    // The plane given by its heights, holding the carrier's points `held`.
    let beside = |held: &[Point3<T>], height: &dyn Fn(Point3<T>) -> T| {
        let short = end.iter().fold(T::zero(), |k, p| k.max(-height(*p)));
        let left = held.iter().fold(T::zero(), |k, p| k.max(height(*p).abs()));
        let past = |p: &Point3<T>| read(height(*p) - short - left);
        let at_zero = |p: &Point3<T>| read(height(*p));
        held.iter().all(|p| matches!(at_zero(p), Ok(Sign::Zero)))
            && off.iter().all(|p| matches!(past(p), Ok(Sign::Positive)))
            && end
                .iter()
                .all(|p| matches!(at_zero(p), Ok(Sign::Zero | Sign::Positive)))
    };
    let about = |line: &geom::Line<T>, held: &[Point3<T>]| {
        let off_line =
            |p: &&Point3<T>| matches!(read(from_line(line, **p).norm()), Ok(Sign::Positive));
        let ways: Vec<_> = off
            .iter()
            .chain(end.iter().filter(off_line))
            .map(|p| from_line(line, *p).normalize())
            .collect();
        // Where the ways fit in half a turn, the farthest from any one
        // is an outermost, and the farthest from that is the other. A
        // choice of plane only: `beside` decides.
        let turned_from = |from: geom_core::Vec3<T>| {
            ways.iter().fold(from, |kept, way| {
                kept_where(from.dot(kept) - from.dot(*way), kept, *way)
            })
        };
        ways.first().is_some_and(|first| {
            let one = turned_from(*first);
            let other = turned_from(one);
            // Their bisector, and where they are half a turn apart and
            // have none, the ways square to them.
            let square = line.dir.get().cross(one - other);
            [one + other, square, -square].into_iter().any(|way| {
                let way = way.normalize();
                beside(held, &|p| way.dot(from_line(line, p)))
            })
        })
    };
    match carrier {
        geom::Curve3::Line(line) => about(line, &[]),
        geom::Curve3::Nurbs(spline) => {
            let net = spline.control();
            let (first, chord) = (net[0], net[net.len() - 1] - net[0]);
            if !matches!(read(chord.norm()), Ok(Sign::Positive)) {
                return false;
            }
            let line = geom::Line {
                origin: first,
                dir: geom_core::UnitVec3::along(chord),
            };
            let farthest = net.iter().fold(geom_core::Vec3::zero(), |kept, p| {
                let way = from_line(&line, *p);
                kept_where(way.dot(way) - kept.dot(kept), kept, way)
            });
            match read(farthest.norm()) {
                Ok(Sign::Zero) => about(&line, net),
                Ok(Sign::Positive) => {
                    let square = line.dir.get().cross(farthest).normalize();
                    [square, -square]
                        .into_iter()
                        .any(|way| beside(net, &|p| way.dot(p - first)))
                }
                Ok(Sign::Negative) | Err(_) => false,
            }
        }
        geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..) => carrier
            .conic()
            .is_some_and(|c| beside(&[], &|p| c.height_of(p)) || beside(&[], &|p| -c.height_of(p))),
        geom::Curve3::Spiric { .. } | geom::Curve3::Periodic(_) => false,
    }
}

/// `p` from its own foot on `line`, so that a height read of it keeps its
/// digits however far along the line `p` stands.
fn from_line<T: geom_core::Real>(line: &geom::Line<T>, p: Point3<T>) -> geom_core::Vec3<T> {
    p - line.at(line.param(p))
}

/// `kept` where `less` is zero or below, and `other` past it.
fn kept_where<T: geom_core::Real>(
    less: T,
    kept: geom_core::Vec3<T>,
    other: geom_core::Vec3<T>,
) -> geom_core::Vec3<T> {
    let pick = |kept: T, other: T| less.select_le_zero(kept, other);
    geom_core::Vec3::new(
        pick(kept.x, other.x),
        pick(kept.y, other.y),
        pick(kept.z, other.z),
    )
}

/// **Whether `carrier` over `(t0, t1)` lies on `surface`, by the curve ×
/// face pose** ([`carrier_on_surface`]'s reading of a built analytic
/// pair): `Lies` is on, every other class off; a rung in band is the
/// edge's coincidence with the face, escalated; a refusal by the noise meter is off where one point
/// reads off past the noise ([`off_by_a_point`]) and unread otherwise; a
/// pose with no closed form is unread.
///
/// # Errors
///
/// [`BooleanError::Escalated`] for a rung in band;
/// [`BooleanError::ClassificationInvariant`] for the pose's fault.
fn carrier_pose<T: geom_brep::ScalarLanes>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Placed, BooleanError> {
    use geom_brep::curve_face::{Pose, PoseRefusal};
    let span = geom_brep::curve_pair::Span::new(carrier, (t0, t1));
    match geom_brep::curve_face::pose(&span, surface, band).map_err(|u| u.why) {
        Ok(Pose::Lies(margin)) => Ok(Placed::On(margin)),
        Ok(Pose::Apart | Pose::Tangent(_) | Pose::Isolated(_) | Pose::Through(_)) => {
            Ok(Placed::Off)
        }
        Err(PoseRefusal::Meter { rung, .. }) => {
            Ok(off_by_a_point(carrier, (t0, t1), surface, rung, band))
        }
        Err(refused) => unposed(refused, surface.kind()),
    }
}

/// **A pose's refusal as [`Placed`]**: a rung in band is the edge's coincidence
/// with a face of the kind `on`, escalated;
/// an arm not built, a meter, and the within-band reader's kernel limit, where
/// nothing decided whether the carrier lies on the surface, are unread.
///
/// # Errors
///
/// As [`carrier_pose`].
fn unposed(
    refused: geom_brep::curve_face::PoseRefusal,
    on: geom::SurfaceKind,
) -> Result<Placed, BooleanError> {
    use geom_brep::curve_face::PoseRefusal;
    match refused {
        PoseRefusal::InBand { diag, .. } => Err(AskedReading::of_lying_pose(diag, on).raise()),
        PoseRefusal::Unbuilt(_) | PoseRefusal::KernelLimit(_) | PoseRefusal::Meter { .. } => {
            Ok(Placed::Unread(EdgeInFaceGap::CarrierUnread))
        }
        PoseRefusal::Fault(what) => Err(BooleanError::ClassificationInvariant { what }),
    }
}

/// **A circle or an ellipse against an elliptic cylinder's wall**: on it, or
/// off it, by [`geom_brep::curve_face::conic_elliptic::rides`].
///
/// # Errors
///
/// [`carrier_pose`]'s.
fn conic_on_elliptic<T: geom_brep::ScalarLanes>(
    carrier: &geom::Curve3<T>,
    params: (T, T),
    wall: &geom::Surface<T>,
    band: Band,
) -> Result<Placed, BooleanError> {
    let span = geom_brep::curve_pair::Span::new(carrier, params);
    match geom_brep::curve_face::conic_elliptic::rides(&span, wall, band) {
        Ok(Some(margin)) => Ok(Placed::On(margin)),
        Ok(None) => Ok(Placed::Off),
        Err(refused) => unposed(refused, wall.kind()),
    }
}

/// **A conic the pose's noise meter refused, read off by one point**
/// ([`carrier_pose`]'s second reading of a `Meter` refusal on
/// [`geom_brep::curve_face::PoseRung::Noise`]): five points of the conic's
/// whole turn ([`even_points`]), each point's linearized residual on the
/// surface ([`geom_brep::implicit::implicit_residual`], metres) read past
/// the noise the meter measured
/// ([`geom_brep::curve_face::pose::conic_quadric_noise`], computed as the
/// pose computes it): `|residual| − noise`, decided by `SlitRead::RiderOnCurved`
/// on the boolean's band.
///
/// One point decided off past that noise proves the conic does not lie on
/// the quadric along any piece: the residual's error is within the noise
/// at every point of the carrier, so the true residual there is off the
/// band too, and a conic lies on a quadric along a piece only where its
/// whole carrier does. A residual within the noise proves nothing (the
/// meter refused because the representation's error swamps the band), so
/// any other reading, and any meter refusal of another rung, leaves the
/// refusal standing: unread, never on and never escalated.
///
/// Kept from the sampled reading these pairs had before the pose read
/// them, as the interim of
/// `work/germ/the-curve-face-poses-noise-meter-refuses-a-circle-on-a-cylinder-stored-far.md`
/// (the pose read in a frame local to the carrier), and retired when
/// that lands.
fn off_by_a_point<T: Decide>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    surface: &geom::Surface<T>,
    rung: geom_brep::curve_face::PoseRung,
    band: Band,
) -> Placed {
    let unread = Placed::Unread(EdgeInFaceGap::CarrierUnread);
    if rung != geom_brep::curve_face::PoseRung::Noise
        || !matches!(
            carrier,
            geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..)
        )
    {
        return unread;
    }
    let span = geom_brep::curve_pair::Span::new(carrier, (t0, t1));
    let Some(noise) = geom_brep::curve_face::pose::conic_quadric_noise(&span, surface) else {
        return unread;
    };
    let off = even_points(carrier, t0, 5).into_iter().any(|q| {
        let residual = geom_brep::implicit::implicit_residual(surface, q);
        matches!(
            crate::validate::decide(
                SlitRead::RiderOnCurved,
                Margin::of(residual.abs() - noise),
                band
            ),
            Ok(Sign::Positive)
        )
    });
    if off { Placed::Off } else { unread }
}

/// `n` points of conic `carrier` equispaced over its whole turn from
/// parameter `t0`, distinct: the `k`th at `t0 + k · 2π / n`. The turn is
/// a conic's period ([`geom::conic_period`]): read on a circle or an
/// ellipse only ([`off_by_a_point`]).
fn even_points<T: Decide>(carrier: &geom::Curve3<T>, t0: T, n: u32) -> Vec<Point3<T>> {
    let count = |m: u32| (0..m).fold(T::zero(), |c, _| c + T::one());
    let step = geom::conic_period::<T>().length() / count(n);
    (0..n).map(|k| carrier.eval(t0 + step * count(k))).collect()
}

/// **Where a spline carrier, over `(t0, t1)`, lies against an analytic
/// surface**, by the curve × face table's composite door
/// ([`geom_brep::curve_face::cross()`]). It is on where the door proves the
/// whole span within the band's zero of a plane, at that reading's margin,
/// and off where the door reads every piece of the span clear of the surface,
/// monotone across it, or turning back from it once: a touch is off, as a
/// tangent conic's is ([`carrier_pose`]). A piece alone within the band of the
/// surface refuses there and is unread.
fn spline_on_analytic<T: geom_brep::ScalarLanes>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Placed {
    use geom_brep::curve_face::{Door, Pose, cross, route};
    let unread = Placed::Unread(EdgeInFaceGap::CarrierUnread);
    let route = route(carrier.kind(), surface.kind());
    if !route.implemented || route.door != Door::SplineComposite {
        return unread;
    }
    let span = Span::new(carrier, (t0.min(t1), t0.max(t1)));
    match cross(&span, surface, band) {
        Ok(met) => match met.pose {
            Pose::Lies(margin) => Placed::On(margin),
            _ => Placed::Off,
        },
        Err(_) => unread,
    }
}

/// The rows [`spiric_on_curved`] reads a spiric's regime under
/// ([`geom::spiric_regime`]): its offset off zero, and short of `R − r`.
const RIDER_SPIRIC_REGIME: geom::SpiricRegimeSites<SlitRead> = geom::SpiricRegimeSites::of(
    SlitRead::RiderSpiricOffAxis,
    [
        SlitRead::RiderSpiricTwoOvals,
        SlitRead::RiderSpiricTwoOvalsFloor,
    ],
);

/// **Where spiric `carrier`, over `(t0, t1)`, lies against sphere,
/// cylinder, cone or ring torus `surface`**: off it along every piece
/// wherever its section is in the two-oval regime and a point of the
/// span's interior reads definitely off; otherwise unread. Never on.
///
/// **On a ring torus** the certificate is the identity one
/// ([`geom_brep::variety`], its spiric form), not a degree bound. A torus
/// decided not a ring is unread, and one whose ring is in band escalates. A
/// spiric on its own torus decides on at every sample, which certifies
/// nothing between them, so it stays unread.
///
/// **The degree certificate.** For `d` the offset, the section is an
/// irreducible quartic wherever `d ≠ 0`. In its plane, with `x` along `m`,
/// `z` along the axis and `s = x² + z²`, it is
/// `(s + A)² − 4R²x² − 4R²d² = 0`, with `A = d² + R² − r²`. Its quartic
/// part `s²` has no real linear factor, so a real factorisation is into
/// two quadrics `s + a·x + c·z + b`. Matching coefficients forces `c = 0`,
/// `a = ±2R`, `b = A` and then `d = 0`: the two meridian circles. A
/// factorisation over ℂ alone is a conjugate pair `G·Ḡ`, whose real points
/// are those of `Re G = Im G = 0`, four at most, while the oval has
/// infinitely many.
///
/// The arm admits only the two-oval regime, `0 < |d| < R − r`, read
/// from [`geom::spiric_regime`] ([`RIDER_SPIRIC_REGIME`]), the predicate
/// [`geom::Curve3::spiric`] mints under. The argument needs only `d ≠ 0`, so the `R − r` bound is
/// conservative rather than required. It is kept because the carrier is
/// defined only there: from `R − r` on its radicand goes negative, which
/// is poison. Offset zero (two circles), the offsets from `R − r` on, and
/// any offset decided in the zero band of either end read unread.
///
/// None of the three quadrics holds a plane, so each meets the spiric's
/// plane in a curve of degree two at most:
/// - a sphere in a circle, a point or nothing;
/// - a cylinder in an ellipse (a circle where the plane is square to the
///   axis), or, where the plane is parallel to the axis, two lines, one
///   or none;
/// - a cone in a conic, or, through its apex, two lines, one, or the apex
///   alone.
///
/// By Bézout the spiric shares at most eight points with any of these,
/// so it lies along no piece of the surface. This is the
/// `(Line, Sphere | Torus)` arm's argument, a degree bound rather than a
/// sampled identity.
///
/// **The band.** The certificate is a statement about the carriers. A
/// spiric can still run within the band of the surface over its whole
/// span without lying on it: one at offset `d` hugs the cylinder about
/// its meridian circle to `d² / 2(R − r)`. So the reading also needs a
/// point of the span's interior, at a quarter, a half or three quarters,
/// decided definitely off the surface (`SlitRead::RiderOnCurved`). A span
/// decided on the surface at all three is unread. A shorter stretch in
/// band between points read off is a touch, which no curve × face door
/// reads for a spiric yet (`geom_brep::curve_face::route`'s
/// `Door::Spiric`).
///
/// # Errors
///
/// [`BooleanError::Escalated`] where the regime, or a sample with none
/// off, is in the band's gap, as the conic arms beside it escalate.
fn spiric_on_curved<T: Decide>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    offset: T,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Placed, BooleanError> {
    let unread = Placed::Unread(EdgeInFaceGap::CarrierUnread);
    let Some(ring) = carrier.spiric_torus() else {
        return Ok(unread);
    };
    if geom::spiric_regime(ring, offset, T::zero(), RIDER_SPIRIC_REGIME, band)?
        != geom::SpiricRegime::TwoOvals
    {
        return Ok(unread);
    }
    let Some(variety) = Variety::of(surface) else {
        return Ok(unread);
    };
    let points: Vec<_> = [T::from_f64(0.25), T::from_f64(0.5), T::from_f64(0.75)]
        .into_iter()
        .map(|f| carrier.eval(t0 + (t1 - t0) * f))
        .collect();
    Ok(
        match variety.read_piece(&points, SlitRead::RiderOnCurved, band)? {
            Piece::Off => Placed::Off,
            Piece::Sampled => unread,
        },
    )
}

/// **A conic of a torus's own reads on the torus face through
/// [`carrier_on_surface`], and a conic a thousandth (a Villarceau
/// circle, a millionth) off it reads off; the samples along a closed
/// span are distinct.** The band is pinned at ε = 1e-9, the scale the
/// near misses are about. Two misses meet the torus at their parameter
/// `0`, so a sampler that reads only there reads them on.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torus_rows {
    use core::f64::consts::TAU;

    use geom_core::{Band, Point3, Tol, Vec3};

    fn circle(
        center: Point3<f64>,
        axis: Vec3<f64>,
        radius: f64,
        u_ref: Vec3<f64>,
    ) -> geom::Curve3<f64> {
        geom::Curve3::Circle(geom::Circle::new(
            geom::Frame::new(center, axis, u_ref),
            geom_core::Size::fixture(radius),
        ))
    }

    #[test]
    fn a_torus_conic_reads_on_it_and_a_near_miss_does_not() {
        let (body, face) = crate::boxes::tests::torus_wall(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            3.0,
            1.0,
            (0.0, 1.0),
            (0.0, 1.0),
        );
        let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        let (s, c) = (1.0 / 3.0, (8.0f64 / 9.0).sqrt());
        let villarceau = |radius| {
            circle(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(-s, 0.0, c),
                radius,
                Vec3::new(c, 0.0, s),
            )
        };
        let top = |radius| {
            circle(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::unit_z(),
                radius,
                Vec3::unit_x(),
            )
        };
        let meridian = |x| {
            circle(
                Point3::new(x, 0.0, 0.0),
                Vec3::unit_y(),
                1.0,
                Vec3::unit_x(),
            )
        };
        let rows = [
            ("a parallel", top(3.0), true),
            ("a meridian", meridian(3.0), true),
            ("a Villarceau circle", villarceau(3.0), true),
            (
                "a circle across the tube",
                circle(
                    Point3::new(0.0, 0.0, 0.5),
                    Vec3::unit_z(),
                    3.0,
                    Vec3::unit_x(),
                ),
                false,
            ),
            ("the top parallel, 1e-3 wide", top(3.0 + 1e-3), false),
            (
                "the top parallel tilted 1e-3, through (0, 3, 1)",
                circle(
                    Point3::new(0.0, 0.0, 1.0),
                    Vec3::new(1e-3, 0.0, 1.0).normalize(),
                    3.0,
                    Vec3::unit_y(),
                ),
                false,
            ),
            ("a meridian shifted 1e-3", meridian(3.001), false),
            // On within the band, its first sample on the torus and its
            // offset largest a quarter turn on: a margin read off the
            // samples alone states it on at none.
            (
                "the outer equator moved 5e-11 along y",
                circle(
                    Point3::new(0.0, 5e-11, 0.0),
                    Vec3::unit_z(),
                    4.0,
                    Vec3::unit_x(),
                ),
                true,
            ),
            (
                "an ellipse of semi-axes 3 and 3.001 in the top plane, through (3, 0, 1)",
                geom::Curve3::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
                    geom_core::Size::fixture(3.0),
                    geom_core::Size::fixture(3.001),
                )),
                false,
            ),
            (
                "a Villarceau circle 1e-6 wide",
                villarceau(3.0 + 1e-6),
                false,
            ),
        ];
        for (what, carrier, on) in rows {
            let read = super::carrier_on_surface(&body, &carrier, (0.0, TAU), face, band)
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let got = match &read {
                super::Placed::On(_) => Some(true),
                super::Placed::Off => Some(false),
                super::Placed::Unread(_) | super::Placed::EndOnly => None,
            };
            assert_eq!(got, Some(on), "{what}: {read:?}");
        }
    }

    fn fat_torus() -> geom::Surface<f64> {
        geom::Surface::Torus {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(1.0, 0.98, geom_core::Tol::witness()),
        }
    }

    fn fat_circle(
        center: [f64; 3],
        axis: [f64; 3],
        u_ref: [f64; 3],
        radius: f64,
    ) -> geom::Curve3<f64> {
        let v = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]);
        geom::Curve3::circle(
            Point3::new(center[0], center[1], center[2]),
            v(axis).normalize(),
            geom_core::Size::fixture(radius),
            v(u_ref).normalize(),
        )
    }

    /// The band at the default ε, whatever row the run is on.
    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// A Villarceau circle lies on the torus, and reads so.
    #[test]
    fn a_villarceau_circle_on_a_fat_torus_reads_on_it() {
        let villarceau = fat_circle(
            [0.98, 0.0, 0.0],
            [0.0, -0.98, 0.198_997_487_421_324_17],
            [1.0, 0.0, 0.0],
            1.0,
        );
        assert!(matches!(
            super::conic_or_line_on(&villarceau, (0.0, TAU), &fat_torus(), band()),
            Ok(super::Placed::On(_))
        ));
    }

    /// **A near miss**: the Villarceau circle moved by a few
    /// nanometres along the direction that keeps its offset at the nine
    /// samples below the band's zero (`9.0e-10`) while it reaches
    /// `9.3e-9` between them, over nine times as much. Read sample by
    /// sample it lies on the torus; the bound between the samples does
    /// not let it.
    #[test]
    fn a_near_miss_on_a_fat_torus_does_not_read_on_it() {
        let near = fat_circle(
            [0.980_000_005_097_037, -9e-7, 1.610_966_551_115_795e-16],
            [
                -9.000_000_000_712_85e-7,
                -0.980_000_003_704_758_4,
                0.198_997_469_174_519_02,
            ],
            [
                0.999_999_999_999_595,
                -8.820_000_000_698_593e-7,
                1.790_977_386_933_773_2e-7,
            ],
            0.999_999_995_802_963,
        );
        let offset = |t: f64| geom_brep::implicit_residual(&fat_torus(), near.eval(t)).abs();
        let at_samples = (0..9)
            .map(|k| offset(TAU * f64::from(k) / 9.0))
            .fold(0.0, f64::max);
        let between = (0..9000)
            .map(|k| offset(TAU * f64::from(k) / 9000.0))
            .fold(0.0, f64::max);
        assert!(
            at_samples < band().zero(),
            "the samples read zero: {at_samples:e}"
        );
        assert!(
            between > 5.0 * band().zero(),
            "it misses between them: {between:e}"
        );
        // The pose's `Lies` is the within-band reader's, whose enclosure
        // reads the miss between the samples: about `9.3e-9`, inside the
        // band, so the reading escalates with that margin (the sampled
        // certificate it replaced could only leave the conic unread).
        let read = super::conic_or_line_on(&near, (0.0, TAU), &fat_torus(), band());
        assert!(
            matches!(
                &read,
                Err(crate::boolean::BooleanError::Escalated(diag))
                    if geom_core::test_support::escalated(
                        diag,
                        geom_brep::SectionLimbRead::HullValue,
                        (9.0e-9, band().escalate()),
                    )
            ),
            "a conic the samples read on a fat torus, missing it between by a margin in \
             band, escalates with that margin: {read:?}"
        );
    }
}

/// Whether both faces of edge `e` leave its line on the material side of
/// the face `f` it lies in (`SlitRead::RiderWallSide`): at the edge's
/// midpoint, each face's direction into itself off the line (its
/// outward normal crossed with its half's tangent: a face lies to the
/// left of its half) against `f`'s outward normal there, levered at the
/// edge's chord. `Some` where both go in, with whether either face is
/// tangent to `f` along the line; `None`
/// where both go out (the edge touches `f` from outside its wedge).
///
/// A spline face of the edge, whose side can change along it, is read all
/// along the edge instead, from its control net against a plane `f`
/// ([`spline_wall_inside`]).
///
/// # Errors
///
/// [`BooleanError::EdgeInFace`] ([`EdgeInFaceGap::Crossed`]) where they
/// go to opposite sides, ([`EdgeInFaceGap::NoNormal`]) where `f` or a
/// face of the edge has no normal there or is a spline not read so,
/// ([`EdgeInFaceGap::SideTurns`]) where a spline face keeps to no one
/// side, or ([`EdgeInFaceGap::Tangent`]) where a face is
/// tangent along the line to `f` and goes into its material or, `f`
/// curved, does not bend away from it ([`bend_across`]);
/// [`BooleanError::Escalated`] where a side,
/// a bend, or a normal, is in band.
fn walls_inside<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    e: EdgeKey,
    f: FaceKey,
    band: Band,
) -> Result<Option<bool>, BooleanError> {
    let refused = |gap| BooleanError::EdgeInFace {
        edge: e,
        face: f,
        gap,
    };
    let desync = || BooleanError::JoinDesync {
        what: "an edge lying in a face does not resolve",
    };
    let edge = body.edge(e).ok_or_else(desync)?;
    let curve = edge.certified().ok_or_else(desync)?;
    let (t0, t1) = curve.params();
    let mid = curve.mid_point();
    let tangent = curve.carrier().deriv(geom::mid_param(t0, t1)).normalize();
    let normal = |read| {
        normal_read(
            read,
            (desync, || refused(EdgeInFaceGap::NoNormal)),
            "an edge's midpoint reads off the surface of a face it lies in or bounds",
        )
    };
    // A face the point door reads no normal on, by its kind
    // (`NoNormalAt::UnreadKind`, a spline, approximating or spindle
    // sheet), is an input this reading does not read; a key that no
    // longer resolves, or a face with no surface, is the parting's own
    // desync.
    let normal_at =
        |face: FaceKey| match crate::face_normal::face_outward_normal_or_why(body, face, mid, band)
        {
            Ok(Err(crate::face_normal::NoNormalAt::UnreadKind(_))) => {
                Err(refused(EdgeInFaceGap::NoNormal))
            }
            Ok(Err(crate::face_normal::NoNormalAt::Unresolved)) => Err(desync()),
            read => normal(read.map(Result::ok)),
        };
    // The edge is read as lying on the floor's surface, or within the
    // band of it where `holding` asks whether that reading matters: the
    // floor's side is read at its carrier's foot of the midpoint, which
    // asks nothing of where the midpoint stands.
    // The floor's normal is read to decide the walls' sides, on the
    // value channel: a spline floor's is read at a place.
    let floor = match crate::face_normal::face_outward_normal_at_foot(body, f, mid, band) {
        Ok(Some(n)) => n.vec().map(Real::without_tangent),
        Ok(None) => return Err(desync()),
        Err(crate::face_normal::FootNormalError::Unread) => {
            spline_floor(body, f, mid, band)?.ok_or_else(|| refused(EdgeInFaceGap::NoNormal))?
        }
        Err(crate::face_normal::FootNormalError::NoFoot { .. }) => {
            return Err(refused(EdgeInFaceGap::NoNormal));
        }
        Err(crate::face_normal::FootNormalError::Pending) => unreachable!(
            "{f:?} is pending in a boolean operand: operands are finished bodies, and tier 3 \
             refuses a pending face at rest"
        ),
    };
    let floor_flat =
        super::sectors::FaceShape::of_face(body, f, "a face an edge lies in lost its carrier")?
            == super::sectors::FaceShape::Plane;
    let mut inside = [false; 2];
    let mut flat = [false; 2];
    for (k, (he, dir)) in [
        (edge.record().he_plus, tangent),
        (edge.record().he_minus, -tangent),
    ]
    .into_iter()
    .enumerate()
    {
        let wall = body.face_of_half_edge(he).ok_or_else(desync)?;
        if let geom::Surface::Nurbs(net) = body.proven_face(wall).expect_described() {
            let beside = floor_flat
                .then(|| wall_row_beside(body, (he, wall), net, (t0, t1), band))
                .flatten()
                .ok_or_else(|| refused(EdgeInFaceGap::NoNormal))?;
            inside[k] = spline_wall_inside(&beside, (mid, floor), band, refused)?;
            continue;
        }
        let normal = normal_at(wall)?;
        let into = normal.cross(dir).map(Real::without_tangent);
        let normal = normal.map(Real::without_tangent);
        // How far the wall leaves the floor grows across the line: the
        // lever is the wall's own reach from the line's middle, as a
        // seam's dihedral reads it ([`crate::wedge_reach`]).
        let arm_read = crate::wedge_reach(body, [wall, wall], curve.carrier(), (t0, t1), band);
        // Read on the value channel, as the side's coefficient is.
        let arm_free = geom_brep::TangentFree::of(arm_read.bounds());
        let arm = arm_free.bounds();
        // Bent alike, the wall's sheet and the floor's are one to the
        // order read ([`coplanar_wall_inside`]).
        let coplanar = || coplanar_wall_inside(normal, floor, arm, band, refused);
        // The two sheets' bends across the line, apart by `bend`, read at
        // the wall's reach (`SlitRead::RiderWallBendAcross`).
        let bend_side = |bend: geom_core::Vec3<T::Value>| {
            geom_brep::decide_at_reach(
                RIDER_WALL_BEND_ACROSS_ROWS,
                geom_brep::Levered::second(bend.dot(floor)),
                arm,
                band,
            )
            .map_err(BooleanError::from)
        };
        let surface = |face: FaceKey| body.proven_face(face).expect_described();
        let side = into.dot(floor);
        inside[k] = match geom_brep::decide_at_reach(
            RIDER_WALL_SIDE_ROWS,
            geom_brep::Levered::first(side),
            arm,
            band,
        )?
        .sign
        {
            Sign::Negative => true,
            Sign::Positive => false,
            // Tangent to the face along a straight line: the wall leaves
            // the line along the face's tangent plane, and its sheet lies
            // in the face's material where it bends off that plane
            // further toward the material than the face does
            // (`SlitRead::RiderWallBendAcross`): the difference of the two
            // normal sections' bends across the line ([`bend_across`], a
            // plane's none), against the face's outward normal, is the
            // second-order gap between the two sheets, `Δκ·s²/2` at arc
            // length `s` off the line, read at the wall's reach, in
            // metres. Bent alike, the two sheets are one to that order
            // ([`coplanar_wall_inside`]). On a curved face a wall going
            // in, or bent as the face is, would bound a cusp there, as on
            // a plane, and two sheets bent alike are not read further: it
            // refuses `Tangent`. A wall bending away leaves the face's
            // material alone.
            Sign::Zero => {
                let (Some(wall_bend), Some(floor_bend), geom::Curve3::Line(_)) = (
                    bend_across(surface(wall), mid, tangent),
                    bend_across(surface(f), mid, tangent),
                    curve.carrier(),
                ) else {
                    return Err(refused(EdgeInFaceGap::Tangent));
                };
                match bend_side((floor_bend - wall_bend).map(Real::without_tangent))?.sign {
                    Sign::Negative => false,
                    Sign::Positive | Sign::Zero if !floor_flat => {
                        return Err(refused(EdgeInFaceGap::Tangent));
                    }
                    Sign::Positive => {
                        flat[k] = true;
                        true
                    }
                    Sign::Zero => {
                        flat[k] = true;
                        coplanar()?
                    }
                }
            }
        };
    }
    match inside {
        [true, true] => Ok(Some(flat[0] || flat[1])),
        [false, false] => Ok(None),
        _ => Err(refused(EdgeInFaceGap::Crossed)),
    }
}

/// **The control points of spline wall `wall`'s net beside its edge of
/// half `he`**, over the edge's interval ([`geom_brep::chart_singularity::row_beside`]):
/// `None` where the edge's image on the wall is not a row along a side of
/// its chart ([`geom_brep::side_row`]), or reads nowhere on it.
fn wall_row_beside<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    (he, wall): (HalfEdgeKey, FaceKey),
    net: &geom::NurbsSurface<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Option<Vec<Point3<T>>> {
    let image = crate::pcurves::pcurve_of(body, he, band).ok()?;
    let side = geom_brep::side_row(body.proven_face(wall).expect_described(), &image)?;
    let along = |t| {
        let uv = image.eval(t);
        match side.fixed {
            geom_brep::ssi::ChartAxis::U => uv.y,
            geom_brep::ssi::ChartAxis::V => uv.x,
        }
    };
    geom_brep::chart_singularity::row_beside(net, side, (along(t0), along(t1)))
}

/// **Whether a spline wall leaves its edge on the material side of the
/// plane the edge lies in**, all along it (`SlitRead::RiderWallSide`):
/// the plane through `p` with outward normal `floor`, and `beside` the
/// wall's control points next to the edge ([`wall_row_beside`]).
///
/// The edge's own row of the net lies in the plane, so the wall's
/// derivative across the edge stands off the plane by a sum of these
/// points' heights, each times a factor that is not negative. One sign of
/// all the heights, each read in metres past the band, is the sign of
/// that derivative at every point of the edge, and so the wall's side
/// near it. A reading at one point of the edge would not do: a wall
/// twists.
///
/// # Errors
///
/// [`EdgeInFaceGap::Tangent`] where every height reads zero,
/// [`EdgeInFaceGap::SideTurns`] where they are of no one sign, which a wall
/// that keeps to one side may have too, and
/// [`BooleanError::Escalated`] where one is in band.
fn spline_wall_inside<T: Decide>(
    beside: &[Point3<T>],
    (p, floor): (Point3<T>, geom_core::Vec3<T::Value>),
    band: Band,
    refused: impl Fn(EdgeInFaceGap) -> BooleanError,
) -> Result<bool, BooleanError> {
    let p = p.map(Real::without_tangent);
    let mut signs = Vec::with_capacity(beside.len());
    for q in beside {
        let height = (q.map(Real::without_tangent) - p).dot(floor);
        signs.push(crate::validate::decide(
            SlitRead::RiderWallSide,
            Margin::of(height),
            band,
        )?);
    }
    let all = |sign| !signs.is_empty() && signs.iter().all(|&s| s == sign);
    if all(Sign::Negative) {
        Ok(true)
    } else if all(Sign::Positive) {
        Ok(false)
    } else if all(Sign::Zero) {
        Err(refused(EdgeInFaceGap::Tangent))
    } else {
        Err(refused(EdgeInFaceGap::SideTurns))
    }
}

/// **A spline face `f`'s outward normal at the in-trim foot its placement
/// reads `p` at** ([`crate::spline_region::spline_face_placement`],
/// [`crate::face_normal::spline_outward_normal_at`]), on the value
/// channel, the foot being a place: `None` where `p`
/// reads at no in-trim foot, or where the placement or the normal
/// refuses as a refusal that keeps its query ([`ContainError::refusal`],
/// [`crate::face_normal::NormalAtError::refusal`]): the chart has no one
/// normal there.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where the placement, or `p` on the chart
/// at its foot, is in band; [`BooleanError::ClassificationInvariant`]
/// where either refuses the whole query (two of the door's definite
/// readings disagree, or `p` reads off the chart at the foot it was
/// placed at).
///
/// # Panics
///
/// Where the door answers that `f`, read out of `body`, does not
/// resolve ([`crate::contain::driver_face_stale`]).
fn spline_floor<T: Decide>(
    body: &Body<T>,
    f: FaceKey,
    p: Point3<T>,
    band: Band,
) -> Result<Option<geom_core::Vec3<T::Value>>, BooleanError> {
    use crate::face_normal::{NormalAtError, SplineNormalError};
    let chart = body.proven_face(f).expect_described();
    if chart.spline_chart().is_none() {
        return Ok(None);
    }
    let uv = match crate::spline_region::spline_face_placement(
        body,
        f,
        p.map(T::without_tangent),
        band,
    ) {
        Ok((_, Some(foot))) => foot.uv,
        Ok((_, None)) => return Ok(None),
        Err(why @ ContainError::Escalated { .. }) => {
            return Err(AskedReading::held(AskedReading::of_contain(&why)));
        }
        Err(ContainError::StaleFace(face)) => crate::contain::driver_face_stale(face),
        Err(why) => {
            return match why.refusal() {
                Ok(_) => Ok(None),
                Err(geom_core::ladder::Aborts) => Err(BooleanError::ClassificationInvariant {
                    what: "a spline floor's placement of an edge's midpoint refuses the whole query",
                }),
            };
        }
    };
    match crate::face_normal::spline_outward_normal_at(body, f, uv, p, band) {
        Ok(n) => Ok(Some(n.vec())),
        Err(SplineNormalError::At(why @ NormalAtError::Escalated { .. })) => {
            Err(AskedReading::held(AskedReading::of_normal(&why)))
        }
        Err(SplineNormalError::StaleFace) => crate::contain::driver_face_stale(f),
        // The chart was read as a spline above, so the point door's arm
        // and a pending face's are a chart with no one normal here.
        Err(SplineNormalError::NotSpline | SplineNormalError::PendingChart) => Ok(None),
        Err(SplineNormalError::At(why)) => match why.refusal() {
            Ok(_) => Ok(None),
            Err(geom_core::ladder::Aborts) => Err(BooleanError::ClassificationInvariant {
                what: "a spline floor reads an edge's midpoint off its chart at the foot its \
                       placement read",
            }),
        },
    }
}

/// Each rider reading asks one question, whatever the site.
impl super::refusal_routes::OneQuestion for SlitRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::ClosePoleSide => BooleanDecision::Sphere(super::SphereQuestion::CutIn),
            Self::RiderOnCurved
            | Self::EdgeInFace
            | Self::RiderSpiricOffAxis
            | Self::RiderSpiricTwoOvals
            | Self::RiderSpiricTwoOvalsFloor => {
                BooleanDecision::Coincidence(Coincide::EdgeOnCurvedFace, DeclarationRead::Moot)
            }
            Self::RiderWallSide
            | Self::RiderWallSideStraddle
            | Self::RiderWallCoplanar
            | Self::RiderWallBendAcross
            | Self::RiderWallBendAcrossStraddle => {
                BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot)
            }
            Self::PassAfterLeaving
            | Self::PassBeforeArriving
            | Self::PassTurn
            | Self::PassStraight
            | Self::PassStraddle
            | Self::PassBend
            | Self::PassBendStraddle => BooleanDecision::RiderPass,
            Self::ClosedDisc => BooleanDecision::ClosedDisc,
            Self::PartingOrder | Self::PartingOnePoint | Self::PartingStraddle => {
                BooleanDecision::PartingOrder
            }
        }
    }
}

/// The bend across's rows at the wall's reach
/// ([`geom_brep::decide_at_reach`]): outside, inside on a flat floor, and
/// the coplanar reading are three actions.
const RIDER_WALL_BEND_ACROSS_ROWS: geom_brep::ReachRows<SlitRead, geom_brep::EverySign> =
    geom_brep::ReachRows {
        name: SlitRead::RiderWallBendAcross,
        straddle: SlitRead::RiderWallBendAcrossStraddle,
        acts: geom_brep::EverySign,
    };

/// The wall's side at its reach ([`geom_brep::decide_at_reach`]): inside,
/// outside, and the bend across are three actions.
const RIDER_WALL_SIDE_ROWS: geom_brep::ReachRows<SlitRead, geom_brep::EverySign> =
    geom_brep::ReachRows {
        name: SlitRead::RiderWallSide,
        straddle: SlitRead::RiderWallSideStraddle,
        acts: geom_brep::EverySign,
    };

/// **Whether a wall lying on the floor's own sheet along the line goes
/// into the floor's material** (`SlitRead::RiderWallCoplanar`): never.
/// Glued to the floor from outside (outward normals opposed), its
/// material is across the sheet from the floor's, and the edge keeps one
/// edge, as D1 says (`false`); facing as the floor does, it would lie
/// over the floor's own sheet, which refuses
/// [`EdgeInFaceGap::Tangent`]. The two unit normals' cosine is levered
/// at the wall's reach, `arm`, so the reading is in metres: how far the
/// wall's normal, carried across the wall, stands off the floor's.
fn coplanar_wall_inside<T: Decide>(
    normal: geom_core::Vec3<T>,
    floor: geom_core::Vec3<T>,
    arm: geom_brep::ReachBounds<'_, T>,
    band: Band,
    refused: impl Fn(EdgeInFaceGap) -> BooleanError,
) -> Result<bool, BooleanError> {
    // A nonzero gate: a Zero is refused whichever bound reads it, so the
    // bound from below decides it ([`geom_brep::gate_at_reach`]).
    match geom_brep::gate_at_reach(arm, |lo| {
        crate::validate::decide_nonzero(
            SlitRead::RiderWallCoplanar,
            Margin::levered(normal.dot(floor), lo),
            band,
        )
    })? {
        geom_core::NonzeroSign::Negative => Ok(false),
        geom_core::NonzeroSign::Positive => Err(refused(EdgeInFaceGap::Tangent)),
    }
}

/// The bend across a straight line on `surface` at `p`, `t` the line's
/// direction: the curvature vector of the surface's normal section
/// perpendicular to the line, toward its centre of curvature, in inverse
/// metres. A plane does not bend; a line on a cylinder or cone is a
/// ruling, across which the section bends by the component, off the
/// line, of the way to the axis over that way's length squared. On an
/// elliptic cylinder the way to the axis is no normal, and the bend is the
/// wall's own second-order form ([`geom_brep::implicit_hessian_form`]).
/// `None` for a surface whose section is not read here.
fn bend_across<T: Decide>(
    surface: &geom::Surface<T>,
    p: Point3<T>,
    t: geom_core::Vec3<T>,
) -> Option<geom_core::Vec3<T>> {
    let toward = match *surface {
        geom::Surface::Plane { .. } => return Some(geom_core::Vec3::zero()),
        geom::Surface::Cylinder { .. } | geom::Surface::Cone(_) => surface.axis_line()?.foot(p) - p,
        geom::Surface::EllipticCylinder { .. } => {
            let out = geom_brep::implicit_gradient(surface, p);
            let around = out.cross(t).normalize();
            let bend = geom_brep::implicit_hessian_form(surface, p, around);
            return Some(out * (-bend / out.dot(out)));
        }
        _ => return None,
    };
    let off = toward - t * toward.dot(t);
    Some(off * (T::one() / toward.dot(toward)))
}

/// The surgery of one parting.
struct Parting {
    parted: Parted,
}

/// **The row of an edge lying in a face it does not bound**, an arc on
/// any floor, or a line (`line`) on a curved one or on a plane where nothing
/// else decided it ([`Placing::Uncited`]), added to `rows`, the
/// operation's own: [`holding`]'s reading of the edge's carrier on the
/// face's surface over its span, at its margin `lies`, which covers the
/// edge's interior
/// ([`crate::DecisionSite::ArcOnFace`], [`crate::DecisionSite::LineOnFace`]).
/// `spelled` is the pair in the op's input cells ([`super::ops::spell`]).
/// Its index.
fn edge_on_face(
    (cells, more, relation): super::ops::Spelled,
    lies: geom_core::MarginDiag,
    line: bool,
    rows: &mut Vec<crate::Coincidence>,
) -> u32 {
    rows.push(crate::Coincidence {
        cells,
        more,
        relation,
        site: if line {
            crate::DecisionSite::LineOnFace
        } else {
            crate::DecisionSite::ArcOnFace
        },
        margin: lies,
        discharge: crate::Discharge::of(lies),
    });
    crate::coincidence::index(rows.len() - 1)
}

/// **What backs a parting's two coincident edges** ([`part_riders`]): a
/// line on a plane floor, by what [`line_backing`] finds cited; an arc, a line
/// on a curved floor, or a line that nothing cites, by the parting's own row ([`edge_on_face`]), its cells spelled
/// before the parting, with the cites of each edge-on-face record of it.
enum Backed {
    Ends {
        cites: Cites,
        /// The cites of its edge-on-face records alone, where it has any.
        along: Option<Cites>,
    },
    Own {
        spelled: super::ops::Spelled,
        recorded: Vec<Cites>,
    },
}

/// **Parts edge `edge` lying in face `face`**, joining each end of
/// `joined` to the vertex of `face`'s loops paired with it, as
/// `(end, vertex)` ([`part_riders`], module docs for the sequence).
fn part<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    face: FaceKey,
    joined: &[(VertexKey, VertexKey)],
    band: Band,
    tol: Tol,
) -> Result<Parting, BooleanError> {
    let refused = |gap| BooleanError::EdgeInFace { edge, face, gap };
    let desync = || BooleanError::JoinDesync {
        what: "an edge lying in a face does not resolve",
    };
    let data = body.edge(edge).ok_or_else(desync)?;
    let (h, h_minus) = (data.record().he_plus, data.record().he_minus);
    let curve = data.certified().cloned();
    let (start, end) = crate::query::edge_ends(body, edge);
    let wall = body.face_of_half_edge(h).ok_or_else(desync)?;
    let surfaces = [face, wall].map(|f| body.get_face(f).map(|d| d.surface));
    let [Some(floor_surface), Some(wall_surface)] = surfaces else {
        return Err(desync());
    };
    let (pa, pb) = crate::readback::vertex_point(body, start)
        .ok()
        .zip(crate::readback::vertex_point(body, end).ok())
        .ok_or_else(desync)?;
    // The second edge lies on the first's locus: a line's chord between
    // the ends, which the draft draws, or the first's own carrier and
    // interval, which it keeps for an arc and beside a spline wall that
    // stores its image.
    let spec =
        match crate::pcurves::intersection_draft(body, [h, h_minus], curve.as_ref(), (pa, pb))
            .into_intersection(geom_brep::SurfacePair::new(floor_surface, wall_surface))
        {
            geom_brep::DraftedIntersection::Chord(spec) => NewCurve::Given(spec),
            geom_brep::DraftedIntersection::Kept(description) => NewCurve::Along(description, h),
        };
    // How the edge leaves each end into the face: from its start along
    // its plus half, from its end along its minus half.
    let aims = [h, h_minus].map(|he| super::fate::departure(body, he).map(|d| d.ray()));
    let made = two_edge_face(body, h, spec, tol)?;
    let gusset = made.face;
    let tip_out = |v: VertexKey| if v == start { h } else { made.he_minus };
    let pass = |body: &Body<T>, x: VertexKey, at: usize| {
        pass_into(body, face, x, aims[at], &refused, band)
    };
    let mut boundary: Vec<(VertexKey, HalfEdgeKey)> = Vec::new();
    for (at, v) in [start, end].into_iter().enumerate() {
        if let Some(he) = pass(body, v, at)? {
            boundary.push((v, he));
        }
    }
    // The ends on the face's own boundary part before any end joins.
    let first = |(copy, end)| EndCopy {
        copy,
        end,
        after: 0,
    };
    let mut copies = Vec::new();
    let mut divided = None;
    // The circle that bounds the face about a disc parted off it.
    let mut remainder = None;
    match boundary.as_slice() {
        // A closed edge inside a face separates it: the two circles bound
        // its two pieces.
        [] if start == end
            && joined.is_empty()
            && matches!(
                curve.as_ref().map(|c| c.carrier()),
                Some(geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_))
            ) =>
        {
            body.kfmrh_minting(face, gusset, tol)?;
            let disc = divide_closed(body, face, (edge, made.edge), start, band, tol)?;
            copies.push(first((disc.copy, start)));
            divided = Some(disc.piece);
            remainder = Some(disc.around);
        }
        [] => {
            body.kfmrh_minting(face, gusset, tol)?;
        }
        [(v, out), rest @ ..] => {
            let made_v = body.mev_null(
                MevSite::Fan {
                    he1: *out,
                    he2: tip_out(*v),
                },
                crate::null::NewVertexSide::Above,
            )?;
            copies.push(first((made_v.vertex, *v)));
            body.kef_minting(made_v.he_minus, tol)?;
            if let [(w, out_w)] = rest {
                let outer = body.get_face(face).ok_or_else(desync)?.outer;
                let made_w = body.mev_null(
                    MevSite::Fan {
                        he1: *out_w,
                        he2: tip_out(*w),
                    },
                    crate::null::NewVertexSide::Above,
                )?;
                copies.push(first((made_w.vertex, *w)));
                divided = close_strut(body, outer, made_w, tol)
                    .map_err(|e| e.unwrap_or_else(|| refused(EdgeInFaceGap::Pocket)))?;
            }
        }
    }
    // Each joined end: a joint from the face's vertex to the end, across
    // the two loops they lie on or, the last of a slit both of whose ends
    // reach the face's outline, across the one, which parts the face.
    let mut fused = Fusions::new(LineageRows::Fusions);
    // Each joined end, which end of the edge it is, and the pass of the
    // face's loops through its vertex it joins at, read before any joint
    // moves a pass. `joined` lists the ends start first (`part_riders`
    // pushes them in that order), so a closed edge's one vertex is its
    // start, then its end: a later entry naming no end left in order is
    // a desync.
    let mut at_end = [start, end]
        .into_iter()
        .enumerate()
        .filter(|&(_, v)| joined.iter().any(|&(x, _)| x == v));
    let mut joins = Vec::new();
    for &(v, w) in joined {
        let (at, _) = at_end.find(|&(_, x)| x == v).ok_or_else(desync)?;
        let hw = pass(body, w, at)?.ok_or_else(desync)?;
        // The face's half leaving the end; a closed edge's ring passing
        // its vertex twice leaves it along the edge at its start and
        // along the twin at its end. A closed edge joined at both ends
        // whose ring passes its vertex once is not that ring.
        let hv = match loop_leaving(body, face, v)[..] {
            [he] if start != end || joined.len() < 2 => he,
            [a, b] if [a, b].contains(&h) && [a, b].contains(&made.he_minus) => {
                if at == 0 {
                    h
                } else {
                    made.he_minus
                }
            }
            _ => return Err(refused(EdgeInFaceGap::Shared)),
        };
        joins.push((v, w, hw, hv));
    }
    for (v, w, hw, hv) in joins {
        let w = fused.survivor(w);
        if fused.survivor(v) == w {
            // A closed edge's end, its start already joined at the other
            // pass of a vertex the face's loops pass twice: the end parts
            // off as a copy holding the end's side, which the pass's
            // joint across the one loop divides the face at.
            let made_v = body.mev_null(
                MevSite::Fan { he1: hw, he2: hv },
                crate::null::NewVertexSide::Above,
            )?;
            copies.push(EndCopy {
                copy: made_v.vertex,
                end: w,
                after: fused.rows().len(),
            });
            let outer = body.get_face(face).ok_or_else(desync)?.outer;
            if let Some(piece) = close_strut(body, outer, made_v, tol)
                .map_err(|e| e.unwrap_or_else(|| refused(EdgeInFaceGap::Pocket)))?
            {
                divided = Some(piece);
            }
            continue;
        }
        let joint = super::zip::Joint::between(body, hw, hv).ok_or_else(desync)?;
        let outer = body.get_face(face).ok_or_else(desync)?.outer;
        if matches!(joint, super::zip::Joint::Chord { .. })
            && proven(&body.half_edges, hw, EntityId::HalfEdge).parent_loop != outer
        {
            return Err(refused(EdgeInFaceGap::Pocket));
        }
        let fusion = super::zip::fuse_by_joint(body, joint, w, joint_desync, tol)?;
        // A joint across one loop parts the face, the line's two sides in its
        // two pieces: its rings are homed below, once every end is joined. One
        // is met where a slab's side is cut by what stands on the slab's own
        // touch (`a_cut_by_what_stands_on_a_slabs_own_touch_builds`).
        fused.push(fusion.homing(|piece| {
            divided = Some(piece);
            Ok::<_, BooleanError>(())
        })?)?;
    }
    if let Some(piece) = divided {
        let remainder = match remainder {
            Some(around) => around,
            // A line divides the outline alone, and the outline is what it
            // leaves here: one with both ends on a ring refuses `Pocket` before
            // this, at `close_strut` or at the joint above. Whoever builds that
            // hands in the ring's loop that stays.
            None => body.get_face(face).ok_or_else(desync)?.outer,
        };
        super::fate::home_whole_rings(body, (face, remainder), piece, (band, tol))?;
    }
    Ok(Parting {
        parted: Parted {
            kept: edge,
            minted: made.edge,
            face,
            divided,
            ends: (fused.survivor(start), fused.survivor(end)),
            copies,
            fused,
        },
    })
}

/// **Parts the face of two edges off beside `h`'s edge**: a second edge on `curve`
/// is minted in the face that `h` bounds, `h` from its start to its end and the minted
/// minus half back are the new face's outline, and the minted plus half stands where
/// `h` stood. The face `h` bounded keeps its key and its other loops.
///
/// A closed edge may be alone in its loop, a disc's rim or a rim that is a ring:
/// no half comes after `h` for the run from it to end at, and `mef` from `h` to itself
/// walls off an empty run, with `h` left out. A null strut at the edge's vertex
/// stands after it while the face is parted off.
///
/// # Errors
///
/// The Euler operators'.
fn two_edge_face<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    h: HalfEdgeKey,
    curve: NewCurve<T>,
    tol: Tol,
) -> Result<crate::euler::MefCreated, BooleanError> {
    let next = proven(&body.half_edges, h, EntityId::HalfEdge).next;
    let strut = if next == h {
        let fan = MevSite::Fan { he1: h, he2: h };
        Some(
            body.mev_null(fan, crate::null::NewVertexSide::Above)?
                .he_plus,
        )
    } else {
        None
    };
    let run = MefSite::Chords {
        he1: h,
        he2: strut.unwrap_or(next),
    };
    let made = body.mef(run, curve, FaceSurface::Inherit, tol)?;
    if let Some(strut) = strut {
        body.kev_describing(strut, &[], tol)?;
    }
    Ok(made)
}

/// **Divides face `face` along two coincident closed edges `(kept,
/// minted)`**, both at vertex `v` on the ring of `face` a parting's
/// gusset left, a loop through `v` twice: `v` parts into one vertex per
/// edge (`mev_null` across the fan, the minted edge's halves and the
/// walls between them taking the copy), the ring into the two circles
/// (`kemr`), and the circle bounding the disc they part off `face`
/// becomes the piece's outline (`mfkrh`).
///
/// # Errors
///
/// [`disc_loop`]'s; the Euler operators'; [`BooleanError::JoinDesync`]
/// where the fan or the ring is not as the parting left it.
fn divide_closed<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: FaceKey,
    (kept, minted): (EdgeKey, EdgeKey),
    v: VertexKey,
    band: Band,
    tol: Tol,
) -> Result<Disc, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let halves = |e: EdgeKey| {
        let d = proven(&body.edges, e, EntityId::Edge);
        [d.he_plus, d.he_minus]
    };
    let (k, m) = (halves(kept), halves(minted));
    let orbit = body.vertex_orbit_linked(v);
    let n = orbit.len();
    let at = |he: HalfEdgeKey| orbit.iter().position(|&x| x == he);
    let (Some(m0), Some(m1)) = (at(m[0]), at(m[1])) else {
        return Err(desync("a closed edge's halves do not leave its vertex"));
    };
    // The orbit from `from` round to `to`, both in.
    let run = |from: usize, to: usize| {
        let mut out = vec![orbit[from]];
        let mut i = from;
        while i != to {
            i = (i + 1) % n;
            out.push(orbit[i]);
        }
        out
    };
    let clear = |r: &[HalfEdgeKey]| !r.contains(&k[0]) && !r.contains(&k[1]);
    // The minted edge's halves and what lies between them on the side
    // the kept edge's are not: the run the copy of `v` takes.
    let (first, last) = [(m0, m1), (m1, m0)]
        .into_iter()
        .find(|&(a, b)| clear(&run(a, b)))
        .ok_or_else(|| desync("a closed edge and its twin interleave about their vertex"))?;
    let (he1, he2) = (orbit[first], orbit[(last + 1) % n]);
    let made = body.mev_null(MevSite::Fan { he1, he2 }, crate::null::NewVertexSide::Above)?;
    let loop_of = |body: &Body<T>, he| proven(&body.half_edges, he, EntityId::HalfEdge).parent_loop;
    let other = loop_of(body, made.he_plus);
    if other != loop_of(body, made.he_minus) {
        return Err(desync("a closed edge's fan parts across two loops"));
    }
    let ring = body.kemr_minting(made.he_plus, made.he_minus, tol)?.ring;
    if !body
        .get_face(face)
        .is_some_and(|f| [ring, other].iter().all(|r| f.rings.contains(r)))
    {
        return Err(desync("a closed edge's ring parts into one loop"));
    }
    let (disc, around) = if disc_loop(body, face, ring, band)? {
        (ring, other)
    } else {
        (other, ring)
    };
    Ok(Disc {
        piece: body.mfkrh_piece_minting(disc, tol)?.face,
        around,
        copy: made.vertex,
    })
}

/// What [`divide_closed`] parts off a face.
struct Disc {
    /// The disc's own face.
    piece: FaceKey,
    /// The ring of the divided face about it, the other of the two circles.
    around: crate::entity::LoopKey,
    /// The copy of the closed edge's vertex.
    copy: VertexKey,
}

/// **Whether ring `ring` of face `face`, one closed conic, bounds the
/// disc it parts off `face`**: `face`'s region lies on the ring's left,
/// the unit outward normal crossed with the ring's unit heading, at the
/// conic's midpoint.
///
/// - On a plane the disc is the conic's inside, so the ring bounds it
///   where it turns about the face's outward normal.
/// - On a sphere, a cylinder or a cone, which the conic's plane cuts in
///   the conic alone, the two pieces of the surface it parts are the
///   plane's two sides, and the disc is the side `face`'s outline is not
///   on: the left's side of the plane against each outline vertex's height
///   over it. The outline, one loop, connected, meets no point of the
///   conic, so every vertex of it lies on one side.
///
/// **The left's side is read as how the ring turns about its centre**, a
/// length that is the conic's own ([`turn_about_centre`]). With `a` the
/// conic's axis, `h` its heading and `n` the chart normal at `p`,
/// `(n × h)·a` is `(m × h)·a` for `m` the part of `n` square to `a`. The
/// chart normal points away from the axis or the centre, on both nappes of
/// a cone ([`geom_brep::implicit_gradient`]), so out of the convex solid
/// that the plane cuts in the conic's inside; so `m` is the conic's outer
/// normal in its plane. `p` less the centre is a positive multiple of `m`
/// and some multiple of `h`, so `((p − c) × h)·a` has the sign of
/// `(n × h)·a`, and the face's sense turns both. This needs the conic to be
/// the whole section of that surface by its plane, which is why a torus and a
/// spline stay refused.
///
/// # Errors
///
/// [`BooleanError::EdgeInFace`] ([`EdgeInFaceGap::DiscSide`]) where a
/// side reads zero in the band, an outline vertex on the conic's plane
/// among them, or the surface is another kind (a torus, which a plane
/// cuts in more than the conic);
/// [`BooleanError::Escalated`] ([`BooleanDecision::ClosedDisc`]) where a
/// side is in band past the zero;
/// [`BooleanError::ClassificationInvariant`] where two outline vertices
/// read on the plane's two sides; [`BooleanError::JoinDesync`] where the
/// ring is no closed conic.
fn disc_loop<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    ring: crate::entity::LoopKey,
    band: Band,
) -> Result<bool, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let he = match body.loop_halves(ring).as_deref() {
        Some(&[he]) => he,
        _ => return Err(desync("a closed edge's ring is no one half-edge")),
    };
    let half = proven(&body.half_edges, he, EntityId::HalfEdge);
    let edge = body.proven_edge(half.edge);
    let curve = edge
        .certified()
        .ok_or_else(|| desync("a closed edge's ring has no carrier"))?;
    let conic = match curve.carrier() {
        c @ (geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_)) => c.conic(),
        _ => None,
    }
    .ok_or_else(|| desync("a closed edge's ring is no conic"))?;
    let refused = |gap| BooleanError::EdgeInFace {
        edge: half.edge,
        face,
        gap,
    };
    let (t0, t1) = curve.params();
    let mid = geom::mid_param(t0, t1);
    let heading = if he == edge.record().he_plus {
        conic.derivative_at(mid)
    } else {
        -conic.derivative_at(mid)
    };
    let turn = turn_about_centre(conic, mid, heading);
    let side = |margin: Margin<T>| match crate::validate::decide(SlitRead::ClosedDisc, margin, band)
    {
        Ok(Sign::Zero) => Err(refused(EdgeInFaceGap::DiscSide)),
        Ok(sign) => Ok(sign),
        Err(undecided) => Err(undecided.into()),
    };
    match body.proven_face(face).expect_described() {
        geom::Surface::Plane { .. } => {
            let outward = crate::face_normal::face_outward_normal(body, face)
                .ok_or_else(|| desync("a divided face on a plane has no normal"))?;
            Ok(side(Margin::of(outward.vec().dot(turn)))? == Sign::Positive)
        }
        geom::Surface::Sphere { .. } | geom::Surface::Cylinder { .. } | geom::Surface::Cone(_) => {
            // The centre is the point plus its second derivative.
            let centre = conic.point_at(mid) + conic.second_derivative_at(mid);
            let axis = conic.axis().normalize();
            let sense = body.proven_face(face).record().sense;
            let disc_side = side(Margin::of(sense.signed(turn.dot(axis))))?;
            let outer = body
                .get_face(face)
                .ok_or_else(|| desync("a divided face is lost"))?
                .outer;
            let outline = body
                .loop_halves(outer)
                .ok_or_else(|| desync("a divided face's outline does not walk"))?;
            let mut outline_side = None;
            for he in outline {
                let start = proven(&body.half_edges, he, EntityId::HalfEdge).start;
                let q = crate::readback::vertex_point(body, start)
                    .map_err(|_| desync("a vertex of a divided face's outline has no point"))?;
                let here = side(Margin::of((q - centre).dot(axis)))?;
                if outline_side.is_some_and(|s| s != here) {
                    return Err(BooleanError::ClassificationInvariant {
                        what: "a face's outline crosses the plane of a closed conic inside the face",
                    });
                }
                outline_side = Some(here);
            }
            let outline_side =
                outline_side.ok_or_else(|| desync("a divided face's outline has no vertex"))?;
            Ok(disc_side != outline_side)
        }
        _ => Err(refused(EdgeInFaceGap::DiscSide)),
    }
}

/// What [`part_riders`] hands the op: the partings, the records that hold
/// after them, and each vertex that a division made where vertices of the op
/// had stood, with those (`BooleanNaming::restood`).
pub(super) type Partings = (
    Vec<Parted>,
    ContactRecords,
    Vec<(VertexKey, Vec<VertexKey>)>,
);

/// One crossing that [`divide`] divided its edge at.
struct Divided {
    /// The edge's new vertex.
    on_edge: VertexKey,
    /// The new vertex of the edge of the loops it crosses, with that edge;
    /// `None` where it crosses at a vertex of the loops.
    on_loop: Option<(EdgeKey, VertexKey)>,
    /// The contact between vertices that stood here, where a record says that
    /// one did ([`stood_at`]).
    of: Option<VertexContact>,
}

impl Divided {
    /// Each new vertex here with the vertices it stands for, `edge` the edge
    /// divided.
    fn stood(&self, edge: EdgeKey) -> impl Iterator<Item = (VertexKey, Vec<VertexKey>)> + '_ {
        let sides = self.of.iter().flatten();
        sides.filter_map(move |(e, stood)| {
            let made = if *e == edge {
                Some(self.on_edge)
            } else {
                self.on_loop.filter(|&(g, _)| g == *e).map(|(_, v)| v)
            };
            made.filter(|_| !stood.is_empty())
                .map(|v| (v, stood.clone()))
        })
    }
}

/// **The contact between vertices that stood at each of `ordered`**, the
/// crossings of `along`, an edge [`divide`] divides, from its far end back.
/// It is read off the record that names the crossing
/// ([`OpContacts::crossing`]). Where that one record names several crossings,
/// it is of as many contacts, and the two go together in their order along
/// the edge, each contact's place the point its vertices held (`points`).
///
/// `None` where the two edges' own meeting is recorded, where several records
/// name the crossing, and where the contacts are not told apart: they are not
/// as many as the crossings, or a place does not read. The crossing is as
/// good, and what it stands for is not said.
fn stood_at<T: geom::StoresFoot>(
    along: &Span<'_, T>,
    ordered: &[Crossing<T>],
    (contacts, points): (&OpContacts, &BTreeMap<VertexKey, Point3<T>>),
    band: Band,
) -> Vec<Option<VertexContact>> {
    let mut out = vec![None; ordered.len()];
    let mut read = BTreeSet::new();
    for crossing in ordered {
        let [named] = crossing.named[..] else {
            continue;
        };
        let CrossingOf::Vertices(of) = contacts.crossing(named) else {
            continue;
        };
        if !read.insert(named) {
            continue;
        }
        let at: Vec<usize> = (0..ordered.len())
            .filter(|&k| ordered[k].named.contains(&named))
            .collect();
        if at.len() != of.len() || at.iter().any(|&k| ordered[k].named.len() != 1) {
            continue;
        }
        let of = match in_order(along, of, points, band) {
            Some(of) => of,
            None => continue,
        };
        for (k, one) in at.into_iter().zip(of) {
            out[k] = Some(one);
        }
    }
    out
}

/// `contacts` in their order along `along` from its far end back
/// ([`slot_from_far_end`]); `None` where a place or an order does not read.
/// One contact is in order unread.
fn in_order<T: geom::StoresFoot>(
    along: &Span<'_, T>,
    contacts: Vec<VertexContact>,
    points: &BTreeMap<VertexKey, Point3<T>>,
    band: Band,
) -> Option<Vec<VertexContact>> {
    if contacts.len() < 2 {
        return Some(contacts);
    }
    let unread = run_past_desync;
    let mut placed: Vec<(T, VertexContact)> = Vec::new();
    for contact in contacts {
        let v = contact.iter().find_map(|(_, stood)| stood.first())?;
        let at = on_span(along, *points.get(v)?, band, unread()).ok()?;
        let before = placed.iter().map(|&(t, _)| t);
        let slot = slot_from_far_end(along.carrier(), before, at, unread, band).ok()?;
        placed.insert(slot, (at, contact));
    }
    Some(placed.into_iter().map(|(_, contact)| contact).collect())
}

/// **How a conic run along `heading` at its parameter `t` turns about its
/// centre**: `(p − c) × h`, `h` the unit heading, along the axis it turns
/// about. As long as the centre stands from the tangent at `p`, so never
/// shorter than the lesser half axis. `p − c` is the conic's second
/// derivative negated.
fn turn_about_centre<T: Real>(
    conic: &dyn geom::Conic<T>,
    t: T,
    heading: geom_core::Vec3<T>,
) -> geom_core::Vec3<T> {
    heading.normalize().cross(conic.second_derivative_at(t))
}

/// What [`divide`] left: the edge's pieces, the edge's key holding the
/// first, and its crossings.
struct Division {
    pieces: Vec<EdgeKey>,
    crossings: Vec<Divided>,
    /// Each edge the division minted, the edge's pieces and those of
    /// each edge of the loops it crossed, as `(new edge, divided edge)`.
    minted: Vec<(EdgeKey, EdgeKey)>,
}

/// **Divides `edge`, lying in `faces` along part of its length, and each
/// edge of their loops it crosses**, where a record names a crossing:
/// an edge-edge record of the edge and an edge of the loops, read where
/// the two meet ([`geom_brep::curve_pair::meet`]), both divided
/// there and their new vertices holding the meeting's point; or a
/// vertex-on-edge record of a vertex of the loops, the edge alone divided
/// at the vertex's own point. Each such record becomes a vertex-vertex
/// record of the crossing's two vertices, citing what it cited, which
/// the parting joins ([`part`]); a vertex-on-edge record of a divided
/// edge goes to the piece holding the vertex, ordered against the
/// crossings along that edge ([`BooleanDecision::PartingOrder`]); any
/// other record of one divided edge, a second edge that crosses a boundary
/// edge say, is read again on the edge's pieces and the vertices between
/// them ([`read_on_pieces`]); and
/// the edge's edge-on-face records with `faces` are dropped: a piece
/// lying in one has both ends on it, and [`riders`] reads it by them.
///
/// # Errors
///
/// [`BooleanError::EdgeInFace`] where the division is not built:
/// [`EdgeInFaceGap::Unrecorded`], [`EdgeInFaceGap::CrossedCurve`],
/// [`EdgeInFaceGap::Overlap`], [`EdgeInFaceGap::Unplaced`],
/// [`EdgeInFaceGap::AtACrossing`], and [`EdgeInFaceGap::EndOnBoundary`]
/// where nothing places the edge's own end ([`crossing_named`]);
/// [`BooleanError::Escalated`] where a meeting, a vertex on an edge, or
/// an order along one is in band, or where an order's two bounds disagree
/// ([`parting_order`]'s straddle); the splits' and [`read_on_pieces`]'s
/// refusals.
fn divide<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    (records, contacts, points): (
        &mut ContactRecords,
        &OpContacts,
        &BTreeMap<VertexKey, Point3<T>>,
    ),
    edge: EdgeKey,
    faces: &[FaceKey],
    band: Band,
    tol: Tol,
) -> Result<Division, BooleanError> {
    let desync = run_past_desync;
    let face = *faces.first().ok_or_else(desync)?;
    let refused = |gap| BooleanError::EdgeInFace { edge, face, gap };
    let loops: Vec<(FaceKey, BTreeSet<EdgeKey>)> = faces
        .iter()
        .map(|&f| (f, body.proven_face(f).edge_set()))
        .collect();
    // The face whose loops hold `cell`, which a refusal about it names:
    // the edge itself lies in all of them, and is named against the
    // first.
    let at_fault = |cell: Cell| match cell {
        Cell::Edge(e) if e == edge => Some(face),
        _ => loops
            .iter()
            .find(|(f, edges)| match cell {
                Cell::Edge(g) => edges.contains(&g),
                Cell::Vertex(v) => on_face_loops(body, *f, v),
                Cell::Face(_) => false,
            })
            .map(|&(f, _)| f),
    };
    let (carrier, span) = span_of(body, edge).ok_or_else(desync)?;
    let along = Span::new(&carrier, span);
    // The crossings, as their records name them.
    let mut crossings: Vec<Crossing<T>> = Vec::new();
    for row in records.rows() {
        for crossing in crossing_named(body, records, &row.record, edge, &loops, &along, band)? {
            // A corner two records name is one crossing.
            match crossings.iter_mut().find(|c| {
                matches!((c.crossed, crossing.crossed), (Crossed::Corner(a), Crossed::Corner(b)) if a == b)
            }) {
                Some(same) => same.named.extend(crossing.named),
                None => crossings.push(crossing),
            }
        }
    }
    if crossings.is_empty() {
        return Err(refused(EdgeInFaceGap::Unrecorded));
    }
    // An edge keeps `[t0, t]` at each split, so the crossings go from its
    // far end back: along the edge, and along each edge of the loops it
    // crosses, as indices into `ordered`.
    let mut ordered: Vec<Crossing<T>> = Vec::new();
    let crossed_cell = |crossed: Crossed<T>| match crossed {
        Crossed::Edge(g, _) => Cell::Edge(g),
        Crossed::Corner(v) => Cell::Vertex(v),
    };
    // A crossed edge, a crossing's corner or a resting vertex's edge
    // outside every face's loops is a crossing read against no face:
    // the division ran past its own reading.
    let refused_at = |cell: Cell, gap| match at_fault(cell) {
        Some(face) => BooleanError::EdgeInFace { edge, face, gap },
        None => desync(),
    };
    for crossing in crossings {
        let slot = slot_from_far_end(
            &carrier,
            ordered.iter().map(|c| c.at),
            crossing.at,
            || refused_at(crossed_cell(crossing.crossed), EdgeInFaceGap::AtACrossing),
            band,
        )?;
        ordered.insert(slot, crossing);
    }
    let mut crossed_edges: BTreeMap<EdgeKey, Vec<(T, usize)>> = BTreeMap::new();
    for (k, crossing) in ordered.iter().enumerate() {
        if let Crossed::Edge(g, at) = crossing.crossed {
            let on_g = crossed_edges.entry(g).or_default();
            let (g_carrier, _) = span_of(body, g).ok_or_else(desync)?;
            let slot = slot_from_far_end(
                &g_carrier,
                on_g.iter().map(|&(t, _)| t),
                at,
                || refused_at(Cell::Edge(g), EdgeInFaceGap::AtACrossing),
                band,
            )?;
            on_g.insert(slot, (at, k));
        }
    }
    let stood = stood_at(&along, &ordered, (contacts, points), band);
    let divided = |e: EdgeKey| e == edge || crossed_edges.contains_key(&e);
    // Each vertex a record rests on a divided edge, by the record, with
    // the index along that edge of the piece holding it: how many of the
    // edge's crossings it lies past. Read before any split, on the
    // undivided edges.
    let mut resting: BTreeMap<[Cell; 2], Resting> = BTreeMap::new();
    // The edge's edge-on-face records with the faces it is divided
    // against: each piece lying in one has both ends on it.
    let edge_face: BTreeSet<[Cell; 2]> = faces
        .iter()
        .filter_map(|&f| Contact::of(Cell::Edge(edge), Cell::Face(f)).ok())
        .map(Contact::cells)
        .collect();
    // Every other record of a divided edge, read on its pieces once it is
    // divided: by the edge, the record's cells and its place in `records`.
    let mut reread: BTreeMap<EdgeKey, Vec<([Cell; 2], usize)>> = BTreeMap::new();
    for (index, row) in records.rows().iter().enumerate() {
        let named = row.record.cells();
        if ordered.iter().any(|c| c.named.contains(&named)) || edge_face.contains(&named) {
            continue;
        }
        match row.record.kind() {
            ContactKind::VertexEdge(vertex, on) if divided(on) => {
                let point = crate::readback::vertex_point(body, vertex).map_err(|_| desync())?;
                let (t, crossings, on_carrier): (T, Vec<T>, geom::Curve3<T>) = if on == edge {
                    (
                        on_span(&along, point, band, refused(EdgeInFaceGap::Unplaced))?,
                        ordered.iter().map(|c| c.at).collect(),
                        carrier.clone(),
                    )
                } else {
                    let (other, other_span) = span_of(body, on).ok_or_else(desync)?;
                    (
                        on_span(
                            &Span::new(&other, other_span),
                            point,
                            band,
                            refused_at(Cell::Edge(on), EdgeInFaceGap::Unplaced),
                        )?,
                        crossed_edges
                            .get(&on)
                            .ok_or_else(desync)?
                            .iter()
                            .map(|&(at, _)| at)
                            .collect(),
                        other,
                    )
                };
                let mut past = 0;
                for at in crossings {
                    past += usize::from(parting_order(&on_carrier, (t, at), band, || {
                        refused_at(Cell::Edge(on), EdgeInFaceGap::AtACrossing)
                    })?);
                }
                resting.insert(named, Resting { vertex, on, past });
            }
            _ => {
                let mut of = named.into_iter().filter_map(|c| match c {
                    Cell::Edge(e) if divided(e) => Some(e),
                    _ => None,
                });
                match (of.next(), of.next()) {
                    (None, _) => {}
                    (Some(e), None) => {
                        reread.entry(e).or_default().push((named, index))
                    }
                    (Some(e), Some(_)) => {
                        return Err(refused_at(Cell::Edge(e), EdgeInFaceGap::Unplaced));
                    }
                }
            }
        }
    }
    let mut pieces = vec![edge];
    let mut ends = Vec::new();
    // Each crossing's two vertices, by the records naming it.
    let mut joined: Vec<(Vec<[Cell; 2]>, VertexKey, VertexKey)> = Vec::new();
    // Each divided edge's pieces along it, from its start.
    let mut along_pieces: BTreeMap<EdgeKey, Vec<EdgeKey>> = BTreeMap::new();
    // Each crossing's vertex on the edge of the loops it crosses.
    let mut on_loops: BTreeMap<usize, VertexKey> = BTreeMap::new();
    let mut division_minted = Vec::new();
    for (&g, on_g) in &crossed_edges {
        let mut minted = Vec::new();
        for &(at, k) in on_g {
            let split = body.split_edge_at(g, at, ordered[k].point, tol)?;
            minted.push(split.new_edge);
            division_minted.push((split.new_edge, g));
            on_loops.insert(k, split.vertex);
        }
        along_pieces.insert(
            g,
            core::iter::once(g)
                .chain(minted.into_iter().rev())
                .collect(),
        );
    }
    for (k, crossing) in ordered.iter().enumerate() {
        let (on_boundary, on_loop) = match crossing.crossed {
            Crossed::Edge(g, _) => {
                let v = *on_loops.get(&k).ok_or_else(desync)?;
                (v, Some((g, v)))
            }
            Crossed::Corner(corner) => (corner, None),
        };
        let split = body.split_edge_onto(edge, crossing.at, on_boundary, tol)?;
        pieces.push(split.new_edge);
        division_minted.push((split.new_edge, edge));
        ends.push(Divided {
            on_edge: split.vertex,
            on_loop,
            of: stood[k].clone(),
        });
        joined.push((crossing.named.clone(), split.vertex, on_boundary));
    }
    along_pieces.insert(
        edge,
        core::iter::once(edge)
            .chain(pieces[1..].iter().rev().copied())
            .collect(),
    );
    let mut rewritten = ContactRecords::default();
    for (index, row) in records.rows().iter().enumerate() {
        if reread.values().flatten().any(|&(_, at)| at == index) {
            continue;
        }
        let named = row.record.cells();
        let at_crossings: Vec<_> = joined.iter().filter(|(n, ..)| n.contains(&named)).collect();
        if !at_crossings.is_empty() {
            for &(_, on_edge, on_boundary) in at_crossings {
                let record = Contact::new(body, Cell::Vertex(on_edge), Cell::Vertex(on_boundary))
                    .map_err(|_| desync())?;
                rewritten.push(Cited::new(record, row.cites.clone()));
            }
            continue;
        }
        let record = if let Some(rest) = resting.get(&named) {
            let piece = along_pieces
                .get(&rest.on)
                .and_then(|p| p.get(rest.past))
                .ok_or_else(desync)?;
            Contact::new(body, Cell::Vertex(rest.vertex), Cell::Edge(*piece))
        } else if edge_face.contains(&named) {
            continue;
        } else {
            rewritten.push(row.clone());
            continue;
        };
        rewritten.push(Cited::new(record.map_err(|_| desync())?, row.cites.clone()));
    }
    for (e, rows) in &reread {
        let between = if *e == edge {
            ends.iter().map(|end| Cell::Vertex(end.on_edge)).collect()
        } else {
            let on_e = crossed_edges.get(e).ok_or_else(desync)?;
            let minted = on_e.iter().map(|(_, k)| on_loops.get(k).copied());
            let minted: Option<Vec<VertexKey>> = minted.collect();
            minted
                .ok_or_else(desync)?
                .into_iter()
                .map(Cell::Vertex)
                .collect()
        };
        let pieces = along_pieces.get(e).ok_or_else(desync)?;
        let pieces = pieces.iter().copied().map(Cell::Edge).collect();
        for row in read_on_pieces(body, records, (Cell::Edge(*e), pieces, between), rows, band)? {
            rewritten.push(row);
        }
    }
    *records = rewritten;
    Ok(Division {
        pieces,
        crossings: ends,
        minted: division_minted,
    })
}

/// **The crossings `record` names of `edge`, its span `along`, with the
/// loops of the faces `loops` lists with their edges** ([`divide`]): an
/// edge-edge record with an edge of the loops, read where the two meet
/// ([`geom_brep::curve_pair::meet`]), once or twice (a line across an
/// arc); or a vertex-on-edge record of a vertex of the loops on the
/// edge, at the vertex's own point. None for any other record, or for one
/// whose every meeting is at an end of the edge that is placed.
///
/// A meeting at the edge's own end divides nothing, and is passed over
/// where a record of `records` or structure puts that end on what the
/// edge meets there ([`end_placed`]), which the parting reads at the end;
/// the record's other meetings are crossings still. A closed edge whose
/// vertex rests on an edge it crosses again is named so, by one record.
///
/// # Errors
///
/// [`BooleanError::EdgeInFace`], naming the face whose loops the record
/// names, where what the record names is not read as crossings:
/// [`EdgeInFaceGap::Overlap`] for a shared run,
/// [`EdgeInFaceGap::Unrecorded`] for no meeting,
/// [`EdgeInFaceGap::EndOnBoundary`] for one at an end of the edge that
/// nothing places,
/// [`EdgeInFaceGap::Unplaced`] for a vertex off the edge's interior,
/// and [`EdgeInFaceGap::CrossedCurve`] where the meeting has no closed
/// form; [`BooleanError::Escalated`] where the meeting or the vertex's
/// place is in band.
fn crossing_named<T: geom::StoresFoot>(
    body: &Body<T>,
    records: &ContactRecords,
    record: &Contact,
    edge: EdgeKey,
    loops: &[(FaceKey, BTreeSet<EdgeKey>)],
    along: &Span<'_, T>,
    band: Band,
) -> Result<Vec<Crossing<T>>, BooleanError> {
    let named = record.cells();
    Ok(match record.kind() {
        ContactKind::EdgeEdge(x, y) if x == edge || y == edge => {
            let crossed = if x == edge { y } else { x };
            let Some(&(face, _)) = loops.iter().find(|(_, edges)| edges.contains(&crossed)) else {
                return Ok(Vec::new());
            };
            let refused = |gap| BooleanError::EdgeInFace { edge, face, gap };
            let (other, other_span) =
                span_of(body, crossed).ok_or_else(|| refused(EdgeInFaceGap::CrossedCurve))?;
            let met = meet(along, &Span::new(&other, other_span), band)
                .map_err(|r| meet_refused(r.fault, refused(EdgeInFaceGap::CrossedCurve)))?;
            if met.shares_a_run() {
                return Err(refused(EdgeInFaceGap::Overlap));
            }
            if met.points.is_empty() {
                return Err(refused(EdgeInFaceGap::Unrecorded));
            }
            let mut out = Vec::new();
            for m in met.points {
                let crossed = match m.on_b {
                    Hit::On { t: on_crossed, .. } => Crossed::Edge(crossed, on_crossed),
                    Hit::End(which) => Crossed::Corner(end_at(body, crossed, which)),
                };
                let t = match m.on_a {
                    Hit::On { t, .. } => t,
                    Hit::End(which) if end_placed(records, end_at(body, edge, which), crossed) => {
                        continue;
                    }
                    Hit::End(_) => return Err(refused(EdgeInFaceGap::EndOnBoundary)),
                };
                out.push(Crossing {
                    at: t,
                    point: m.point,
                    crossed,
                    named: vec![named],
                });
            }
            out
        }
        ContactKind::VertexEdge(corner, e) if e == edge => {
            let Some(&(face, _)) = loops.iter().find(|&&(f, _)| on_face_loops(body, f, corner))
            else {
                return Ok(Vec::new());
            };
            let refused = |gap| BooleanError::EdgeInFace { edge, face, gap };
            let point =
                crate::readback::vertex_point(body, corner).map_err(|_| run_past_desync())?;
            vec![Crossing {
                at: on_span(along, point, band, refused(EdgeInFaceGap::Unplaced))?,
                point,
                crossed: Crossed::Corner(corner),
                named: vec![named],
            }]
        }
        _ => Vec::new(),
    })
}

/// The vertex at end `which` of edge `e`.
fn end_at<T: Decide>(body: &Body<T>, e: EdgeKey, which: SpanEnd) -> VertexKey {
    let (first, last) = crate::query::edge_ends(body, e);
    match which {
        SpanEnd::Start => first,
        SpanEnd::Stop => last,
    }
}

/// Whether end `v` of an edge is placed on `crossed`, the cell it meets
/// there: that corner itself or one a record puts at its point, or a
/// vertex a record rests on that edge.
fn end_placed<T>(records: &ContactRecords, v: VertexKey, crossed: Crossed<T>) -> bool {
    match crossed {
        Crossed::Corner(w) => v == w || partners(records, v).any(|x| x == w),
        Crossed::Edge(g, _) => records.vertex_edge().any(|on| on == (v, g)),
    }
}

/// Where `t` goes in `placed`, parameters along one edge from its far
/// end back ([`parting_order`]).
///
/// # Errors
///
/// `at_one_point()` where `t` is one of them; [`BooleanError::Escalated`]
/// where an order is in band, or where its two bounds disagree (in band at
/// the inf, apart at the sup: [`parting_order`]'s straddle).
fn slot_from_far_end<T: Decide>(
    carrier: &geom::Curve3<T>,
    placed: impl Iterator<Item = T>,
    t: T,
    at_one_point: impl Fn() -> BooleanError,
    band: Band,
) -> Result<usize, BooleanError> {
    let mut count = 0;
    for (k, at) in placed.enumerate() {
        // question-mark: which — slot_from_far_end names which slot.
        if parting_order(carrier, (t, at), band, &at_one_point)? {
            return Ok(k);
        }
        count = k + 1;
    }
    Ok(count)
}

/// Where an edge running past a face crosses the face's loops
/// ([`divide`]).
struct Crossing<T: geom_core::Real> {
    /// The edge's parameter there.
    at: T,
    /// Where the two meet: the bits a crossed edge's vertex is minted at.
    /// The edge's own vertex there lands on the key of the vertex it
    /// joins, the crossed edge's or the corner ([`Body::split_edge_onto`]).
    point: Point3<T>,
    /// What the edge crosses.
    crossed: Crossed<T>,
    /// The records naming the crossing, by their cells.
    named: Vec<[Cell; 2]>,
}

/// The cell of a face's loops an edge crosses ([`Crossing`]).
#[derive(Clone, Copy)]
enum Crossed<T> {
    /// A vertex of the loops.
    Corner(VertexKey),
    /// An edge of the loops, with its parameter at the crossing.
    Edge(EdgeKey, T),
}

/// A vertex a record rests on an edge [`divide`] divides, and the index
/// along that edge of the piece holding it.
struct Resting {
    vertex: VertexKey,
    on: EdgeKey,
    past: usize,
}

/// An edge's certified carrier and its span.
pub(super) fn span_of<T: Decide>(body: &Body<T>, e: EdgeKey) -> Option<(geom::Curve3<T>, (T, T))> {
    let curve = body.edge(e).and_then(crate::live::EdgeView::certified)?;
    Some((curve.carrier().clone(), curve.params()))
}

/// Where `point` sits inside `span`: its parameter there, or `outside`
/// where it reads off the span or at an end of it.
///
/// # Errors
///
/// `outside` as above; [`BooleanError::Escalated`] where the reading is
/// in band.
pub(super) fn on_span<T: geom::StoresFoot>(
    span: &Span<'_, T>,
    point: Point3<T>,
    band: Band,
    outside: BooleanError,
) -> Result<T, BooleanError> {
    let (t0, t1) = span.params();
    match span.contact(point, geom::mid_param(t0, t1), band) {
        Ok(Some(Hit::On { t, .. })) => Ok(t),
        Ok(Some(Hit::End(_)) | None) => Err(outside),
        // A spline's walk that could not run leaves the point unplaced,
        // the refusal `outside` names.
        Err(refusal) => {
            Err(AskedReading::of_division_point(&refusal).map_or(outside, AskedReading::raise))
        }
    }
}

/// Whether `a` lies past `b` along an edge [`divide`] divides
/// ([`BooleanDecision::PartingOrder`]), two parameters of its `carrier`.
/// A parameter is no length (D4 (iii)): their gap is metered at the
/// carrier's speed ([`geom::carrier_speed::speed_range`]), each acted-on
/// side under the bound that makes it sound:
/// - the order (`SlitRead::PartingOrder`) at the inf, which under-reads the
///   arc, so a decided side is two points apart by more than the band;
/// - one point (`SlitRead::PartingOnePoint`), read where the order is in
///   band, at the sup, which over-reads it, so a Zero is within the band
///   in arc and so in chord;
/// - where the two disagree (an order in band at the inf, apart at the
///   sup), it escalates on both bounds (`SlitRead::PartingStraddle`).
///
/// A spline's floor may read zero, below or poison: no certified inf is
/// in hand there, so its order rides the finding lane on the parameter's
/// own sign (`decide_flagged`, ledger row F45), and its Zero is read at
/// the sup as above.
///
/// # Errors
///
/// `at_one_point()` ([`EdgeInFaceGap::AtACrossing`]) where the two are one
/// point; [`BooleanError::Escalated`] where the order is in band.
fn parting_order<T: Decide>(
    carrier: &geom::Curve3<T>,
    (a, b): (T, T),
    band: Band,
    at_one_point: impl FnOnce() -> BooleanError,
) -> Result<bool, BooleanError> {
    use geom_core::k_stats::{decide_flagged_reported, decide_reported, straddle};
    let (inf, sup) = geom::carrier_speed::speed_range(carrier);
    let order = if geom_core::structure_ascends(T::zero(), inf.get()) {
        decide_reported(SlitRead::PartingOrder, Margin::metered(a - b, inf), band)
    } else {
        decide_flagged_reported(SlitRead::PartingOrder, a - b, band, "F45")
    }?;
    match order.sign {
        Sign::Positive => return Ok(true),
        Sign::Negative => return Ok(false),
        Sign::Zero => {}
    }
    let one = decide_reported(
        SlitRead::PartingOnePoint,
        Margin::metered_sup(a - b, sup),
        band,
    )?;
    match one.sign {
        Sign::Zero => Err(at_one_point()),
        Sign::Positive => Err(straddle(SlitRead::PartingStraddle, order, one, band).into()),
        Sign::Negative => Err(straddle(SlitRead::PartingStraddle, one, order, band).into()),
    }
}

/// [`divide`]'s refusal of a meeting of an edge with an edge of a
/// face's loops: `unread` where the reader's walk or root finder does
/// not settle it.
pub(super) fn meet_refused(fault: MeetFault, unread: BooleanError) -> BooleanError {
    match fault.kind() {
        MeetKind::Fault { .. } => BooleanError::ClassificationInvariant {
            what: "the meeting reader contradicted itself on two edges' carriers",
        },
        kind => AskedReading::of_division(kind).map_or(unread, AskedReading::raise),
    }
}

/// An edge [`divide`] divides that no longer resolves.
fn run_past_desync() -> BooleanError {
    BooleanError::JoinDesync {
        what: "an edge running past a face does not resolve",
    }
}

/// A joint the parting made that no longer resolves.
pub(super) fn joint_desync(what: &'static str) -> BooleanError {
    BooleanError::JoinDesync { what }
}

/// Whether a record puts vertex `v`, which no loop of `face` passes
/// through, inside an edge of `face`'s boundary.
fn touches_boundary_between<T: Decide>(
    body: &Body<T>,
    contacts: &ContactRecords,
    v: VertexKey,
    face: FaceKey,
) -> bool {
    if on_face_loops(body, face, v) {
        return false;
    }
    let boundary = body.proven_face(face).edge_set();
    contacts
        .vertex_edge()
        .any(|(x, g)| x == v && boundary.contains(&g))
}

/// **Rests vertex `v` on a vertex of `face`'s loops**, where one record
/// puts it inside edge `g` of `face`'s boundary: `g` is divided on `v`'s
/// point key ([`Body::split_edge_onto`]), and the record becomes a
/// vertex-vertex record of `v` and the new vertex, citing what it cited,
/// which the parting joins ([`part`]). Returns `(split.new_edge, g)`, the
/// split's piece and the edge it was divided off, for the parting's
/// lineage ([`ReadBack::minted_edge`]).
/// A record resting another vertex on `g` goes to the piece holding it,
/// ordered against `v`'s point along `g`
/// ([`BooleanDecision::PartingOrder`]), as [`divide`] places one. Any other
/// record of `g`, which lies in another face or crosses another edge, is
/// read on its two pieces and the vertex between them ([`read_on_pieces`]).
///
/// # Errors
///
/// `refused` of [`EdgeInFaceGap::EndOnBoundary`] where several records put
/// `v` on the boundary, `v`'s point reads off `g`'s interior, or `g` is
/// an edge an earlier parting of this run made (`made`), whose twins and
/// records the parting keeps by key; of [`EdgeInFaceGap::Unplaced`] where
/// another vertex that a record rests on `g` reads off its interior, and of
/// [`EdgeInFaceGap::AtACrossing`] where that vertex lies at `v`'s point;
/// [`read_on_pieces`]'s; [`BooleanError::Escalated`] where a place or an
/// order along `g` is in band; the split's refusal.
fn rest_on_boundary<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    records: &mut ContactRecords,
    (v, face): (VertexKey, FaceKey),
    made: &BTreeSet<EdgeKey>,
    refused: impl Fn(EdgeInFaceGap) -> BooleanError,
    band: Band,
    tol: Tol,
) -> Result<(EdgeKey, EdgeKey), BooleanError> {
    let boundary = body.proven_face(face).edge_set();
    let touched: Vec<EdgeKey> = records
        .vertex_edge()
        .filter(|&(x, g)| x == v && boundary.contains(&g))
        .map(|(_, g)| g)
        .collect();
    let [g] = touched[..] else {
        return Err(refused(EdgeInFaceGap::EndOnBoundary));
    };
    if made.contains(&g) {
        return Err(refused(EdgeInFaceGap::EndOnBoundary));
    }
    let (carrier, span) = span_of(body, g).ok_or_else(run_past_desync)?;
    let along = Span::new(&carrier, span);
    let point_of =
        |u: VertexKey| crate::readback::vertex_point(body, u).map_err(|_| run_past_desync());
    let point = point_of(v)?;
    let at = on_span(&along, point, band, refused(EdgeInFaceGap::EndOnBoundary))?;
    // Each other vertex resting on `g`, by its record, and how many of
    // `g`'s pieces it lies past: the piece the split mints, or `g`'s own.
    let mut resting: BTreeMap<[Cell; 2], Resting> = BTreeMap::new();
    // Every other record of `g`, read on its pieces once it is divided.
    let mut reread: Vec<([Cell; 2], usize)> = Vec::new();
    for (index, row) in records.rows().iter().enumerate() {
        let named = row.record.cells();
        if !named.contains(&Cell::Edge(g)) {
            continue;
        }
        match row.record.kind() {
            ContactKind::VertexEdge(u, _) if u == v => {}
            ContactKind::VertexEdge(u, _) => {
                let t = on_span(&along, point_of(u)?, band, refused(EdgeInFaceGap::Unplaced))?;
                let past = parting_order(&carrier, (t, at), band, || {
                    refused(EdgeInFaceGap::AtACrossing)
                })?;
                resting.insert(
                    named,
                    Resting {
                        vertex: u,
                        on: g,
                        past: usize::from(past),
                    },
                );
            }
            _ => reread.push((named, index)),
        }
    }
    let split = body.split_edge_onto(g, at, v, tol)?;
    let pieces = [g, split.new_edge];
    let mut rewritten = ContactRecords::default();
    for (index, row) in records.rows().iter().enumerate() {
        if reread.iter().any(|&(_, at)| at == index) {
            continue;
        }
        let named = row.record.cells();
        let record = if let Some(rest) = resting.get(&named) {
            let piece = pieces.get(rest.past).ok_or_else(run_past_desync)?;
            Contact::new(body, Cell::Vertex(rest.vertex), Cell::Edge(*piece))
        } else if named.contains(&Cell::Edge(g)) {
            Contact::new(body, Cell::Vertex(v), Cell::Vertex(split.vertex))
        } else {
            rewritten.push(row.clone());
            continue;
        };
        rewritten.push(Cited::new(
            record.map_err(|_| run_past_desync())?,
            row.cites.clone(),
        ));
    }
    if !reread.is_empty() {
        let divided = (
            Cell::Edge(g),
            pieces.map(Cell::Edge).to_vec(),
            vec![Cell::Vertex(split.vertex)],
        );
        for row in read_on_pieces(body, records, divided, &reread, band)? {
            rewritten.push(row);
        }
    }
    *records = rewritten;
    Ok((split.new_edge, g))
}

/// The vertices a vertex-vertex record puts on `v`'s point.
fn partners(contacts: &ContactRecords, v: VertexKey) -> impl Iterator<Item = VertexKey> + '_ {
    contacts.vertex_vertex().filter_map(move |(x, y)| {
        if x == v {
            Some(y)
        } else if y == v {
            Some(x)
        } else {
            None
        }
    })
}

/// The vertices of `face`'s loops a vertex-vertex record puts on `v`'s
/// point: where `v` ends an edge lying in `face`, the vertex the
/// parting joins it to ([`part`]).
fn joins<T: Decide>(
    body: &Body<T>,
    contacts: &ContactRecords,
    v: VertexKey,
    face: FaceKey,
) -> Vec<VertexKey> {
    partners(contacts, v)
        .filter(|&w| on_face_loops(body, face, w))
        .collect()
}

/// Whether a loop of `face` passes through `v`.
fn on_face_loops<T: Decide>(body: &Body<T>, face: FaceKey, v: VertexKey) -> bool {
    !loop_leaving(body, face, v).is_empty()
}

/// The half-edges of `face`'s loops leaving `v`: one per pass of a loop
/// through it.
pub(super) fn loop_leaving<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    v: VertexKey,
) -> Vec<HalfEdgeKey> {
    body.proven_face(face)
        .edges()
        .into_iter()
        .filter(|e| e.ends[0] == v)
        .map(|e| e.half)
        .collect()
}

/// **The pass of `face`'s loops through `x` that an edge ending at `x`
/// leaves into**, by the half-edge leaving `x` there: the one pass, or,
/// where the loops pass `x` more than once (a vertex on a wrap edge, both
/// of whose halves bound the face), the one whose corner holds the way
/// `aim` the edge leaves `x`, read as the cut reads a corner
/// ([`crate::star::corner::corner_holds`] under
/// [`crate::rows::RIDER_PASS`]: each side levered at the lesser of its
/// bound's reach and the edge's, a heading along a bound read one order
/// down). `None` where no loop passes `x`.
///
/// # Errors
///
/// `refused` of [`EdgeInFaceGap::Shared`] where the edge's aim is not in
/// hand, a corner's bound is null scaffolding, the heading lies along a
/// bound, a corner's two bounds are one ray and the heading is not decided
/// inside both, or no corner or more than one holds it; of [`EdgeInFaceGap::NoNormal`] where the face has no
/// normal at `x` to read by; [`BooleanError::Escalated`]
/// ([`BooleanDecision::RiderPass`]) where a sign is in band;
/// [`BooleanError::JoinDesync`] where a half-edge does not resolve; the
/// normal's reading otherwise ([`normal_read`]).
pub(super) fn pass_into<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    x: VertexKey,
    aim: Option<crate::star::corner::Aim<T>>,
    refused: &dyn Fn(EdgeInFaceGap) -> BooleanError,
    band: Band,
) -> Result<Option<HalfEdgeKey>, BooleanError> {
    use crate::star::corner::Holds;
    let passes = loop_leaving(body, face, x);
    let [_, _, ..] = passes[..] else {
        return Ok(passes.first().copied());
    };
    let unread = || refused(EdgeInFaceGap::Shared);
    let aim = aim.ok_or_else(unread)?;
    let desync = || BooleanError::JoinDesync {
        what: "a pass of a face's loops through a vertex does not resolve",
    };
    let p = crate::readback::vertex_point(body, x).map_err(|_| desync())?;
    let n = normal_read(
        crate::face_normal::face_outward_normal_at(body, face, p, band),
        (
            || refused(EdgeInFaceGap::NoNormal),
            || refused(EdgeInFaceGap::NoNormal),
        ),
        "a vertex of a face's loops reads off the face's surface",
    )?;
    let mut holding = None;
    for out in passes {
        let back = body.get_half_edge(out).map(|h| h.prev).ok_or_else(desync)?;
        let mate = body.mate(back).ok_or_else(desync)?;
        let bounds = super::fate::departure(body, out).zip(super::fate::departure(body, mate));
        let bounds = bounds.ok_or_else(unread)?;
        let holds = crate::star::corner::corner_holds(
            &crate::rows::RIDER_PASS,
            aim.placed_at(p),
            bounds,
            || Err(unread()),
            BooleanError::from,
            n,
            band,
        )?;
        match holds {
            Holds::In if holding.is_none() => holding = Some(out),
            Holds::Out => {}
            _ => return Err(unread()),
        }
    }
    holding.map(Some).ok_or_else(unread)
}

/// **A face's outward normal as the parting reads it**: an escalation
/// as the normal's own decision; a refusal its standing keeps (a chart
/// the point door reads no normal on), `unread`, this reading's limit;
/// an abort (the point off the face's surface) the broken invariant
/// `off`; `none` where the door answers no normal.
fn normal_read<T: Real>(
    read: Result<Option<geom_brep::OutwardNormal<T>>, crate::face_normal::NormalAtError>,
    (none, unread): (impl FnOnce() -> BooleanError, impl FnOnce() -> BooleanError),
    off: &'static str,
) -> Result<geom_core::Vec3<T>, BooleanError> {
    match read {
        Ok(Some(n)) => Ok(n.vec()),
        Ok(None) => Err(none()),
        Err(why @ crate::face_normal::NormalAtError::Escalated { .. }) => {
            Err(AskedReading::held(AskedReading::of_normal(&why)))
        }
        Err(why) => Err(match why.standing() {
            Ok(_) => unread(),
            Err(crate::face_normal::NormalAbort::KernelFault) => {
                BooleanError::ClassificationInvariant { what: off }
            }
        }),
    }
}

/// **Closes the strut `made` that parting off a copy at one end of an
/// edge lying in `face` left** ([`part`]): across the one loop, outline
/// `outer`, the strut divides the face, the piece keeping the face's side
/// on its own chart; across two, the other loop becomes a face of its
/// own and the strut is killed with it. The piece divided off, if any.
///
/// # Errors
///
/// `None` where the strut lies on one hole; `Some` of the Euler
/// operators' refusals.
fn close_strut<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    outer: crate::entity::LoopKey,
    made: crate::euler::MevCreated,
    tol: Tol,
) -> Result<Option<FaceKey>, Option<BooleanError>> {
    let loop_of = |body: &Body<T>, he: HalfEdgeKey| {
        proven(&body.half_edges, he, EntityId::HalfEdge).parent_loop
    };
    let (lp, lm) = (loop_of(body, made.he_plus), loop_of(body, made.he_minus));
    if lp == lm {
        if lp != outer {
            return Err(None);
        }
        let ring = body
            .kemr_minting(made.he_plus, made.he_minus, tol)
            .map_err(|e| Some(e.into()))?
            .ring;
        // The piece is the face's own region on its own chart, not a hole
        // of it promoted: it keeps the face's side.
        let piece = body
            .mfkrh_piece_minting(ring, tol)
            .map_err(|e| Some(e.into()))?
            .face;
        return Ok(Some(piece));
    }
    let (ring, he) = if lp == outer {
        (lm, made.he_minus)
    } else {
        (lp, made.he_plus)
    };
    body.mfkrh_minting(ring, FaceSurface::Inherit, tol)
        .map_err(|e| Some(e.into()))?;
    body.kef_minting(he, tol).map_err(|e| Some(e.into()))?;
    Ok(None)
}

/// Whether a record puts `v` inside an edge.
fn touches_an_edge(contacts: &ContactRecords, v: VertexKey) -> bool {
    contacts.vertex_edge().any(|(x, _)| x == v)
}

/// **What the readers of an edge beside a spline wall take from the body**:
/// a unit cube whose top is a net of three spans along its edge at `y = 0`,
/// that edge divided at `x = 0.3`, inside the first span.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod beside_a_spline_wall_rows {
    use super::{EdgeInFaceGap, walls_inside};
    use crate::boolean::BooleanError;
    use crate::{Body, EdgeKey, FaceKey, HalfEdgeKey};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// **An arc and its chord run between the same two vertices and are no
    /// twins**: a curve is not told by its ends. Red where either's curve is
    /// not asked.
    #[test]
    fn an_arc_is_no_twin_of_its_chord() {
        let (body, _, _) = crate::test_support_fixtures::half_disc_cap(0.0, Tol::witness());
        let ends = |e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            std::collections::BTreeSet::from([a, b])
        };
        let edges: Vec<_> = body.edges().map(|(e, _)| e).collect();
        let [one, two] = edges[..] else {
            panic!("an arc and its chord: {edges:?}")
        };
        assert_eq!(ends(one), ends(two));
        for e in [one, two] {
            let band = Band::linear(Tol::witness()).unwrap();
            let other = if e == one { two } else { one };
            let cells = [e, other].map(crate::Cell::Edge);
            let record = crate::Contact::new(&body, cells[0], cells[1]).unwrap();
            let none = crate::ContactRecords::default();
            let twins = super::twins(&body, &none, (e, &[&record]), band);
            assert!(twins.is_empty(), "{e:?}: {twins:?}");
        }
    }

    /// **Two straight edges whose ends are the same points are twins by either
    /// record**: one naming the two edges, or one putting each two ends at one
    /// point. An edge named with this one that leaves it at an end is none.
    /// Red where either record is not read, and where a named edge is not asked
    /// for its ends.
    #[test]
    fn two_edges_on_one_line_are_twins_by_either_record() {
        use crate::coincidence::{Cited, Cites};
        use crate::{Cell, Contact, ContactRecords};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let brick = |at| crate::test_support_fixtures::brick::<f64>(at, at, (0.0, 1.0), tol);
        let mut body = brick((0.0, 1.0));
        crate::instance::graft_disjoint(&mut body, &brick((1.0, 2.0))).unwrap();
        let at = |v| crate::readback::vertex_point(&body, v).unwrap();
        // The edges with an end at the foot of the line the bricks meet on.
        let foot = |v| {
            let p: Point3<f64> = at(v);
            (p.x, p.y, p.z) == (1.0, 1.0, 0.0)
        };
        let from_the_foot: Vec<_> = body
            .edges()
            .filter_map(|(e, _)| {
                let (p, q) = body.edge_vertices(e)?;
                let (near, far) = if foot(p) { (p, q) } else { (q, p) };
                foot(near).then_some((e, near, far))
            })
            .collect();
        let (on, off): (Vec<_>, Vec<_>) = from_the_foot
            .into_iter()
            .partition(|&(_, _, far)| at(far).z == 1.0);
        let [(e, e0, e1), (x, x0, x1)] = on[..] else {
            panic!("an upright edge of each brick: {on:?}")
        };
        assert_eq!(off.len(), 4, "two level edges of each brick");
        let record = |a, b| Contact::new(&body, a, b).unwrap();
        let none = ContactRecords::default();
        let twins = |records: &ContactRecords, named: &[&Contact]| {
            super::twins(&body, records, (e, named), band)
        };

        assert!(twins(&none, &[]).is_empty(), "nothing names the two");
        let pair = record(Cell::Edge(e), Cell::Edge(x));
        assert!(twins(&none, &[&pair]).into_iter().eq([x]));
        let ends: ContactRecords = [(e0, x0), (e1, x1)]
            .map(|(v, w)| record(Cell::Vertex(v), Cell::Vertex(w)))
            .map(|contact| Cited::new(contact, Cites::decided(0)))
            .into_iter()
            .collect();
        assert!(twins(&ends, &[]).into_iter().eq([x]));
        for (side, _, _) in off {
            let pair = record(Cell::Edge(e), Cell::Edge(side));
            let got = twins(&none, &[&pair]);
            assert!(got.is_empty(), "{side:?} leaves {e:?}: {got:?}");
        }
    }

    /// The body, the two pieces of its edge from `x = 0` on, and its top.
    fn divided() -> (Body<f64>, [EdgeKey; 2], FaceKey) {
        let tol = Tol::witness();
        let (a, b) = (1.0 / 3.0, 2.0 / 3.0);
        let along = KnotVector::clamped(vec![0., 0., 0., a, b, 1., 1., 1.], 2).unwrap();
        let across = KnotVector::clamped(vec![0., 0., 0., 1., 1., 1.], 2).unwrap();
        let points = [0.0, a / 2.0, 0.5, 1.0 - a / 2.0, 1.0]
            .into_iter()
            .flat_map(|x| [0.0, 0.5, 1.0].map(|y| Point3::new(x, y, 1.0)))
            .collect();
        let top = geom::NurbsSurface::new(along, across, points, vec![1.0; 15]).unwrap();
        let (mut body, top) = crate::test_support_fixtures::cube_topped_at(top, tol);
        let at = |body: &Body<f64>, v| crate::readback::vertex_point(body, v).unwrap();
        let on = |p: Point3<f64>| p.y == 0.0 && p.z == 1.0;
        let edge = body.edges().map(|(e, _)| e).find(|&e| {
            let (v0, v1) = body.edge_vertices(e).unwrap();
            on(at(&body, v0)) && on(at(&body, v1))
        });
        let edge = edge.unwrap();
        let (from, _) = body.edge_vertices(edge).unwrap();
        let from_zero = at(&body, from).x == 0.0;
        let part = if from_zero { 0.3 } else { 0.7 };
        let made = body.split_edge(edge, part, tol).unwrap().new_edge;
        let pieces = if from_zero {
            [edge, made]
        } else {
            [made, edge]
        };
        (body, pieces, top)
    }

    fn half_on(body: &Body<f64>, edge: EdgeKey, face: FaceKey) -> HalfEdgeKey {
        let record = body.get_edge(edge).unwrap();
        let halves = [record.he_plus, record.he_minus];
        let on = |&he: &HalfEdgeKey| body.face_of_half_edge(he) == Some(face);
        halves.into_iter().find(on).unwrap()
    }

    /// **A piece of a wall's side is read by the points its own stretch
    /// asks**: three beside the piece inside the first span, five beside the
    /// other. Red where the whole side is asked of a piece of it.
    #[test]
    fn a_piece_of_a_side_asks_its_own_points() {
        let (body, pieces, top) = divided();
        let geom::Surface::Nurbs(net) = body.proven_face(top).expect_described() else {
            unreachable!("the top is a net")
        };
        let band = Band::linear(Tol::witness()).unwrap();
        let asked = pieces.map(|e| {
            let params = body.edge(e).unwrap().certified().unwrap().params();
            let he = half_on(&body, e, top);
            super::wall_row_beside(&body, (he, top), net, params, band).map(|b| b.len())
        });
        assert_eq!(asked, [Some(3), Some(5)]);
    }

    /// **An edge beside a spline wall is described again on its own carrier
    /// and interval, whichever of its halves is the wall's.** Red where one
    /// half is asked, or where the line's chord is drawn afresh: the second
    /// piece's starts at 0.
    #[test]
    fn a_draft_beside_a_spline_wall_keeps_the_edges_interval() {
        let (body, pieces, _) = divided();
        for e in pieces {
            let record = body.get_edge(e).unwrap();
            let curve = body.edge(e).unwrap().certified().unwrap();
            let (v0, v1) = body.edge_vertices(e).unwrap();
            let at = |v| crate::readback::vertex_point(&body, v).unwrap();
            let halves = [record.he_plus, record.he_minus];
            for halves in [halves, [halves[1], halves[0]]] {
                let ends = (at(v0), at(v1));
                let draft = crate::pcurves::intersection_draft(&body, halves, Some(curve), ends);
                assert_eq!(draft.span().1, curve.params(), "{e:?} {halves:?}");
            }
        }
    }

    /// **A spline wall is read against a plane alone**: against a cylinder
    /// whose ruling the edge is, it refuses. Red where the wall's points are
    /// read against the round face's tangent plane.
    #[test]
    fn a_spline_wall_beside_a_round_face_is_not_read() {
        let (mut body, [piece, _], _) = divided();
        let frame = crate::test_support::CylFrame {
            origin: Point3::new(0.0, 0.0, 3.0),
            axis: Vec3::unit_x(),
            radius: 2.0,
            u_ref: -Vec3::unit_z(),
        };
        let (us, vs) = ((-0.5, 0.5), (-1.0, 2.0));
        let tol = Tol::witness();
        let round = crate::test_support::cyl_wall_sheet(&mut body, frame, us, vs, tol);
        let read = walls_inside(&body, piece, round, Band::linear(tol).unwrap());
        let refused = matches!(
            read,
            Err(BooleanError::EdgeInFace {
                gap: EdgeInFaceGap::NoNormal,
                ..
            })
        );
        assert!(refused, "{read:?}");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod spline_wall_side_rows {
    use super::{EdgeInFaceGap, spline_wall_inside};
    use crate::boolean::BooleanError;
    use geom_brep::ssi::{ChartAxis, ChartEnd, ChartSide};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// How a wall reads against the floor `z = 0`, its outward normal up:
    /// the wall runs from its edge, the `x` axis over `[0, 3]` in three
    /// quadratic spans, to a rim one metre along `y` whose points stand at
    /// `heights`, asked over `run` of the edge.
    fn read(heights: [f64; 5], run: (f64, f64)) -> Result<bool, BooleanError> {
        let along = KnotVector::clamped(vec![0., 0., 0., 1., 2., 3., 3., 3.], 2).unwrap();
        let across = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let at = [0.0, 0.5, 1.5, 2.5, 3.0];
        let points = at
            .into_iter()
            .zip(heights)
            .flat_map(|(x, h)| [Point3::new(x, 0.0, 0.0), Point3::new(x, 1.0, h)])
            .collect();
        let net = geom::NurbsSurface::new(along, across, points, vec![1.0; 10]).unwrap();
        let side = ChartSide {
            fixed: ChartAxis::V,
            end: ChartEnd::Low,
        };
        let beside = geom_brep::chart_singularity::row_beside(&net, side, run).unwrap();
        spline_wall_inside(
            &beside,
            (Point3::new(1.5, 0.0, 0.0), Vec3::unit_z()),
            Band::linear(Tol::witness()).unwrap(),
            |gap| BooleanError::EdgeInFace {
                edge: crate::EdgeKey::default(),
                face: crate::FaceKey::default(),
                gap,
            },
        )
    }

    fn gap(read: Result<bool, BooleanError>) -> Option<EdgeInFaceGap> {
        match read {
            Err(BooleanError::EdgeInFace { gap, .. }) => Some(gap),
            _ => None,
        }
    }

    /// **A wall is on one side of the floor where every height beside the
    /// edge says so, and a wall that turns inside the edge's run refuses.**
    /// The turning wall is below the floor at the edge's middle and rises
    /// past it at one end: over the whole edge it refuses, over the part
    /// where it stays below it reads inside. Red where the wall is read at
    /// the edge's middle or at one point of the row, and where a part of
    /// the side is asked for all of it.
    #[test]
    fn a_wall_that_turns_along_the_edge_refuses() {
        assert!(read([-0.4; 5], (0.0, 3.0)).unwrap(), "into the material");
        assert!(!read([0.4; 5], (0.0, 3.0)).unwrap(), "out of it");
        let turns = [-0.4, -0.4, -0.4, -0.4, 0.4];
        assert_eq!(gap(read(turns, (0.0, 3.0))), Some(EdgeInFaceGap::SideTurns));
        assert_eq!(gap(read(turns, (3.0, 0.0))), Some(EdgeInFaceGap::SideTurns));
        assert!(read(turns, (0.0, 2.0)).unwrap(), "over the part below");
        // Along the floor at one end: on neither side there.
        let grazes = [-0.4, -0.4, -0.4, -0.4, 0.0];
        assert_eq!(
            gap(read(grazes, (0.0, 3.0))),
            Some(EdgeInFaceGap::SideTurns)
        );
    }

    /// **A height within the band is no side, and one in its gap
    /// escalates.** Red where the sign is read past no band.
    #[test]
    fn a_wall_beside_the_floor_is_read_against_the_band() {
        let eps = Tol::witness().eps();
        assert_eq!(
            gap(read([0.0; 5], (0.0, 3.0))),
            Some(EdgeInFaceGap::Tangent)
        );
        assert_eq!(
            gap(read([-0.5 * eps; 5], (0.0, 3.0))),
            Some(EdgeInFaceGap::Tangent)
        );
        let near = [-0.4, -0.4, -3.0 * eps, -0.4, -0.4];
        let got = read(near, (0.0, 3.0));
        assert!(matches!(got, Err(BooleanError::Escalated(..))), "{got:?}");
    }
}

/// **[`holding`] on a piece the containment door does not place**: a
/// 2×1×1 prism whose top face holds a lone-vertex ring, which the door
/// refuses ([`ContainError::EmptyLoop`]), read against an edge of the
/// top's boundary, whose carrier lies on the top's plane.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod unread_piece {
    use super::{Names, holding};
    use crate::Body;
    use crate::LoopBoundary;
    use crate::construction::MevSite;
    use crate::entity::{EdgeKey, FaceKey, LoopKey};
    use geom_core::{Band, Point3, Tol};

    /// The prism, its top face, the top's empty ring and an edge of the
    /// top's outer loop.
    fn top_with_an_empty_ring() -> (Body<f64>, FaceKey, LoopKey, EdgeKey) {
        let tol = Tol::witness();
        let p = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol,
        );
        let mut body = p.body;
        let outer = body.get_face(p.top_face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("the top is a cycle")
        };
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: first,
                    he2: first,
                },
                Point3::new(1.0, 0.5, 1.0),
                tol,
            )
            .unwrap();
        let ring = body.kemr(strut.he_plus, strut.he_minus).unwrap().ring;
        assert_eq!(
            body.get_face(p.top_face).unwrap().rings,
            vec![ring],
            "the strut's kill leaves the top one ring"
        );
        assert!(
            matches!(
                body.get_loop(ring).unwrap().boundary,
                LoopBoundary::Empty { .. }
            ),
            "the top's ring is a lone vertex"
        );
        let edge = body.get_half_edge(first).unwrap().edge;
        (body, p.top_face, ring, edge)
    }

    /// A lone-vertex ring bounds no area, so the face is read past it
    /// whether its ends or only a crossing name the pair. Red where the
    /// face door refused the face whose ends named it as a lone loop.
    #[test]
    fn a_lone_ring_leaves_the_face_read() {
        let (body, top, _, edge) = top_with_an_empty_ring();
        let band = Band::linear(Tol::witness()).unwrap();
        let read = |ends| {
            holding(
                &body,
                (&crate::ContactRecords::default(), &[]),
                edge,
                top,
                Names {
                    ends,
                    record: false,
                },
                band,
            )
        };
        let named = read(true);
        assert!(
            matches!(named, Ok(None)),
            "ends on the face: the face is read, got {named:?}"
        );
        let crossed = read(false);
        assert!(
            matches!(crossed, Ok(None)),
            "a crossing-only pair: the face is not asked, got {crossed:?}"
        );
    }
}

/// **[`holding`] of an edge whose middle lies on the face's boundary**:
/// the ridge of a wedge along `y` = 0 from `x` = 0 to 4, in the plane of a
/// prism's top, whose outline passes the ridge's middle.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod middle_on_the_boundary {
    use super::{BooleanError, EdgeInFaceGap, Held, Names, holding};
    use crate::test_support_fixtures::{
        FaceGeometry, describe_as_intersections, prism_ops, prism_z,
    };
    use geom_core::{Band, Point3, Tol};

    /// A wedge whose two faces go down from its ridge, into the prism.
    const DOWN: [(f64, f64); 3] = [(-0.2, 0.5), (0.2, 0.5), (0.0, 1.0)];
    /// A wedge whose two faces go up from it, away from the prism.
    const UP: [(f64, f64); 3] = [(0.0, 1.0), (0.2, 1.5), (-0.2, 1.5)];

    /// [`holding`] of `wedge`'s ridge in the top of the prism over
    /// `outline`, the ridge's ends named and no record of a touch given.
    fn read(outline: &[(f64, f64)], wedge: &[(f64, f64); 3]) -> Result<Option<Held>, BooleanError> {
        let tol = Tol::witness();
        let prism = prism_z::<f64>(outline, 0.0, 1.0, tol);
        let (mut body, top) = (prism.body, prism.top_face);
        let before: Vec<_> = body.edges().map(|(e, _)| e).collect();
        prism_ops(
            &mut body,
            wedge,
            (0.0, 4.0),
            |y, z, x| Point3::new(x, y, z),
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        let ridge = body
            .edges()
            .map(|(e, _)| e)
            .filter(|e| !before.contains(e))
            .find(|&e| {
                let (a, b) = crate::query::edge_ends(&body, e);
                [a, b].into_iter().all(|v| {
                    let p = crate::readback::vertex_point(&body, v).unwrap();
                    p.y == 0.0 && p.z == 1.0
                })
            })
            .expect("the wedge has a ridge");
        holding(
            &body,
            (&crate::ContactRecords::default(), &[]),
            ridge,
            top,
            Names {
                ends: true,
                record: false,
            },
            Band::linear(tol).unwrap(),
        )
    }

    /// The outline's corner touches the ridge's middle from beside it, or
    /// its side runs along the whole ridge: the edge lies in no interior.
    ///
    /// Red where a middle on the boundary refuses by itself.
    #[test]
    fn an_edge_outside_the_face_or_along_its_boundary_does_not_lie_in_it() {
        for (what, outline) in [
            ("a corner", &[(2.0, 0.0), (4.0, 1.0), (0.0, 1.0)][..]),
            (
                "a side",
                &[(-1.0, 0.0), (5.0, 0.0), (5.0, 1.0), (-1.0, 1.0)],
            ),
        ] {
            let got = read(outline, &DOWN);
            assert!(matches!(got, Ok(None)), "{what}: {got:?}");
        }
    }

    /// The tip of a notch in the outline touches the ridge's middle, and
    /// the face holds the ridge to either side of it. It refuses where the
    /// wedge goes into the prism, and is passed over where it does not.
    ///
    /// Red where a middle on the boundary is taken for one outside.
    #[test]
    fn an_edge_the_face_holds_on_both_sides_of_its_middle_refuses() {
        let notched = [
            (-1.0, -1.0),
            (5.0, -1.0),
            (5.0, 1.0),
            (3.0, 1.0),
            (2.0, 0.0),
            (1.0, 1.0),
            (-1.0, 1.0),
        ];
        let got = read(&notched, &DOWN);
        assert!(
            matches!(
                got,
                Err(BooleanError::EdgeInFace {
                    gap: EdgeInFaceGap::Unrecorded,
                    ..
                })
            ),
            "{got:?}"
        );
        let clear = read(&notched, &UP);
        assert!(matches!(clear, Ok(None)), "faces going out: {clear:?}");
    }

    /// The outline's side crosses the ridge at its middle so nearly along
    /// it that the quarter points are in band: that escalates.
    ///
    /// Red where a quarter point in band is taken for one outside.
    #[test]
    fn a_quarter_point_in_band_refuses() {
        let lean = 5.0 * Tol::witness().eps();
        let outline = [
            (-1.0, -3.0 * lean),
            (5.0, 3.0 * lean),
            (5.0, 1.0),
            (-1.0, 1.0),
        ];
        let got = read(&outline, &DOWN);
        assert!(matches!(got, Err(BooleanError::Escalated(..))), "{got:?}");
    }
}

/// **A marched edge reads off a surface only where it crosses it**: a
/// plane tilted against the ring torus `(2, 0.5)` cuts two loops round the
/// tube, each marched to a periodic spline. Half of one, on its clamped
/// view, is crossed at isolated points by the cylinder of radius 2 about
/// the torus's axis, so the composite door reads it off that surface;
/// against its own torus it lies within the band along every piece, so
/// it stays unread, never off.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod marched_rider {
    use geom_core::{Band, Point3, Tol, Vec3};

    #[test]
    fn a_marched_edge_reads_off_a_crossed_surface_and_never_off_its_own() {
        let band = Band::linear(Tol::witness()).unwrap();
        let z = Vec3::new(0.0, 0.0, 1.0);
        let torus = geom::Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), z, Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let n = Vec3::new(0.5, 0.0, 0.75_f64.sqrt());
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), n, Vec3::unit_y()),
        };
        let geom_brep::SectionRead::Built(section) =
            geom_brep::pair_section(&plane, &torus, None, None::<geom_core::NoLane>, band).unwrap()
        else {
            panic!("a tilted plane is the section value's");
        };
        let carried = section
            .carry(Some(geom_brep::SsiLane::marched()), band)
            .unwrap();
        let geom::Curve3::Periodic(loop_) = &**carried.components()[0].carrier() else {
            panic!("a marched loop is a periodic spline");
        };
        let (a, b) = loop_.base_span();
        let span = (a, a + 0.5 * (b - a));
        let half = geom::Curve3::Nurbs(std::sync::Arc::new(loop_.clamped_view(span).unwrap()));
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, -3.0), z, Vec3::unit_x()),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        assert!(
            matches!(
                super::spline_on_analytic(&half, span, &wall, band),
                super::Placed::Off
            ),
            "the crossed wall reads it off"
        );
        assert!(
            matches!(
                super::spline_on_analytic(&half, span, &torus, band),
                super::Placed::Unread(_)
            ),
            "its own torus leaves it unread"
        );
    }

    /// **A spline whose net is in a plane reads on it**, though the crossing
    /// door answers it with no meeting, which alone would read as a carrier
    /// that lies on the plane along no piece. One whose light control point
    /// alone leaves the plane never reads off it.
    #[test]
    fn a_spline_in_a_plane_reads_on_it() {
        let band = Band::linear(Tol::witness()).unwrap();
        let bow = |z: f64, w: f64| {
            geom::Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(
                    geom_core::spline::Knots::from(
                        geom_core::spline::KnotVector::clamped(
                            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                            2,
                        )
                        .unwrap(),
                    ),
                    vec![
                        Point3::new(0.0, 0.0, 0.0),
                        Point3::new(1.0, 1.0, z),
                        Point3::new(2.0, 0.0, 0.0),
                    ],
                    vec![1.0, w, 1.0],
                )
                .unwrap(),
            ))
        };
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let read = |z, w| super::spline_on_analytic(&bow(z, w), (0.0, 1.0), &plane, band);
        assert!(
            matches!(read(0.0, 1.0), super::Placed::On(_)),
            "in the plane"
        );
        assert_eq!(read(0.5, 1.0), super::Placed::Off, "bowed out of it");
        assert_ne!(
            read(1e4 * band.zero(), 1e-6),
            super::Placed::Off,
            "its net out of the plane and the curve within the zero of it"
        );
    }
}

/// **A spline or spiric carrier's place on an analytic face is read over
/// its whole length: a spline that a plane holds all of is on it as a line
/// is, one certified off along its whole length is off, and an unread one
/// refuses as a rider wherever its ends or a record put it on the
/// face.** A 2×1×1 box and, in the same body, a triangular prism whose
/// keel, the vertical edge at `(0, ½)`, lies in the box's `x = 0` wall,
/// both its walls going into the box's material; the keel re-carried by a
/// straight NURBS through its own ends.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_rider {
    use super::{
        EdgeInFaceGap, LiesIn, OpContacts, Placed, ReadBack, conic_or_line_on, divide, part_riders,
        rest_on_boundary, riders,
    };
    use crate::Body;
    use crate::boolean::{BooleanError, Cell};
    use crate::coincidence::{Cited, Cites};
    use crate::entity::{EdgeKey, FaceKey};
    use crate::{Contact, ContactRecords};
    use geom_core::{Band, Point3, Tol, Vec3};
    use std::collections::{BTreeMap, BTreeSet};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The plane `x = 0`.
    fn wall_plane() -> geom::Surface<f64> {
        geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
        }
    }

    /// A NURBS of degree `p` on clamped `knots`, unit weights.
    fn nurbs(knots: Vec<f64>, p: usize, ctrl: Vec<Point3<f64>>) -> geom::Curve3<f64> {
        let n = ctrl.len();
        geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(knots, p).unwrap(),
                ctrl,
                vec![1.0; n],
            )
            .unwrap(),
        ))
    }

    /// The degree-one NURBS from `a` to `b` over `[0, 1]`.
    fn straight(a: Point3<f64>, b: Point3<f64>) -> geom::Curve3<f64> {
        nurbs(vec![0.0, 0.0, 1.0, 1.0], 1, vec![a, b])
    }

    /// The box, its `x = 0` wall, and the prism standing from `z0` to
    /// `z1` with its keel at `(0, ½)`, in one body; the keel's ends.
    fn box_and_keel(z: (f64, f64)) -> (Body<f64>, FaceKey, EdgeKey, [crate::VertexKey; 2]) {
        box_and_keel_at(0.0, z)
    }

    /// [`box_and_keel`] with the keel at `(x, ½)`.
    fn box_and_keel_at(
        x: f64,
        (z0, z1): (f64, f64),
    ) -> (Body<f64>, FaceKey, EdgeKey, [crate::VertexKey; 2]) {
        let tol = Tol::witness();
        let boxed = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol,
        );
        let wall = boxed.side_faces[3];
        let mut body = boxed.body;
        let prism = crate::test_support_fixtures::prism_z::<f64>(
            &[(x, 0.5), (1.0, 0.0), (1.0, 1.0)],
            z0,
            z1,
            tol,
        );
        crate::instance::graft_disjoint(&mut body, &prism.body).unwrap();
        let (lo, hi) = (
            vertex_at(&body, Point3::new(x, 0.5, z0)),
            vertex_at(&body, Point3::new(x, 0.5, z1)),
        );
        let keel = edge_between(&body, lo, hi);
        (body, wall, keel, [lo, hi])
    }

    fn vertex_at(body: &Body<f64>, p: Point3<f64>) -> crate::VertexKey {
        body.vertices()
            .find(|(_, v)| (*body.get_point(v.point).unwrap() - p).norm() < 1e-12)
            .map(|(k, _)| k)
            .unwrap()
    }

    fn edge_between(body: &Body<f64>, a: crate::VertexKey, b: crate::VertexKey) -> EdgeKey {
        body.edges()
            .find(|&(e, _)| {
                let (x, y) = crate::query::edge_ends(body, e);
                [x, y] == [a, b] || [x, y] == [b, a]
            })
            .map(|(e, _)| e)
            .unwrap()
    }

    fn records(body: &Body<f64>, pairs: &[(Cell, Cell)]) -> ContactRecords {
        pairs
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| {
                Cited::new(
                    Contact::new(body, x, y).unwrap(),
                    Cites::decided(u32::try_from(i).unwrap()),
                )
            })
            .collect()
    }

    /// The keel re-carried by a straight NURBS through its own two ends.
    fn as_spline(body: &mut Body<f64>, keel: EdgeKey) {
        let curve = body
            .get_curve_geom(body.get_edge(keel).unwrap().curve)
            .and_then(crate::CurveGeom::certified)
            .unwrap()
            .clone();
        let (t0, t1) = curve.params();
        let mut spec = curve.restated_spec();
        spec.carrier = geom_brep::StatedCurve::new(straight(
            curve.carrier().eval(t0),
            curve.carrier().eval(t1),
        ));
        (spec.param_start, spec.param_end) = (0.0, 1.0);
        body.set_edge_curve(keel, spec, Tol::witness())
            .expect("the straight NURBS keel certifies on its two walls");
    }

    /// What parting the riders of `body` comes to: each edge parted and the
    /// face it is parted in, or the refusal.
    fn parting(
        body: &mut Body<f64>,
        contacts: &ContactRecords,
    ) -> Result<Vec<(EdgeKey, FaceKey)>, BooleanError> {
        let input = body.clone();
        part_riders(
            body,
            (&OpContacts::of_edges(contacts.clone()), &BTreeMap::new()),
            (
                &mut Vec::new(),
                &mut ReadBack::new(|c| Ok((crate::boolean::Operand::A, c))),
            ),
            [Some(&input); 2],
            band(),
            Tol::witness(),
        )
        .map(|(parted, ..)| parted.iter().map(|p| (p.kept, p.face)).collect())
    }

    /// Holds the keel to one reading on its line and as a spline: the edges
    /// that ride in a face, and the faces each rides in, the keel in `face`
    /// among them.
    fn rides_as_its_line(
        body: &mut Body<f64>,
        contacts: &ContactRecords,
        (keel, face): (EdgeKey, FaceKey),
    ) {
        let read = |body: &Body<f64>| -> Vec<(EdgeKey, Vec<FaceKey>)> {
            let found = riders(body, contacts, band()).unwrap();
            let faces = |lies: &[LiesIn]| lies.iter().map(|l| l.face).collect();
            found.iter().map(|(e, lies)| (*e, faces(lies))).collect()
        };
        let line = read(body);
        assert_eq!(line, [(keel, vec![face])], "on its line");
        as_spline(body, keel);
        assert_eq!(read(body), line, "as a spline");
    }

    /// Holds the keel to one reading on its line and as a spline: a rider in
    /// `face`, and one parting, of the keel in `face`.
    fn parts_as_its_line(
        mut body: Body<f64>,
        contacts: &ContactRecords,
        (keel, face): (EdgeKey, FaceKey),
    ) {
        body.merge_all_solids().unwrap();
        let mut splined = body.clone();
        as_spline(&mut splined, keel);
        for (what, mut body) in [("on its line", body), ("as a spline", splined)] {
            let found = riders(&body, contacts, band()).unwrap();
            assert!(
                matches!(
                    &found[..],
                    [(e, lies)] if *e == keel
                        && matches!(lies[..], [LiesIn { face: f, .. }] if f == face)
                ),
                "{what} the keel is the one rider, in the face: {:?}",
                found.iter().map(|(e, _)| e).collect::<Vec<_>>()
            );
            let parted = parting(&mut body, contacts);
            assert!(
                matches!(&parted, Ok(p) if p[..] == [(keel, face)]),
                "{what} the keel parts in the face, got {parted:?}"
            );
        }
    }

    /// **A spline keel with both ends on a plane face is parted in it as its
    /// line is.** Red on a reading that leaves a spline lying in a plane
    /// unread (`CarrierUnread`), or takes it as lying in no face.
    #[test]
    fn a_spline_keel_with_both_ends_on_a_plane_face_parts_in_it() {
        let (body, wall, keel, ends) = box_and_keel((0.25, 0.75));
        let contacts = records(&body, &ends.map(|v| (Cell::Vertex(v), Cell::Face(wall))));
        parts_as_its_line(body, &contacts, (keel, wall));
    }

    /// **A spline keel in the wall's band refuses unread**, naming the keel
    /// and the wall, where records put both its ends on it: the keel stands
    /// one and a half zeros inside the wall. Red on a reading that takes an
    /// unread spline as lying in no face (`Ok`, no parting).
    #[test]
    fn a_spline_keel_in_the_band_of_a_plane_face_refuses_unread() {
        let (mut body, wall, keel, ends) = box_and_keel_at(1.5 * band().zero(), (0.25, 0.75));
        let contacts = records(&body, &ends.map(|v| (Cell::Vertex(v), Cell::Face(wall))));
        as_spline(&mut body, keel);
        let got = parting(&mut body, &contacts);
        assert!(
            matches!(
                got,
                Err(BooleanError::EdgeInFace {
                    edge,
                    face,
                    gap: EdgeInFaceGap::CarrierUnread,
                }) if edge == keel && face == wall
            ),
            "the spline keel refuses unread in the wall, got {got:?}"
        );
    }

    /// **A spline keel that runs on past the wall it lies in is read as its
    /// line is**: from `z = ½`, on the wall, to `z = 3/2`, past the wall's
    /// top edge, with a vertex-on-face record at its end, an edge-on-face
    /// record of the pair, and an edge-edge record of its crossing of the top
    /// edge. The box's top face it only crosses, which the composite door
    /// reads at one isolated point, so it lies in no piece of the top. Red
    /// where the spline refuses at either face or is a rider in the top.
    #[test]
    fn a_spline_keel_past_a_plane_face_is_a_rider_in_the_wall_alone() {
        let (mut body, wall, keel, [lo, _]) = box_and_keel((0.5, 1.5));
        let top = edge_between(
            &body,
            vertex_at(&body, Point3::new(0.0, 0.0, 1.0)),
            vertex_at(&body, Point3::new(0.0, 1.0, 1.0)),
        );
        let contacts = records(
            &body,
            &[
                (Cell::Vertex(lo), Cell::Face(wall)),
                (Cell::Edge(keel), Cell::Face(wall)),
                (Cell::Edge(keel), Cell::Edge(top)),
            ],
        );
        rides_as_its_line(&mut body, &contacts, (keel, wall));
    }

    /// **A spiric reads against a plane as a conic does**: on where the
    /// plane is its own (`x = ½`), off where it is parallel and a
    /// hundredth away, and off where it is tilted (`y = 0`, meeting the
    /// oval at points only). Red on a reading that leaves a spiric in its
    /// own plane unread (its rider would refuse where it lies in the
    /// face's plane as a section edge does).
    #[test]
    fn a_spiric_reads_on_its_own_plane_and_off_any_other() {
        let spiric = geom::Curve3::Spiric {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
            offset: 0.5,
        };
        let plane =
            |origin: Point3<f64>, normal: Vec3<f64>, u_ref: Vec3<f64>| geom::Surface::Plane {
                frame: geom::Frame::new(origin, normal, u_ref),
            };
        for (what, surface, on) in [
            (
                "its own plane",
                plane(Point3::new(0.5, 3.0, -1.0), Vec3::unit_x(), Vec3::unit_y()),
                true,
            ),
            (
                "a parallel plane a hundredth away",
                plane(Point3::new(0.51, 0.0, 0.0), -Vec3::unit_x(), Vec3::unit_y()),
                false,
            ),
            (
                "a tilted plane",
                plane(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
                false,
            ),
        ] {
            let read = conic_or_line_on(&spiric, (0.0, 1.0), &surface, band());
            let agrees = match &read {
                Ok(Placed::On(_)) => on,
                Ok(Placed::Off) => !on,
                _ => false,
            };
            assert!(agrees, "{what}: {read:?}, on: {on}");
        }
    }

    /// A U-shaped block whose `x = 1` face is a U in `(y, z)`: arms
    /// `y ∈ [0, 1]` and `y ∈ [2, 3]`, base `z ∈ [0, 1]`, the notch
    /// `y ∈ (1, 2), z ∈ (1, 2)` open. In the same body, a triangular
    /// prism whose keel runs along `y` at `(x, z) = (1, 1.5)` from
    /// `y = ½` to `y = 5/2`, its walls going into `x < 1`, the U's
    /// material side: the keel lies in the U face over `y ∈ [½, 1]` and
    /// `[2, 5/2]`, and crosses the notch between. Records: both keel
    /// ends on the face, the keel crossing the notch's two edges.
    fn keel_across_a_notch() -> (Body<f64>, FaceKey, EdgeKey, ContactRecords) {
        let (body, face, keel, [lo, hi]) = keel_on_the_u((0.5, 2.5));
        let notch = |y: f64| {
            edge_between(
                &body,
                vertex_at(&body, Point3::new(1.0, y, 1.0)),
                vertex_at(&body, Point3::new(1.0, y, 2.0)),
            )
        };
        let contacts: ContactRecords = [
            Contact::new(&body, Cell::Vertex(lo), Cell::Face(face)).unwrap(),
            Contact::new(&body, Cell::Vertex(hi), Cell::Face(face)).unwrap(),
            Contact::new(&body, Cell::Edge(keel), Cell::Edge(notch(1.0))).unwrap(),
            Contact::new(&body, Cell::Edge(keel), Cell::Edge(notch(2.0))).unwrap(),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, c)| Cited::new(c, Cites::decided(u32::try_from(i).unwrap())))
        .collect();
        (body, face, keel, contacts)
    }

    /// [`keel_across_a_notch`]'s U block and keel, the keel over `ys`:
    /// the body, the U face, the keel and its two ends, the lower first.
    fn keel_on_the_u(ys: (f64, f64)) -> (Body<f64>, FaceKey, EdgeKey, [crate::VertexKey; 2]) {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let u_profile = [
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 2.0),
            (2.0, 2.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ];
        // (x, y, z) ↦ (z, x, y): the profile's top, z = 1, is x' = 1.
        let u_ops = crate::test_support_fixtures::prism_ops(
            &mut body,
            &u_profile,
            (0.0, 1.0),
            |x, y, z| Point3::new(z, x, y),
            crate::test_support_fixtures::FaceGeometry::Certified,
            tol,
        );
        let face = u_ops.seed.face;
        crate::test_support_fixtures::describe_as_intersections(&mut body, tol);
        let mut keel_body = Body::<f64>::new();
        // (x, y, z) ↦ (y, z, x): the profile corner (1.5, 1) is the keel
        // at x' = 1, z' = 1.5, running along y' = z.
        crate::test_support_fixtures::prism_ops(
            &mut keel_body,
            &[(1.5, 1.0), (1.0, 0.0), (2.0, 0.0)],
            ys,
            |x, y, z| Point3::new(y, z, x),
            crate::test_support_fixtures::FaceGeometry::Certified,
            tol,
        );
        crate::test_support_fixtures::describe_as_intersections(&mut keel_body, tol);
        crate::instance::graft_disjoint(&mut body, &keel_body).unwrap();
        let normal = body.proven_face(face).expect_described().clone();
        assert!(
            matches!(normal, geom::Surface::Plane { frame, .. }
                if (frame.origin().x - 1.0).abs() < 1e-12 && frame.axis().x.abs() > 0.99),
            "the U face is the plane x = 1: {normal:?}"
        );
        let lo = vertex_at(&body, Point3::new(1.0, ys.0, 1.5));
        let hi = vertex_at(&body, Point3::new(1.0, ys.1, 1.5));
        let keel = edge_between(&body, lo, hi);
        (body, face, keel, [lo, hi])
    }

    /// The point keys of the vertices of `body` at `p`'s bits, and how
    /// many vertices sit there.
    fn keys_at(body: &Body<f64>, p: Point3<f64>) -> (BTreeSet<crate::geometry::PointKey>, usize) {
        let at: Vec<_> = body
            .vertices()
            .filter(|(_, v)| body.points[v.point].same_bits(p))
            .map(|(_, v)| v.point)
            .collect();
        (at.iter().copied().collect(), at.len())
    }

    /// **A division lands each crossing of the edge on the key of the
    /// vertex it joins.** The keel across the U's notch, divided against
    /// the U face: each of its two crossings is a vertex on the keel and
    /// one on the notch edge it crosses, at one point, on one point key
    /// (`crates/topo/README.md` tier 3′). Red where the keel's split
    /// mints a key of its own at the crossing's bits.
    #[test]
    fn a_division_lands_each_crossing_on_the_key_it_joins() {
        let (mut body, face, keel, mut records) = keel_across_a_notch();
        let division = divide(
            &mut body,
            (
                &mut records,
                &OpContacts::of_edges(ContactRecords::default()),
                &BTreeMap::new(),
            ),
            keel,
            &[face],
            band(),
            Tol::witness(),
        )
        .expect("the keel divides at the notch");
        assert_eq!(division.crossings.len(), 2, "one crossing per notch edge");
        for c in division.crossings {
            let p = body.points[body.vertices[c.on_edge].point];
            let (keys, vertices) = keys_at(&body, p);
            assert_eq!(
                vertices, 2,
                "the keel's and the notch edge's vertex at {p:?}"
            );
            assert_eq!(keys.len(), 1, "the two vertices at {p:?} on one point key");
        }
    }

    /// **An end resting inside a boundary edge divides it on the end's
    /// key.** The keel run from `y = 0` to `y = ½`: its lower end lies
    /// inside the U face's edge `y = 0`, by a vertex-on-edge record. The
    /// edge is divided there, and the new vertex sits on the end's point
    /// key. Red where the split mints a key of its own at the end's bits.
    #[test]
    fn an_end_resting_on_a_boundary_edge_divides_it_on_its_key() {
        let (mut body, face, _, [lo, _]) = keel_on_the_u((0.0, 0.5));
        let edge = edge_between(
            &body,
            vertex_at(&body, Point3::new(1.0, 0.0, 0.0)),
            vertex_at(&body, Point3::new(1.0, 0.0, 2.0)),
        );
        let mut records: ContactRecords = [Cited::new(
            Contact::new(&body, Cell::Vertex(lo), Cell::Edge(edge)).unwrap(),
            Cites::decided(0),
        )]
        .into_iter()
        .collect();
        rest_on_boundary(
            &mut body,
            &mut records,
            (lo, face),
            &BTreeSet::new(),
            |gap| BooleanError::EdgeInFace { edge, face, gap },
            band(),
            Tol::witness(),
        )
        .expect("the end rests on the edge");
        let (keys, vertices) = keys_at(&body, Point3::new(1.0, 0.0, 1.5));
        assert_eq!(vertices, 2, "the keel's end and the edge's new vertex");
        assert_eq!(
            keys,
            BTreeSet::from([body.vertices[lo].point]),
            "both on the end's key"
        );
    }

    /// **A crossing that is not read refuses, where no piece reads in the
    /// face, though only a crossing names the pair.** The keel from the
    /// notch's edge `y = 1` to `y = 5/2` lies in the U face past the
    /// notch, one end placed on the notch's edge and the other on nothing.
    /// It crosses the edge `y = 2` at `1/2` from both that edge's ends,
    /// which a band reaching past `1/2` does not place, so whether the
    /// face holds a piece of it is not read. Red on a reading that passes
    /// the crossing over (no rider). At the witness band the crossing is
    /// read, and the keel is a rider that [`divide`] divides.
    #[test]
    fn a_crossing_not_read_refuses_where_no_piece_reads_in() {
        let (body, face, keel, [lo, _]) = keel_on_the_u((1.0, 2.5));
        let [first, second] = [1.0, 2.0].map(|y| {
            edge_between(
                &body,
                vertex_at(&body, Point3::new(1.0, y, 1.0)),
                vertex_at(&body, Point3::new(1.0, y, 2.0)),
            )
        });
        let contacts = records(
            &body,
            &[
                (Cell::Vertex(lo), Cell::Edge(first)),
                (Cell::Edge(keel), Cell::Edge(second)),
            ],
        );
        let read = riders(&body, &contacts, band()).unwrap();
        assert!(
            matches!(
                &read[..],
                [(e, lies)] if *e == keel
                    && matches!(lies[..], [LiesIn { face: f, held }] if f == face && held.divides)
            ),
            "the crossing read, the keel is one rider, to divide"
        );
        let wide = Band::new(band().zero(), 0.55).unwrap();
        let got = riders(&body, &contacts, wide);
        assert!(
            matches!(got, Err(BooleanError::Escalated { .. })),
            "the keel's crossing is not read, got {:?}",
            got.map(|found| found.len())
        );
    }

    /// **A keel over the notch, whose only meeting with the face's
    /// boundary is its own recorded end, is no rider and no refusal.**
    /// The keel from the notch's edge `y = 1` to `y = 1.9` lies outside
    /// the U face along its whole length, and a vertex-on-edge record
    /// rests its end on the edge. An edge-edge record beside it, whose
    /// every meeting is that end, leaves no crossing unread. Red where
    /// such a record is taken for one ([`EdgeInFaceGap::EndOnBoundary`]).
    #[test]
    fn an_end_placed_by_its_record_misses_no_crossing() {
        let (body, _, keel, [lo, _]) = keel_on_the_u((1.0, 1.9));
        let first = edge_between(
            &body,
            vertex_at(&body, Point3::new(1.0, 1.0, 1.0)),
            vertex_at(&body, Point3::new(1.0, 1.0, 2.0)),
        );
        for cells in [
            vec![(Cell::Vertex(lo), Cell::Edge(first))],
            vec![
                (Cell::Vertex(lo), Cell::Edge(first)),
                (Cell::Edge(keel), Cell::Edge(first)),
            ],
        ] {
            let count = cells.len();
            let got = riders(&body, &records(&body, &cells), band());
            assert!(
                matches!(&got, Ok(found) if found.is_empty()),
                "a keel out of the face, by {count} records: {:?}",
                got.map(|found| found.len())
            );
        }
    }

    /// **A crossing that is not read refuses where a piece does read in the
    /// face, too.** The keel from `y = 1/2` to the notch's edge `y = 1`,
    /// both ends on the face, and an edge-edge record with that edge which
    /// no record of the end explains. [`cuts`] says that [`divide`] reads
    /// the record again and refuses, so the edge has to go to [`divide`].
    /// Red where [`holding`] answers that it is not divided.
    #[test]
    fn a_crossing_not_read_goes_to_the_division_where_a_piece_reads_in() {
        let (body, face, keel, [lo, hi]) = keel_on_the_u((0.5, 1.0));
        let first = edge_between(
            &body,
            vertex_at(&body, Point3::new(1.0, 1.0, 1.0)),
            vertex_at(&body, Point3::new(1.0, 1.0, 2.0)),
        );
        let contacts = records(
            &body,
            &[
                (Cell::Vertex(lo), Cell::Face(face)),
                (Cell::Vertex(hi), Cell::Face(face)),
                (Cell::Edge(keel), Cell::Edge(first)),
            ],
        );
        let got = riders(&body, &contacts, band());
        let undivided = got.as_ref().is_ok_and(|found| {
            found
                .iter()
                .flat_map(|(_, faces)| faces)
                .any(|lies| !lies.held.divides)
        });
        assert!(
            !undivided,
            "the keel is parted uncut, its record passed over"
        );
    }

    /// **A spline keel across a notch is a rider in the face it lies in
    /// along two pieces**, as its line is: its ends are on the U face, its
    /// midpoint over the notch, and records cross the notch's two edges. Red
    /// on a reading that asks the whole keel's midpoint alone (no rider: the
    /// midpoint is over the notch), and on one that leaves the spline unread
    /// (`CarrierUnread`).
    #[test]
    fn a_spline_keel_across_a_notch_is_a_rider_in_the_face() {
        let (mut body, face, keel, contacts) = keel_across_a_notch();
        rides_as_its_line(&mut body, &contacts, (keel, face));
    }

    /// The wall's edge along `z`, from `(0, 0, z)` to `(0, 1, z)`.
    fn wall_edge_at(body: &Body<f64>, z: f64) -> EdgeKey {
        edge_between(
            body,
            vertex_at(body, Point3::new(0.0, 0.0, z)),
            vertex_at(body, Point3::new(0.0, 1.0, z)),
        )
    }

    /// The keel of [`box_and_keel`] over `z`, the body made one solid as
    /// the op's output stage is (the parting's kills run across the two
    /// shells), parted with its ends placed by `ends` (given the keel's
    /// ends, the wall and the wall's edges along `z = 0` and `z = 1`):
    /// what the read-back reads each edge and face of the result as, the
    /// input being the body as it came in (`Operand::A`, every cell read
    /// as itself). Asserts the keel is the one edge parted, in the wall,
    /// and that every edge and face of the result reads back to a cell
    /// the body came in with; returns each edge's and face's reading, the
    /// wall and its two edges.
    #[allow(clippy::type_complexity)]
    fn part_the_keel(
        z: (f64, f64),
        ends: impl Fn([crate::VertexKey; 2], FaceKey, [EdgeKey; 2]) -> [(Cell, Cell); 2],
    ) -> (
        Vec<(EdgeKey, Cell)>,
        Vec<(FaceKey, Cell)>,
        FaceKey,
        [EdgeKey; 2],
    ) {
        let (mut body, wall, keel, ends_at) = box_and_keel(z);
        body.merge_all_solids().unwrap();
        let rims = [0.0, 1.0].map(|z| wall_edge_at(&body, z));
        let contacts = records(&body, &ends(ends_at, wall, rims));
        let edges: BTreeSet<EdgeKey> = body.edges().map(|(e, _)| e).collect();
        let faces: BTreeSet<FaceKey> = body.faces().map(|(f, _)| f).collect();
        let mut read_back = ReadBack::new(|c| Ok((crate::boolean::Operand::A, c)));
        let input = body.clone();
        let (parted, ..) = part_riders(
            &mut body,
            (&OpContacts::of_edges(contacts.clone()), &BTreeMap::new()),
            (&mut Vec::new(), &mut read_back),
            [Some(&input); 2],
            band(),
            Tol::witness(),
        )
        .expect("the keel parts the wall");
        assert!(
            matches!(parted[..], [ref p] if p.kept == keel && p.face == wall),
            "the keel is the one edge parted, in the wall"
        );
        let read = |c: Cell| read_back.input_end(c).map(|(_, cell)| cell).unwrap();
        let edge_reads: Vec<(EdgeKey, Cell)> = body
            .edges()
            .map(|(e, _)| (e, read(Cell::Edge(e))))
            .collect();
        let face_reads: Vec<(FaceKey, Cell)> = body
            .faces()
            .map(|(f, _)| (f, read(Cell::Face(f))))
            .collect();
        for &(e, r) in &edge_reads {
            assert!(
                matches!(r, Cell::Edge(r) if edges.contains(&r)),
                "{e:?} reads back to an edge the body came in with, not {r:?}"
            );
        }
        for &(f, r) in &face_reads {
            assert!(
                matches!(r, Cell::Face(r) if faces.contains(&r)),
                "{f:?} reads back to a face the body came in with, not {r:?}"
            );
        }
        (edge_reads, face_reads, wall, rims)
    }

    /// **A boundary edge's piece reads back as the edge.** The keel runs
    /// up the wall from `(0, ½, 0)`, inside the wall's bottom edge by a
    /// vertex-on-edge record, to `(0, ½, ½)`, on the wall by a
    /// vertex-on-face record: the parting divides the bottom edge where
    /// the keel's end rests on it ([`rest_on_boundary`]) and parts the
    /// keel in the wall, which it does not divide. Every edge and face of
    /// the result reads back to a cell the body came in with, the twin
    /// among them, and both of the bottom edge's pieces to the bottom
    /// edge. Red where the piece `rest_on_boundary` splits off, or the
    /// twin, is left out of the read-back.
    #[test]
    fn a_boundary_edges_piece_reads_back_as_the_edge() {
        let (edges, faces, wall, [bottom, _]) =
            part_the_keel((0.0, 0.5), |[lo, hi], wall, [bottom, _]| {
                [
                    (Cell::Vertex(lo), Cell::Edge(bottom)),
                    (Cell::Vertex(hi), Cell::Face(wall)),
                ]
            });
        let bottom = Cell::Edge(bottom);
        let pieces = edges.iter().filter(|&&(_, r)| r == bottom).count();
        assert_eq!(
            pieces, 2,
            "the bottom edge, divided where the keel's end rests on it, reads back from both pieces"
        );
        assert_eq!(
            faces
                .iter()
                .filter(|&&(_, r)| r == Cell::Face(wall))
                .count(),
            1,
            "the wall, parted and not divided, is one face"
        );
    }

    /// **A face the parting divides reads back from both pieces.** The
    /// keel runs up the wall from `(0, ½, 0)` to `(0, ½, 1)`, each end
    /// inside one of the wall's edges along `z = 0` and `z = 1` by a
    /// vertex-on-edge record: the parting divides both edges where the
    /// ends rest and divides the wall along the keel. Both of the wall's
    /// pieces read back as the wall, and every other edge and face to a
    /// cell the body came in with. Red where the divided face is left out
    /// of the read-back.
    #[test]
    fn a_face_the_parting_divides_reads_back_from_both_pieces() {
        let (edges, faces, wall, rims) = part_the_keel((0.0, 1.0), |[lo, hi], _, [bottom, top]| {
            [
                (Cell::Vertex(lo), Cell::Edge(bottom)),
                (Cell::Vertex(hi), Cell::Edge(top)),
            ]
        });
        assert_eq!(
            faces
                .iter()
                .filter(|&&(_, r)| r == Cell::Face(wall))
                .count(),
            2,
            "the wall, divided along the keel, reads back from both pieces"
        );
        for (z, rim) in [0.0, 1.0].into_iter().zip(rims) {
            let edge = Cell::Edge(rim);
            assert_eq!(
                edges.iter().filter(|&&(_, r)| r == edge).count(),
                2,
                "the wall's edge at z = {z}, divided where an end rests, reads back from both pieces"
            );
        }
    }

    /// A C0 quadratic B-spline whose `x` vanishes at the nine parameters
    /// `k / 8` and bows ±0.05 off `x = 0` between each pair.
    fn wiggle() -> geom::Curve3<f64> {
        let mut knots = vec![0.0; 3];
        for k in 1..8 {
            let t = f64::from(k) / 8.0;
            knots.extend([t, t]);
        }
        knots.extend([1.0; 3]);
        let ctrl: Vec<Point3<f64>> = (0..17)
            .map(|i| {
                let z = 0.25 + 0.5 * f64::from(i) / 16.0;
                let x = if i % 2 == 0 {
                    0.0
                } else if (i / 2) % 2 == 0 {
                    0.1
                } else {
                    -0.1
                };
                Point3::new(x, 0.5, z)
            })
            .collect();
        nurbs(knots, 2, ctrl)
    }

    /// **A spline reads off a plane only where the composite door reads
    /// every piece of its span clear of the plane or crossing it, and on it
    /// only where the plane holds all of the span within the zero.** On: one
    /// lying in the plane, one weaving across it at a tenth of `ε` either
    /// side, one 0.99 zeros off it, and the half that lies in it of one that
    /// leaves it. Unread: one 1.5 zeros off it; one lying in
    /// it over half its span and leaving it over the other (a spline can
    /// lie on a surface along part of its length, so a point of it off
    /// says nothing of the rest); one creased on it at nine equispaced points
    /// and bowing ±0.05 off between. Off: one standing beyond the band
    /// on one side; one bowed off between its two ends on it, which the
    /// door reads meeting the plane at its ends alone; one tangent to it at an
    /// end, alone or as the rest of one that lies in it, as a tangent circle is
    /// off. Red on any sampled
    /// refutation (the half-span one reads off at a sample), on any
    /// sampled "on", and on a reading that leaves a spline meeting the
    /// plane at isolated points unread.
    #[test]
    fn a_spline_reads_on_a_plane_that_holds_it_and_off_one_no_part_of_it_lies_in() {
        let plane = wall_plane();
        let (lo, hi) = (Point3::new(0.0, 0.5, 0.25), Point3::new(0.0, 0.5, 0.75));
        let half = nurbs(
            vec![0.0, 0.0, 0.5, 1.0, 1.0],
            1,
            vec![lo, Point3::new(0.0, 0.5, 0.5), Point3::new(0.2, 0.5, 0.75)],
        );
        // In the plane over `[0, ½]` and leaving it, smoothly, past `½`.
        let smooth_half = nurbs(
            vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
            2,
            vec![
                Point3::new(0.0, 0.5, 0.2),
                Point3::new(0.0, 0.5, 0.35),
                Point3::new(0.0, 0.5, 0.65),
                Point3::new(0.3, 0.5, 0.8),
            ],
        );
        let tangent = nurbs(
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
            vec![
                Point3::new(0.0, 0.5, 0.2),
                Point3::new(0.0, 0.5, 0.5),
                Point3::new(0.3, 0.5, 0.8),
            ],
        );
        let amp = 0.1 * Tol::witness().eps();
        let mut knots = vec![0.0; 3];
        knots.extend((1..8).map(|k| f64::from(k) / 8.0));
        knots.extend([1.0; 3]);
        let weave = nurbs(
            knots,
            2,
            (0..10)
                .map(|i| {
                    let x = if i % 2 == 0 { amp } else { -amp };
                    Point3::new(x, 0.5, 0.25 + 0.5 * f64::from(i) / 9.0)
                })
                .collect(),
        );
        let w = wiggle();
        assert!(w.eval(1.0 / 16.0).x.abs() > 0.04, "the wiggle bows off");
        let beside = |zeros: f64| {
            let x = zeros * band().zero();
            straight(Point3::new(x, lo.y, lo.z), Point3::new(x, hi.y, hi.z))
        };
        for (what, carrier, span) in [
            ("in the plane", straight(lo, hi), (0.0, 1.0)),
            ("read backwards", straight(lo, hi), (1.0, 0.0)),
            ("weaving across it within the zero", weave, (0.0, 1.0)),
            ("0.99 zeros off it", beside(0.99), (0.0, 1.0)),
            ("its half in the plane", smooth_half.clone(), (0.0, 0.5)),
        ] {
            let read = conic_or_line_on(&carrier, span, &plane, band());
            assert!(
                matches!(read, Ok(Placed::On(_))),
                "{what}: on, got {read:?}"
            );
        }
        for (what, carrier, span) in [
            ("one and a half zeros off it", beside(1.5), (0.0, 1.0)),
            ("in the plane over half its span", half, (0.0, 1.0)),
            (
                "in the plane over its first half",
                smooth_half.clone(),
                (0.0, 1.0),
            ),
            ("creased on it at nine points", w, (0.0, 1.0)),
        ] {
            let read = conic_or_line_on(&carrier, span, &plane, band());
            assert!(
                matches!(read, Ok(Placed::Unread(EdgeInFaceGap::CarrierUnread))),
                "{what}: unread, got {read:?}"
            );
        }
        let clear = straight(Point3::new(0.1, 0.5, 0.25), Point3::new(0.2, 0.5, 0.75));
        let bowed = nurbs(
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
            vec![lo, Point3::new(0.1, 0.5, 0.5), hi],
        );
        for (what, carrier, span) in [
            ("beyond the band on one side", clear, (0.0, 1.0)),
            ("bowed off between its ends on it", bowed, (0.0, 1.0)),
            (
                "read from where it leaves the plane",
                smooth_half,
                (0.5, 1.0),
            ),
            ("tangent to it at an end", tangent, (0.0, 1.0)),
        ] {
            assert_eq!(
                conic_or_line_on(&carrier, span, &plane, band()).unwrap(),
                Placed::Off,
                "{what} reads off"
            );
        }
    }

    /// **A carrier reads off a spline face where the chart's arm meets it
    /// at isolated transverse points only, and stays unread where it lies
    /// on it or touches it.** The flat chart `x = u, y = v` at `z = 0`
    /// over the unit square, its one plane read as a spline, and a
    /// biquadratic bump over the same square, its middle control point
    /// raised to `z = 0.2`. Off: a line through the flat chart; a straight
    /// spline ending on it; a half circle standing on it with both ends on
    /// it, as a cap's arc stands on a wall it ends on. Unread: a line and
    /// a circle lying in the flat chart; a line along its rim; a line
    /// parallel to it a tenth of `ε` above; a circle touching it mid-span;
    /// the bump's own iso-curve `v = ½`. Red on a reading that leaves
    /// every carrier on a spline face unread, or that reads one lying in
    /// or touching the chart off.
    #[test]
    fn a_carrier_reads_off_a_spline_face_only_where_its_chart_meets_it_at_points() {
        use core::f64::consts::PI;
        use geom_core::spline::KnotVector;
        let lin = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let chart = geom::NurbsSurface::new(
            lin(),
            lin(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap();
        let sheet = geom::Surface::Nurbs(std::sync::Arc::new(chart));
        let quad = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let bump = geom::Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(
                quad(),
                quad(),
                (0..3)
                    .flat_map(|i| {
                        (0..3).map(move |j| {
                            let z = if i == 1 && j == 1 { 0.2 } else { 0.0 };
                            Point3::new(f64::from(i) * 0.5, f64::from(j) * 0.5, z)
                        })
                    })
                    .collect(),
                vec![1.0; 9],
            )
            .unwrap(),
        ));
        // The bump at `v = ½` is `z = 0.1 · 2u(1 − u)`: control heights
        // 0, 0.1, 0.
        let iso = nurbs(
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
            vec![
                Point3::new(0.0, 0.5, 0.0),
                Point3::new(0.5, 0.5, 0.1),
                Point3::new(1.0, 0.5, 0.0),
            ],
        );
        let above = 0.1 * Tol::witness().eps();
        let circle = |axis: Vec3<f64>, u_ref: Vec3<f64>| {
            geom::Curve3::circle(
                Point3::new(0.5, 0.5, 0.0),
                axis,
                geom_core::Size::fixture(0.3),
                u_ref,
            )
        };
        let touching = geom::Curve3::circle(
            Point3::new(0.5, 0.5, 0.3),
            Vec3::unit_x(),
            geom_core::Size::fixture(0.3),
            Vec3::unit_y(),
        );
        const UNREAD: Placed = Placed::Unread(EdgeInFaceGap::SplineFace);
        for (what, carrier, surface, span, place) in [
            (
                "a line through it",
                geom::Curve3::line(Point3::new(0.4, 0.5, -0.5), geom_core::UnitVec3::exact_z()),
                &sheet,
                (0.0, 1.0),
                Placed::Off,
            ),
            (
                "a straight spline ending on it",
                straight(Point3::new(0.3, 0.3, 0.0), Point3::new(0.4, 0.3, 0.5)),
                &sheet,
                (0.0, 1.0),
                Placed::Off,
            ),
            (
                "a half circle standing on it",
                circle(Vec3::unit_x(), Vec3::unit_y()),
                &sheet,
                (0.0, PI),
                Placed::Off,
            ),
            (
                "a line lying in it",
                geom::Curve3::line(Point3::new(0.2, 0.3, 0.0), geom_core::UnitVec3::exact_x()),
                &sheet,
                (0.0, 0.6),
                UNREAD,
            ),
            (
                "a circle lying in it",
                circle(Vec3::unit_z(), Vec3::unit_x()),
                &sheet,
                (0.0, PI),
                UNREAD,
            ),
            (
                "a line along its rim",
                geom::Curve3::line(Point3::new(0.2, 0.0, 0.0), geom_core::UnitVec3::exact_x()),
                &sheet,
                (0.0, 0.6),
                Placed::EndOnly,
            ),
            (
                "a line parallel to it within the band",
                geom::Curve3::line(Point3::new(0.2, 0.3, above), geom_core::UnitVec3::exact_x()),
                &sheet,
                (0.0, 0.6),
                UNREAD,
            ),
            (
                "a circle touching it mid-span",
                touching,
                &sheet,
                (PI, 2.0 * PI),
                UNREAD,
            ),
            ("the bump's own iso-curve", iso, &bump, (0.0, 1.0), UNREAD),
        ] {
            let read = conic_or_line_on(&carrier, span, surface, band());
            assert_eq!(read.unwrap(), place, "{what}");
        }
    }
}

/// **A chart that meets a carrier along one of its ends alone**
/// ([`chart_beside`]).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod beside_rows {
    use super::*;
    use geom_core::spline::KnotVector;
    use geom_core::{Size, Tol, UnitVec3, Vec3};

    /// A wall over `y` in (−1, 1) at the control points `(x, z)`, a row
    /// each, a Bézier arc along `u`.
    fn wall(profile: &[(f64, f64)]) -> geom::NurbsSurface<f64> {
        let degree = profile.len() - 1;
        let mut along = vec![0.0; degree + 1];
        along.extend(vec![1.0; degree + 1]);
        geom::NurbsSurface::new(
            KnotVector::clamped(along, degree).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            profile
                .iter()
                .flat_map(|&(x, z)| [-1.0, 1.0].map(|y| Point3::new(x, y, z)))
                .collect(),
            vec![1.0; 2 * profile.len()],
        )
        .unwrap()
    }

    fn beside(carrier: &geom::Curve3<f64>, chart: &geom::NurbsSurface<f64>) -> bool {
        chart_beside(carrier, chart, Band::linear(Tol::witness()).unwrap())
    }

    /// The line along `y` through `(x, z)`.
    fn across(x: f64, z: f64) -> geom::Curve3<f64> {
        geom::Curve3::line(Point3::new(x, 0.0, z), UnitVec3::exact_y())
    }

    /// **The line along either end of a wall is beside it**, however the
    /// wall bows, a wall that flares and narrows again included, whose rows
    /// leave the end to more than a quarter turn; and so is the line down
    /// a side that is straight.
    #[test]
    fn a_line_along_an_end_is_beside_the_chart() {
        for profile in [
            vec![(1.0, 0.0), (1.8, 1.0), (1.0, 2.0)],
            vec![(1.0, 0.0), (0.2, 1.0), (1.0, 2.0)],
            vec![(1.0, 0.0), (9.0, 0.5), (9.0, 1.0), (9.0, 1.5), (-4.0, 2.0)],
        ] {
            let chart = wall(&profile);
            let (first, last) = (profile[0], profile[profile.len() - 1]);
            assert!(beside(&across(first.0, first.1), &chart), "{profile:?}");
            assert!(beside(&across(last.0, last.1), &chart), "{profile:?}");
        }
        let straight = wall(&[(1.0, 0.0), (2.0, 1.0)]);
        let dir = Vec3::new(1.0, 0.0, 1.0);
        let side = |y| {
            let foot = Point3::new(1.0, y, 0.0);
            geom::Curve3::Line(geom::Line::chord(foot, foot + dir).0)
        };
        assert!(beside(&side(1.0), &straight));
        assert!(!beside(&side(0.5), &straight));
    }

    /// **A line that the chart holds inside it is not beside it**, nor is
    /// one along an end that the chart comes back to: a chart closed there,
    /// one folded back across it, and one that returns to its plane.
    #[test]
    fn a_line_inside_the_chart_is_not_beside_it() {
        let bowed = wall(&[(1.0, 0.0), (1.8, 1.0), (1.0, 2.0)]);
        for u in [0.1, 0.5, 0.9] {
            let p = bowed.eval(u, 0.5);
            assert!(!beside(&across(p.x, p.z), &bowed), "u = {u}");
        }
        let closed = wall(&[(1.0, 0.0), (2.0, 0.0), (1.5, 2.0), (1.0, 0.0)]);
        assert!(!beside(&across(1.0, 0.0), &closed));
        let folded = wall(&[(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0), (1.0, -1.0)]);
        assert!(!beside(&across(1.0, 0.0), &folded));
        let seam = geom::test_support::walls::closed_wall();
        let ruling = geom::Curve3::line(Point3::new(1.0, 0.0, 0.0), UnitVec3::exact_z());
        assert!(!beside(&ruling, &seam));
    }

    /// **A line is beside a wall whose rows cross it**, a flared and twisted
    /// one, where single corners leave the line farther round than their
    /// rows' middles do; and beside a long low wall on any turn.
    #[test]
    fn a_line_along_an_end_is_beside_a_twisted_chart_and_a_long_one() {
        let bezier = |rows: &[[Point3<f64>; 2]]| {
            let clamped = |degree: usize| {
                let knots = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
                KnotVector::clamped(knots, degree).unwrap()
            };
            let net = rows.concat();
            let weights = vec![1.0; net.len()];
            geom::NurbsSurface::new(clamped(rows.len() - 1), clamped(1), net, weights).unwrap()
        };
        let turned = |half: f64, turn: f64, z: f64| {
            let (s, c) = turn.to_radians().sin_cos();
            [-half, half].map(|y| Point3::new(half * c - y * s, half * s + y * c, z))
        };
        let twisted = bezier(&[
            turned(1.0, 0.0, 0.0),
            turned(2.0, 22.0, 0.5),
            turned(3.0, 45.0, 1.0),
        ]);
        assert!(beside(&across(1.0, 0.0), &twisted));

        for k in 0..64 {
            let (s, c) = (0.1 * f64::from(k)).sin_cos();
            let along = Vec3::new(c, s, 0.3).normalize();
            let up = along.cross(Vec3::new(-s, c, 0.7)).normalize();
            let at = |t: f64, h: f64| Point3::origin() + along * t + up * h;
            let low = 1e7 * Tol::witness().eps();
            let long = bezier(&[[at(0.0, 0.0), at(1e3, 0.0)], [at(0.0, low), at(1e3, low)]]);
            let foot = geom::Curve3::Line(geom::Line::chord(at(0.0, 0.0), at(1e3, 0.0)).0);
            assert!(beside(&foot, &long), "turn {k}");
        }
    }

    /// **A plane that parts a chart from a line along its corner is found
    /// wherever one is**, by a sweep of the planes that hold the line: over
    /// scattered nets, and with the end flat in the plane and the line
    /// crossing it.
    #[test]
    fn the_plane_is_found_wherever_a_sweep_finds_one() {
        let clamped = |degree: usize| {
            let knots = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
            KnotVector::clamped(knots, degree).unwrap()
        };
        let chart = |net: Vec<Point3<f64>>| {
            let weights = vec![1.0; net.len()];
            geom::NurbsSurface::new(clamped(2), clamped(1), net, weights).unwrap()
        };
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut random = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            f64::from(u32::try_from(state >> 32).unwrap()) / f64::from(u32::MAX) - 0.5
        };
        let foot = across(0.0, 0.0);
        let far = 100.0 * Tol::witness().eps();
        let (mut found, mut tried) = (0, 0);
        while found < 300 {
            tried += 1;
            assert!(tried < 20_000, "the nets give {found} planes");
            // The line runs along `y` through the end's first corner.
            let mut net = vec![Point3::origin()];
            net.extend((0..5).map(|_| Point3::new(random(), random(), random())));
            let exists = (0..720).any(|k| {
                let (s, c) = (f64::from(k) * std::f64::consts::PI / 360.0).sin_cos();
                net[1..].iter().all(|p| p.x * c + p.z * s > far)
            });
            if exists {
                found += 1;
                assert!(beside(&foot, &chart(net)), "net {tried}");
            }
        }
        let crossed = [
            (-1.0, 0.0),
            (1.0, 0.0),
            (0.3, 1.0),
            (-0.4, 1.0),
            (2.0, 2.0),
            (0.0, 3.0),
        ];
        // Its outermost ways are half a turn apart, so the plane is square
        // to them, on whichever side the chart stands.
        for side in [1.0, -1.0] {
            let net = crossed.map(|(x, z)| Point3::new(x, x, side * z)).to_vec();
            assert!(beside(&foot, &chart(net)), "side {side}");
        }
    }

    /// **Nothing is beside on a reading in the band**: a row off the end
    /// that leaves the plane by less than the band refuses, and so does an
    /// end past the plane by more than its zero. An end that leaves the
    /// plane to the chart's own side is no hindrance.
    #[test]
    fn a_reading_in_the_band_is_not_beside() {
        let eps = Tol::witness().eps();
        let foot = geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            Size::fixture(1.0),
            Vec3::unit_x(),
        );
        for (end, next, want) in [
            (0.0, 20.0, true),
            (0.0, 5.0, false),
            (-0.5, 20.0, true),
            (-5.0, 20.0, false),
            (1e3, 2e3, true),
        ] {
            let chart = wall(&[(1.0, end * eps), (2.0, next * eps), (3.0, 1.0)]);
            assert_eq!(beside(&foot, &chart), want, "{end} and {next}");
        }
    }

    /// The spline of one span whose control points stand at `net`.
    fn arc(net: &[Point3<f64>]) -> geom::Curve3<f64> {
        let degree = net.len() - 1;
        let knots = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
        let knots = KnotVector::clamped(knots, degree).unwrap();
        let weights = vec![1.0; net.len()];
        geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, net.to_vec(), weights).unwrap(),
        ))
    }

    /// A wall with a side in the plane `x = 1`: a rung a point of `side`
    /// from it to `reach` past it, a Bézier arc along `u`.
    fn beside_it(side: &[Point3<f64>], reach: &[f64]) -> geom::NurbsSurface<f64> {
        let degree = side.len() - 1;
        let knots = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
        geom::NurbsSurface::new(
            KnotVector::clamped(knots, degree).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            side.iter()
                .zip(reach)
                .flat_map(|(&p, &by)| [p, p + Vec3::unit_x() * by])
                .collect(),
            vec![1.0; 2 * side.len()],
        )
        .unwrap()
    }

    /// **A spline along a chart's end is beside it where a plane holds the
    /// spline**: a straight one, by the pencil about it, and one that bows
    /// in a plane, by that plane. One that no plane holds is not read, nor
    /// one whose ends meet.
    #[test]
    fn a_spline_along_an_end_is_beside_the_chart_where_a_plane_holds_it() {
        let at = |x, y, z| Point3::new(x, y, z);
        let straight = [at(1.0, 0.0, 0.0), at(1.0, 0.0, 1.0), at(1.0, 0.0, 2.0)];
        let bowed = [at(1.0, 0.0, 0.0), at(1.0, 0.8, 1.0), at(1.0, 0.0, 2.0)];
        for side in [&straight, &bowed] {
            for reach in [[1.0, 2.0, 1.0], [-1.0, -0.1, -2.0]] {
                assert!(beside(&arc(side), &beside_it(side, &reach)), "{reach:?}");
            }
            // One rung to the other side.
            let reach = [1.0, -1.0, 1.0];
            assert!(!beside(&arc(side), &beside_it(side, &reach)));
        }
        // The spline down the middle of the wall lies inside it.
        let middle = bowed.map(|p| p + Vec3::unit_x() * 0.5);
        assert!(!beside(&arc(&middle), &beside_it(&bowed, &[1.0; 3])));

        let twisted = [
            at(1.0, 0.0, 0.0),
            at(1.0, 0.8, 1.0),
            at(1.3, 0.0, 2.0),
            at(1.0, 0.3, 3.0),
        ];
        assert!(!beside(&arc(&twisted), &beside_it(&twisted, &[1.0; 4])));
        // Ends that meet, or are apart by less than the band, give no chord
        // to try a plane through, though the plane `x = 1` holds the spline.
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        for (zeros, want) in [(0.0, false), (0.5, false), (5.0, false), (1e3, true)] {
            let side = [
                at(1.0, 0.0, 0.0),
                at(1.0, 0.8, 1.0),
                at(1.0, zeros * zero, 0.0),
            ];
            assert_eq!(
                beside(&arc(&side), &beside_it(&side, &[1.0; 3])),
                want,
                "its ends {zeros} zeros apart"
            );
        }
    }

    /// **A spline's plane is read to the band**: a control point half a zero
    /// off it is held and one and a half off is not. So is its chord: a
    /// middle point half a zero off it leaves the spline to the pencil, and
    /// one in the band leaves no plane to try, though the plane `x = 1`
    /// holds the spline.
    #[test]
    fn a_spline_a_little_off_its_plane_or_its_chord_is_read_to_the_band() {
        let band = Band::linear(Tol::witness()).unwrap();
        let zero = band.zero();
        let bowed = |off: f64| {
            [
                (0.0, 0.0, 0.0),
                (0.0, 0.8, 1.0),
                (off, 0.3, 2.0),
                (0.0, 0.0, 3.0),
            ]
            .map(|(x, y, z)| Point3::new(1.0 + x, y, z))
        };
        for (zeros, want) in [(0.5, true), (-0.5, true), (1.5, false), (-1.5, false)] {
            let side = bowed(zeros * zero);
            assert_eq!(
                beside(&arc(&side), &beside_it(&bowed(0.0), &[1.0; 4])),
                want,
                "{zeros} zeros off its plane"
            );
        }
        for (zeros, want) in [(0.5, true), (1.5, false), (5.0, false), (1e3, true)] {
            let side =
                [(0.0, 0.0), (zeros * zero, 1.0), (0.0, 2.0)].map(|(y, z)| Point3::new(1.0, y, z));
            assert_eq!(
                beside(&arc(&side), &beside_it(&side, &[1.0; 3])),
                want,
                "{zeros} zeros off its chord"
            );
        }
    }

    /// **What a chart's end falls short of the plane, and what the carrier
    /// leaves it by, come off the height of the next row**, which one
    /// control point on the other side brings to nothing.
    #[test]
    fn the_next_row_is_read_past_what_the_end_and_the_carrier_are_off() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (zero, past) = (band.zero(), band.escalate());
        let side = |off: f64| {
            [
                (0.0, 0.0, 0.0),
                (0.0, 0.8, 1.0),
                (off, 0.3, 2.0),
                (0.0, 0.0, 3.0),
            ]
            .map(|(x, y, z)| Point3::new(1.0 + x, y, z))
        };
        let near = past + 0.6 * zero;
        let chart = |end: f64, least: f64| {
            // The third rung ends at `least` past the plane, wherever it starts.
            beside_it(&side(end), &[1.0, 1.0, least - end, 1.0])
        };
        for (carrier, end, least, want) in [
            (0.0, 0.0, near, true),
            (0.0, -0.5 * zero, near, true),
            (0.0, -0.9 * zero, near, false),
            (0.5 * zero, 0.0, near, true),
            (0.9 * zero, 0.0, near, false),
            (0.5 * zero, -0.5 * zero, near, false),
            (0.0, 0.0, -1.5 * zero, false),
        ] {
            assert_eq!(
                beside(&arc(&side(carrier)), &chart(end, least)),
                want,
                "the carrier {carrier:e} and the end {end:e} off, the next row at {least:e}"
            );
        }
    }

    /// **A circle in the plane that a wall stands on is beside the wall**,
    /// a closed one's rim included, and one in a plane across it is not.
    #[test]
    fn a_circle_in_the_end_plane_is_beside_the_chart() {
        let round = geom::test_support::walls::closed_wall();
        let ring = |z, axis| {
            geom::Curve3::circle(
                Point3::new(0.0, 0.0, z),
                axis,
                Size::fixture(1.0),
                Vec3::unit_x(),
            )
        };
        for axis in [Vec3::unit_z(), -Vec3::unit_z()] {
            assert!(beside(&ring(0.0, axis), &round));
            assert!(beside(&ring(1.0, axis), &round));
            assert!(!beside(&ring(0.5, axis), &round));
        }
        let oval = |z| {
            geom::Curve3::ellipse(
                Point3::new(0.0, 0.0, z),
                Vec3::unit_z(),
                Size::fixture(2.0),
                Size::fixture(0.5),
                Vec3::unit_x(),
            )
            .unwrap()
        };
        assert!(beside(&oval(0.0), &round));
        assert!(!beside(&oval(0.5), &round));
        // An arc along `y` on the wall's foot, in the plane `z = 0`, which a
        // wall that ends on it again comes back to, far from the arc.
        let foot = ring(0.0, Vec3::unit_z());
        assert!(beside(&foot, &wall(&[(1.0, 0.0), (2.0, 1.0), (3.0, 1.0)])));
        assert!(!beside(&foot, &wall(&[(1.0, 0.0), (2.0, 1.0), (3.0, 0.0)])));
    }
}

/// **A spiric reads off a sphere, a cylinder or a cone by degree, and a
/// ring torus by identity** ([`spiric_on_curved`]), only in the two-oval
/// regime and only where a point of its span reads off. On its own torus,
/// or on a spindle sheet, it stays unread. **A conic against a torus is
/// read by the same identity certificate** ([`geom_brep::variety::Variety`]).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod curved_carrier_rows {
    use super::{EdgeInFaceGap, Placed, conic_or_line_on};
    use geom_core::{Band, Margin, Point3, Sign, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    const UNREAD: Placed = Placed::Unread(EdgeInFaceGap::CarrierUnread);

    /// **Which side of a closed conic its disc is on reads no cover**: no
    /// lever, so none that a box and its members may read at two lengths.
    #[test]
    fn a_closed_conics_disc_reads_no_cover() {
        let (body, face) =
            crate::test_support_fixtures::seamless_cone_band(1.0, 2.0, Tol::witness());
        let ring = body.get_face(face).unwrap().rings[0];
        let (covers, disc) =
            crate::cover::face_covers_during(|| super::disc_loop(&body, face, ring, band()));
        assert_eq!(
            (covers, disc.unwrap()),
            (0, false),
            "the band is the ring's"
        );
    }

    /// The spindle sheet of datums `(R, r)` (`R < r`) on `frame`: the
    /// circle a non-ring torus would revolve, its own kind.
    fn sheet(frame: geom::Frame<f64>, major_radius: f64, minor_radius: f64) -> geom::Surface<f64> {
        geom::Surface::Spindle {
            frame,
            sheet: geom::SpindleSheet::fixture(
                major_radius,
                minor_radius,
                geom_core::Tol::witness(),
            ),
        }
    }

    /// The spiric about the `z` axis, `R = 2`, `r = 1`, in the plane
    /// `x = d`.
    fn spiric(offset: f64) -> geom::Curve3<f64> {
        geom::Curve3::Spiric {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
            offset,
        }
    }

    /// A rod's wall of radius `0.5` about the `z` axis, its origin stored
    /// `far` down the axis, and a circle in a plane tipped `tip` about `x`
    /// through `centre`: the far-stored rod of
    /// `crates/sweep/tests/parallel_cylinder_join.rs`
    /// (`a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings`).
    fn far_wall_and_rim(
        far: f64,
        centre: Point3<f64>,
        radius: f64,
        tip: f64,
    ) -> (geom::Surface<f64>, geom::Curve3<f64>) {
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, -far), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        let axis = Vec3::new(0.0, -tip.sin(), tip.cos());
        let rim = geom::Curve3::Circle(geom::Circle::new(
            geom::Frame::new(centre, axis, Vec3::unit_x()),
            geom_core::Size::fixture(radius),
        ));
        (wall, rim)
    }

    /// Whether the pose refuses `rim` on `wall` by its noise meter: the arm
    /// [`super::off_by_a_point`] reads.
    fn meter_refused(rim: &geom::Curve3<f64>, wall: &geom::Surface<f64>) -> bool {
        let span = geom_brep::curve_pair::Span::new(rim, (0.0, core::f64::consts::TAU));
        matches!(
            geom_brep::curve_face::pose(&span, wall, band()).map_err(|u| u.why),
            Err(geom_brep::curve_face::PoseRefusal::Meter {
                rung: geom_brep::curve_face::PoseRung::Noise,
                ..
            })
        )
    }

    /// How far down its axis the wall's origin is stored for its meter to
    /// refuse a rim at this run's band: `1 km` at ε = 1e-9, scaled with the
    /// band's zero, whose square the stored offset's rounding meets.
    fn far() -> f64 {
        1e3 * (band().zero() / 1e-9).sqrt()
    }

    /// **A rim crossing a far-stored wall is answered by the pose, and reads
    /// off**: the cut rod's rim, radius `0.2` about `(0.5, 0)`, crosses the
    /// wall at `θ = ±acos(−0.2)` (the tip moves them by its square). The
    /// pose reads the wall's form along the rim from the rim's own stored
    /// point, each coefficient bounded by its own operations, and the far
    /// stored origin projects off the wall's exact axis without rounding,
    /// so its noise meter does not refuse: the door certifies both
    /// crossings within the band of the closed form, and `slit` reads the
    /// rim off. A far-stored wall whose meter does refuse is the witness
    /// [`super::off_by_a_point`] is owed
    /// (`work/curve/off-by-a-points-meter-arm-has-no-witness-since-the-polynomials-bounds.md`).
    #[test]
    fn a_rim_crossing_a_far_stored_wall_is_answered_and_reads_off() {
        let tip = 0.2 * band().zero();
        let (wall, rim) = far_wall_and_rim(far(), Point3::new(0.5, 0.0, 0.3), 0.2, tip);
        assert!(
            !meter_refused(&rim, &wall),
            "the pose answers past its meter at {:e} m",
            far()
        );
        let span =
            geom_brep::curve_pair::Span::new(&rim, (-core::f64::consts::PI, core::f64::consts::PI));
        let met = geom_brep::curve_face::cross(&span, &wall, band())
            .unwrap_or_else(|e| panic!("the door answers, got {e:?}"));
        let truth = (-0.2_f64).acos();
        let mut roots: Vec<f64> = met
            .meetings
            .iter()
            .map(|m| match m.place {
                geom_brep::curve_face::Place::Solved { t, .. } => t,
                geom_brep::curve_face::Place::Proposed(p) => p.candidate(),
            })
            .collect();
        roots.sort_by(f64::total_cmp);
        assert_eq!(roots.len(), 2, "{roots:?}");
        for (got, want) in roots.iter().zip([-truth, truth]) {
            assert!(
                (got - want).abs() * 0.2 <= band().zero(),
                "a crossing {got} against the closed form {want}"
            );
        }
        let read = conic_or_line_on(&rim, (0.0, core::f64::consts::TAU), &wall, band()).unwrap();
        assert!(matches!(read, Placed::Off), "{read:?}");
    }

    /// The wall's own circle on a wall stored `far` down its axis, read by
    /// the pose, by `slit`, and by [`super::off_by_a_point`]: `Lies` and on
    /// where it is `inside` the reach, the reach door's `PastReach` and unread
    /// where it is not; never on by a point.
    fn assert_own_rim_reads(far: f64, inside: bool) {
        let tip = 0.2 * band().zero();
        let (wall, rim) = far_wall_and_rim(far, Point3::new(0.0, 0.0, 0.3), 0.5, tip);
        let span = geom_brep::curve_pair::Span::new(&rim, (0.0, core::f64::consts::TAU));
        let pose = geom_brep::curve_face::pose(&span, &wall, band()).map_err(|u| u.why);
        let read = conic_or_line_on(&rim, (0.0, core::f64::consts::TAU), &wall, band()).unwrap();
        if inside {
            assert!(
                matches!(pose, Ok(geom_brep::curve_face::Pose::Lies(_))),
                "the reader reads the wall's own circle on it at {far:e} m: {pose:?}"
            );
            assert!(matches!(read, Placed::On(_)), "{read:?}");
        } else {
            assert!(
                matches!(
                    pose,
                    Err(geom_brep::curve_face::PoseRefusal::KernelLimit(
                        geom_brep::AnalyticRung3Refusal::PastReach { .. }
                    ))
                ),
                "the reach door refuses the wall's own circle at {far:e} m: {pose:?}"
            );
            assert!(matches!(read, UNREAD), "{read:?}");
        }
        let off = super::off_by_a_point(
            &rim,
            (0.0, core::f64::consts::TAU),
            &wall,
            geom_brep::curve_face::PoseRung::Noise,
            band(),
        );
        assert!(matches!(off, UNREAD), "{off:?}");
    }

    /// **A far wall's own rim reads on inside the reach and is refused past
    /// it; the point reading never reads it on**: the wall's own circle at
    /// `z = 0.3`, the wall stored down its axis. Inside the reach the
    /// within-band reader reads the rim within the band past the pose's
    /// meter, so the pose answers `Lies` and `slit` reads it on. Past it the
    /// reach door (`curve_face::pose::within_reach`) refuses at its kernel
    /// limit, `PastReach`, and `slit` leaves the rim unread, though a larger
    /// ε admits a wall stored there
    /// (`work/curve/the-reach-doors-read-the-session-box-until-the-rounding-reach-is-handed-down.md`).
    /// [`super::off_by_a_point`], asked directly, answers off only, never
    /// on, so it leaves the rim unread either way.
    ///
    /// The wall is stored at [`far`] (inside the reach at the default ε,
    /// past it at 1e-6), and `0.1 m` to each side of the reach. The circle is
    /// `0.3 m` farther from the wall's stored point than the wall is stored
    /// down its axis; its radius of `0.5 m` adds under `40 µm` out there.
    #[test]
    fn a_far_walls_own_rim_reads_on_inside_the_reach_and_is_refused_past_it() {
        let reach = geom_core::tolerance::SESSION_BOX_DIAGONAL;
        assert_own_rim_reads(reach - 0.4, true);
        assert_own_rim_reads(reach - 0.2, false);
        assert_own_rim_reads(far(), far() < reach - 1.0);
    }

    /// **The wall's own circle on a tilted wall stored `1e9 m` down its
    /// axis stays unread**: the wall's axis is off every world axis, so the
    /// stored offset's rounding reaches each coordinate and puts a sampled
    /// point's raw residual past the band (asserted), and a point read
    /// against the band alone would read the circle off its own wall. Read
    /// past the noise the meter measured, no point is off. The distance is
    /// `1e9 m` at ε = 1e-9 and below, and grows with the band's zero past
    /// it, so the raw residual stays past the band at every ε. (A wall
    /// stored far along a world axis does not do it: the axial offset drops
    /// out of the residual exactly.) Red where a point is read against the
    /// band alone.
    #[test]
    fn the_walls_own_circle_on_a_tilted_wall_stored_a_billion_metres_off_stays_unread() {
        let far = 1e9 * (band().zero() / 1e-9).max(1.0);
        let axis = Vec3::new(0.3, 0.4, 0.75_f64.sqrt());
        let seam = Vec3::new(axis.z, 0.0, -axis.x);
        let centre = Point3::new(0.1, -0.2, 0.3);
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(centre - axis * far, axis, seam),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        let rim = geom::Curve3::Circle(geom::Circle::new(
            geom::Frame::new(centre, axis, seam),
            geom_core::Size::fixture(0.5),
        ));
        // Past the pose's meter the within-band reader cannot get its
        // enclosure under the band a billion metres out: its kernel
        // limit, which `slit` leaves unread as it did the meter's refusal.
        let span = geom_brep::curve_pair::Span::new(&rim, (0.0, core::f64::consts::TAU));
        assert!(
            matches!(
                geom_brep::curve_face::pose(&span, &wall, band()).map_err(|u| u.why),
                Err(geom_brep::curve_face::PoseRefusal::KernelLimit(_))
            ),
            "the pose refuses at the reader's kernel limit"
        );
        assert!(
            super::even_points(&rim, 0.0, 5)
                .into_iter()
                .any(|q| matches!(
                    crate::validate::decide(
                        geom_core::test_support::StandIn::Reading,
                        Margin::of(geom_brep::implicit::implicit_residual(&wall, q).abs()),
                        band()
                    ),
                    Ok(Sign::Positive)
                )),
            "a sampled point's raw residual stands past the band"
        );
        let read = conic_or_line_on(&rim, (0.0, core::f64::consts::TAU), &wall, band()).unwrap();
        assert!(matches!(read, UNREAD), "{read:?}");
        let off = super::off_by_a_point(
            &rim,
            (0.0, core::f64::consts::TAU),
            &wall,
            geom_brep::curve_face::PoseRung::Noise,
            band(),
        );
        assert!(matches!(off, UNREAD), "the reading past the noise: {off:?}");
    }

    /// **The tilted rod's β 0.7 cap chord against the rod's wall reads
    /// off**, and the reading is true: the chord's ends lie on the wall
    /// and its interior is definitely off it at every sixteenth of the
    /// span, where it runs inside the rim. Pinned at the carriers the
    /// union mints
    /// (`crates/sweep/tests/germ_tilted_rod.rs`, β 0.7 spin 0). Red where
    /// the spiric × cylinder arm leaves it unread, as before the arm.
    #[test]
    fn the_tilted_rods_cap_chord_reads_off_the_rods_wall() {
        let u = Vec3::new(0.644_217_687_237_691, 0.0, 0.764_842_187_284_488_5);
        let chord = geom::Curve3::Spiric {
            frame: geom::Frame::new(Point3::origin(), -Vec3::unit_y(), -u),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            offset: 0.240_408_162_972_156_28,
        };
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.898_095_237_867_232_8, 0.0, -1.070_779_062_198_284),
                u,
                Vec3::new(u.z, 0.0, -u.x),
            ),
            radius: geom::Radius::fixture(0.15, geom_core::Tol::witness()),
        };
        let span = (2.944_616_507_758_367_7, 3.338_568_799_421_218_5);
        let off = |t: f64| {
            crate::validate::decide(
                geom_core::test_support::StandIn::Reading,
                Margin::of(geom_brep::implicit::implicit_residual(&wall, chord.eval(t))),
                band(),
            )
        };
        for k in 0..=16 {
            let t = span.0 + (span.1 - span.0) * f64::from(k) / 16.0;
            let want = if k == 0 || k == 16 {
                Sign::Zero
            } else {
                Sign::Negative
            };
            assert_eq!(off(t), Ok(want), "the chord at {k}/16 of its span");
        }
        assert_eq!(
            conic_or_line_on(&chord, span, &wall, band()).unwrap(),
            Placed::Off,
            "the cap chord against the rod's wall"
        );
    }

    /// **A spiric crossing a quadric's section reads off it.** The spiric
    /// at `x = ½` over `v ∈ (−½, ½)` runs through the middle of a circle
    /// of radius `0.3` in its plane, centred on its `v = 0` point and
    /// crossing it twice. The circle is the section of a cylinder and a
    /// cone about `x`, and of a sphere, each read with the span's ends
    /// off the surface and its middle inside. Red on any of them read
    /// unread or on.
    #[test]
    fn a_spiric_crossing_a_quadrics_section_reads_off_it() {
        let s = spiric(0.5);
        let hub = s.eval(0.0);
        assert!((hub.x - 0.5).abs() < 1e-15, "the hub lies in the plane");
        for (what, surface) in [
            (
                "a cylinder",
                geom::Surface::Cylinder {
                    frame: geom::Frame::new(hub, Vec3::unit_x(), Vec3::unit_y()),
                    radius: geom::Radius::fixture(0.3, geom_core::Tol::witness()),
                },
            ),
            (
                "a cone",
                geom::Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(hub - Vec3::unit_x(), Vec3::unit_x(), Vec3::unit_y()),
                    geom::ConeSlope::fixture(0.3_f64),
                )),
            ),
            (
                "a sphere",
                geom::Surface::Sphere {
                    frame: geom::Frame::new(hub, Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(0.3, geom_core::Tol::witness()),
                },
            ),
        ] {
            assert_eq!(
                conic_or_line_on(&s, (-0.5, 0.5), &surface, band()).unwrap(),
                Placed::Off,
                "{what}"
            );
        }
    }

    /// **Out of the two-oval regime a spiric stays unread against the
    /// surface** (on its own torus is its own row). At offset zero its
    /// plane cuts the torus in two circles. At an offset in band
    /// of zero, or from `R − r` on, the section is not the irreducible
    /// quartic the degree bound needs. Each case is against the
    /// cylinder about the spiric's `v = 0` point. Red on any of them
    /// read off.
    #[test]
    fn a_spiric_out_of_regime_stays_unread() {
        let eps = Tol::witness().eps();
        for (what, offset) in [
            ("offset zero", 0.0),
            ("an offset in band of zero", eps * 1e-3),
            ("offset R − r", 1.0),
            ("offset past R − r", 1.5),
        ] {
            let s = spiric(offset);
            let wall = geom::Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(offset, 2.5, 0.0),
                    Vec3::unit_x(),
                    Vec3::unit_y(),
                ),
                radius: geom::Radius::fixture(0.3, geom_core::Tol::witness()),
            };
            assert_eq!(
                conic_or_line_on(&s, (-0.5, 0.5), &wall, band()).unwrap(),
                UNREAD,
                "{what}"
            );
        }
    }

    /// **The mint, the plane × torus section and the rider read one
    /// regime** ([`geom::spiric_regime`]), each under its own rows. At
    /// offsets of a plane through the torus about `z` (`R = 2`, `r = 1`)
    /// clear of the regime's boundary, or within a zero band of it, the
    /// mint builds the oval exactly where the section serves two ovals
    /// and the rider reads the oval off a ball about its `v = 0` point;
    /// the section agrees again with its plane tilted off the axis by a
    /// tenth of a zero band, read as the swing beside the margin. Where
    /// the margin sits in the escalation sliver, each escalates, the mint
    /// and the section on their own far row. Red on a reader whose
    /// boundary sits inside the others' (a mint or rider admitting what
    /// the section refuses). A section looser than the mint would still
    /// pass here, since it mints through the mint: its own outer boundary
    /// is pinned in `geom_brep`'s `intersect_table`
    /// (`plane_torus_tilted_and_offset_route_to_rung_3`) and
    /// `axis_rows_read_as_one_sum`
    /// (`plane_torus_axis_in_plane_reads_each_row_as_it_moves`).
    #[test]
    fn the_mint_the_section_and_the_rider_read_one_regime() {
        let eps = Tol::witness().eps();
        let torus = geom::Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
        };
        let mint = |offset: f64| {
            geom::Curve3::spiric(
                Point3::origin(),
                Vec3::unit_z(),
                Vec3::unit_x(),
                geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
                offset,
                band(),
            )
        };
        let lever = geom_brep::ExtentBall::of_covered(torus.cover().as_ref().ok()).lever();
        let section = |offset: f64, tilt: f64| {
            let plane = geom::Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(offset, 0.0, 0.0),
                    Vec3::new(tilt.cos(), 0.0, tilt.sin()),
                    Vec3::unit_y(),
                ),
            };
            geom_brep::plane_torus_section(&plane, &torus, lever, band())
        };
        let rider = |offset: f64, on_carrier: bool| {
            let s = spiric(offset);
            // Out of the regime the carrier has no points to centre on.
            let center = if on_carrier {
                s.eval(0.0)
            } else {
                Point3::origin()
            };
            let ball = geom::Surface::Sphere {
                frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(0.3, geom_core::Tol::witness()),
            };
            conic_or_line_on(&s, (-0.5, 0.5), &ball, band())
        };
        // A tenth of a zero band at the torus's reach, `R + r = 3`.
        let tilt = 0.1 * band().zero() / 3.0;
        for offset in [
            0.0,
            eps * 1e-3,
            0.5,
            -0.5,
            1.0 - 1e-3,
            1.0,
            1.0 - eps * 1e-3,
            1.5,
        ] {
            let two = mint(offset).is_ok();
            for tilt in [0.0, tilt] {
                let got = section(offset, tilt);
                assert_eq!(
                    matches!(got, Ok(geom_brep::PlaneTorusSection::SpiricOvals { .. })),
                    two,
                    "offset {offset:e}, tilt {tilt:e}: the section against the mint ({got:?})"
                );
            }
            let read = rider(offset, two).unwrap();
            assert_eq!(
                read == Placed::Off,
                two,
                "offset {offset:e}: the rider against the mint ({read:?})"
            );
        }
        let sliver = 1.0 - 0.5 * (band().zero() + band().escalate());
        assert!(
            matches!(mint(sliver), Err(geom::SpiricInvalid::Escalated(d))
                if d.predicate == geom::SpiricSite::MintTwoOvals.erased()),
            "in the sliver the mint escalates on its own row: {:?}",
            mint(sliver)
        );
        assert!(
            matches!(section(sliver, 0.0), Err(geom_brep::SectionError::Escalated(d))
                if d.predicate == geom::SpiricSite::PlaneTorusTwoOvals.erased()),
            "in the sliver the section escalates on its own row: {:?}",
            section(sliver, 0.0)
        );
        assert!(
            rider(sliver, false).is_err(),
            "in the sliver the rider escalates"
        );
    }

    /// **A spiric hugging a cylinder within the band over its whole span
    /// stays unread**, though by degree it lies on it along no piece.
    /// At offset `d = √ε / 10` the spiric about `z` (`R = 2`, `r = ½`)
    /// lies within `d² / 2(R − r)`, about `ε / 300`, of the cylinder of
    /// radius `r` about the line `y = R, z = 0` along `x`: the cylinder
    /// round its meridian circle. That holds at every sample, so the
    /// band reads the spiric on the wall, and `Off` would hide a rider
    /// lying in it. Red where the arm reads it off by degree alone.
    #[test]
    fn a_spiric_within_the_band_of_a_cylinder_stays_unread() {
        let d = Tol::witness().eps().sqrt() / 10.0;
        let s = geom::Curve3::Spiric {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            offset: d,
        };
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 2.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        let span = (-1.0, 1.0);
        let far = (0..=8)
            .map(|k| {
                let q = s.eval(span.0 + (span.1 - span.0) * f64::from(k) / 8.0);
                geom_brep::implicit::implicit_residual(&wall, q).abs()
            })
            .fold(0.0, f64::max);
        assert!(
            far < Tol::witness().eps() && far > 0.0,
            "the spiric hugs the wall inside the band but not on it: {far:e}"
        );
        assert_eq!(
            conic_or_line_on(&s, span, &wall, band()).unwrap(),
            UNREAD,
            "a spiric in band of the wall over its span"
        );
    }

    /// The spiric about `z` with radii `(R, r)`, in the plane `x = d`.
    fn spiric_of(major: f64, minor: f64, offset: f64) -> geom::Curve3<f64> {
        geom::Curve3::Spiric {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
            offset,
        }
    }

    fn read(surface: &geom::Surface<f64>, q: Point3<f64>) -> Result<Sign, String> {
        crate::validate::decide(
            geom_core::test_support::StandIn::Reading,
            Margin::of(geom_brep::implicit::implicit_residual(surface, q)),
            band(),
        )
        .map_err(|d| format!("{d:?}"))
    }

    /// **A spiric tangent to a cylinder at its span's midpoint reads
    /// off**: the touch is exact, so the carriers meet there, yet the
    /// midpoint is the only sample on the wall, and the quarter samples
    /// read off. This pins the residue the arm admits (a touch between
    /// points read off). Red where only the midpoint is sampled.
    #[test]
    fn a_spiric_tangent_to_a_cylinder_at_its_midpoint_reads_off() {
        let s = spiric(0.5);
        let p = s.eval(0.0);
        let h = 1e-6;
        let tangent = s.eval(h) - s.eval(-h);
        let tangent = tangent / tangent.norm();
        let normal = Vec3::unit_x().cross(tangent);
        let radius = 0.3;
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(p + normal * radius, Vec3::unit_x(), Vec3::unit_y()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        assert_eq!(read(&wall, p), Ok(Sign::Zero), "the touch at the midpoint");
        for f in [0.25_f64, 0.75] {
            assert!(
                matches!(
                    read(&wall, s.eval(-0.5 + f)),
                    Ok(Sign::Positive | Sign::Negative)
                ),
                "the sample at {f} is off the wall"
            );
        }
        assert_eq!(
            conic_or_line_on(&s, (-0.5, 0.5), &wall, band()).unwrap(),
            Placed::Off,
            "a touch between samples read off reads off"
        );
    }

    /// **A spiric crossing a ring torus other than its own reads off**: the
    /// torus's equation along the spiric is real-analytic, so a sample
    /// decided off its variety reads the span off along every piece
    /// ([`geom_brep::variety`]). Red where the arm leaves a torus unread.
    #[test]
    fn a_spiric_crossing_another_ring_torus_reads_off() {
        let s = spiric(0.5);
        let other = geom::Surface::Torus {
            frame: geom::Frame::new(s.eval(0.0), Vec3::unit_x(), Vec3::unit_y()),
            ring: geom::RingTorus::fixture(0.3, 0.1, geom_core::Tol::witness()),
        };
        assert!(
            matches!(
                read(&other, s.eval(0.25)),
                Ok(Sign::Positive | Sign::Negative)
            ),
            "a sample is off the other torus"
        );
        assert_eq!(
            conic_or_line_on(&s, (-0.5, 0.5), &other, band()).unwrap(),
            Placed::Off,
            "a spiric against another ring torus"
        );
    }

    /// **A spiric on its own torus stays unread**: every sample decides on
    /// it, which certifies nothing between them, and nothing reads a
    /// spiric on. Red where an all-on reading reads on or off.
    #[test]
    fn a_spiric_on_its_own_torus_stays_unread() {
        let s = spiric(0.5);
        let own = geom::Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
        };
        for f in [0.25_f64, 0.5, 0.75] {
            assert_eq!(
                read(&own, s.eval(-0.5 + f)),
                Ok(Sign::Zero),
                "the sample at {f} is on its own torus"
            );
        }
        assert_eq!(
            conic_or_line_on(&s, (-0.5, 0.5), &own, band()).unwrap(),
            UNREAD,
            "a spiric on its own torus"
        );
    }

    /// **A spiric against a spindle sheet stays unread**: the identity
    /// certificate holds only on a ring ([`geom_brep::variety::Variety::of`]).
    /// A sample off a sheet with `R < r` still reads unread. Red where the
    /// gate in [`super::spiric_on_curved`] is removed.
    #[test]
    fn a_spiric_against_a_spindle_sheet_is_unread() {
        let s = spiric(0.5);
        let spindle = sheet(
            geom::Frame::new(s.eval(0.0), Vec3::unit_x(), Vec3::unit_y()),
            0.1,
            0.3,
        );
        assert!(
            matches!(
                read(&spindle, s.eval(0.25)),
                Ok(Sign::Positive | Sign::Negative)
            ),
            "a sample is off the torus"
        );
        assert_eq!(
            conic_or_line_on(&s, (-0.5, 0.5), &spindle, band()).unwrap(),
            UNREAD,
            "a spiric against a sheet with R < r"
        );
    }

    /// **A spindle's meridian circle is unread, never off**: the circle
    /// lies on the sheet's torus quartic (`R < r`), but its half across
    /// the axis is on the other sheet, which a ring's residual would read
    /// off. A sheet is no ring, so no ring's certificate reads it and the
    /// circle stays unread. Red where a sheet is read as a ring.
    #[test]
    fn a_spindles_meridian_circle_is_unread_not_off() {
        let (big, small) = (0.5, 1.0);
        let spindle = sheet(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            big,
            small,
        );
        let meridian = geom::Curve3::circle(
            Point3::new(big, 0.0, 0.0),
            Vec3::unit_y(),
            geom_core::Size::fixture(small),
            Vec3::unit_x(),
        );
        let read = conic_or_line_on(&meridian, (0.0, core::f64::consts::TAU), &spindle, band());
        assert!(
            matches!(read, Ok(Placed::Unread(_))),
            "a meridian circle of a sheet with R < r: {read:?}"
        );
    }

    /// **A conic against a spindle sheet is unread, never off**: a circle
    /// off the sheet at every sample still reads unread, as no ring's
    /// certificate holds on a sheet. Red where the arm reads it off.
    #[test]
    fn a_conic_against_a_spindle_sheet_is_unread() {
        let circle = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 5.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let spindle = sheet(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            0.5,
            1.0,
        );
        let read = conic_or_line_on(&circle, (0.0, core::f64::consts::TAU), &spindle, band());
        assert!(
            matches!(read, Ok(Placed::Unread(_))),
            "a conic against a sheet with R < r: {read:?}"
        );
    }

    /// **A line and a conic against an elliptic cylinder are placed**: a ruling
    /// and the wall's own rim are on it; a parallel, and a line, a circle and an
    /// arc that cross it or stand clear of it, are off. Red where either kind is
    /// unread.
    #[test]
    fn a_line_and_a_conic_against_an_elliptic_cylinder_are_placed() {
        let wall = geom::Surface::EllipticCylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            section: geom::SectionAxes::fixture(1.0, 0.5, geom_core::Tol::witness()),
        };
        let circle = |x, r| {
            geom::Curve3::circle(
                Point3::new(x, 0.0, 0.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(r),
                Vec3::unit_x(),
            )
        };
        let line = |origin, dir| geom::Curve3::Line(geom::Line { origin, dir });
        let up = geom_core::UnitVec3::exact_z();
        let read = |carrier: &geom::Curve3<f64>, span| {
            conic_or_line_on(carrier, (0.0, span), &wall, band()).unwrap()
        };
        let ruling = read(&line(wall.eval(0.7, 0.0), up), 4.0);
        assert!(matches!(ruling, Placed::On(_)), "a ruling: {ruling:?}");
        for (what, origin, dir) in [
            ("a parallel", Point3::new(0.0, 0.6, 0.0), up),
            (
                "a line through it",
                Point3::new(-2.0, 0.0, 0.0),
                geom_core::UnitVec3::exact_x(),
            ),
        ] {
            let got = read(&line(origin, dir), 4.0);
            assert!(matches!(got, Placed::Off), "{what}: {got:?}");
        }
        let turn = core::f64::consts::TAU;
        for (what, conic, span) in [
            ("a circle clear of it", circle(5.0, 1.0), turn),
            ("a circle across it", circle(1.0, 1.0), turn),
            ("an arc that ends on it", circle(2.0, 1.0), 0.5 * turn),
        ] {
            let got = read(&conic, span);
            assert!(matches!(got, Placed::Off), "{what}: {got:?}");
        }
        let rim = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(0.5),
        ));
        let got = read(&rim, turn);
        assert!(matches!(got, Placed::On(_)), "the rim: {got:?}");
    }

    /// **The bend across an elliptic wall's ruling is its section's**: along
    /// the inward normal, the inverse of the section's radius of curvature.
    ///
    /// Mutant: the way to the axis, as a circular wall's.
    #[test]
    fn the_bend_across_an_elliptic_walls_ruling_is_its_sections() {
        let (a, b) = (3.0f64, 1.0f64);
        let wall = geom::Surface::EllipticCylinder {
            frame: geom::Frame::new(Point3::new(0.5, -1.0, 2.0), Vec3::unit_z(), Vec3::unit_x()),
            section: geom::SectionAxes::fixture(a, b, geom_core::Tol::witness()),
        };
        for u in [0.0, 0.4, 1.0, core::f64::consts::FRAC_PI_2, 4.0] {
            let (s, c) = u.sin_cos();
            let radius = ((a * s).powi(2) + (b * c).powi(2)).powf(1.5) / (a * b);
            let want = wall.normal(u, 0.7) * (-1.0 / radius);
            let got = super::bend_across(&wall, wall.eval(u, 0.7), Vec3::unit_z()).unwrap();
            assert!((got - want).norm() < 1e-12, "at {u}: {got:?}, not {want:?}");
        }
    }

    /// **A conic and a line read on or off a spheroid**: a plane's section
    /// reads on it, one moved past the band off it, whichever way, and one
    /// clear of it off; a line off, whatever it runs through; and a section
    /// moved by the band's middle escalates.
    ///
    /// Mutant: the pose read with no floor, which places a section moved
    /// along the longer radius on the spheroid.
    #[test]
    fn a_carrier_reads_on_or_off_a_spheroid() {
        use geom_brep::intersect::{PlaneSite, PlaneSpheroidSection, plane_spheroid_section};
        let eps = band().zero_width().at::<f64>();
        for (a, c) in [(1.0, 0.5), (1.0, 100.0), (100.0, 1.0)] {
            let spheroid = geom::Surface::Spheroid {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radii: geom::SpheroidRadii::fixture(a, c, geom_core::Tol::witness()),
            };
            let normal = geom_core::UnitVec3::along(Vec3::new(1.0 / a, 0.2 / a, 0.7 / c));
            let site = PlaneSite::new(Point3::new(0.2 * a, 0.0, 0.1 * c), normal);
            let Ok(PlaneSpheroidSection::Aslant(section)) =
                plane_spheroid_section(&site, &spheroid, band())
            else {
                panic!("({a}, {c}): the plane cuts it aslant");
            };
            let read =
                |curve: &geom::Curve3<f64>, span| conic_or_line_on(curve, span, &spheroid, band());
            let turn = (0.0, core::f64::consts::TAU);
            let at = |by: Vec3<f64>| section.translated(by).unwrap();
            for (span, on) in [(turn, &section), ((0.3, 0.5), &section)] {
                let got = read(on, span);
                assert!(matches!(got, Ok(Placed::On(_))), "({a}, {c}): {got:?}");
            }
            let far = 40.0 * eps * a.max(c) / a.min(c);
            for way in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z(), normal.get()] {
                let got = read(&at(way * far), turn);
                let off = matches!(got, Ok(Placed::Off));
                assert!(off, "({a}, {c}) moved along {way:?}: {got:?}");
                // Where the move is short of `Kε` it is nowhere on it.
                let got = read(&at(way * (4.0 * eps)), turn);
                let on = matches!(got, Ok(Placed::On(_)));
                assert!(!on, "({a}, {c}) moved in the band along {way:?}: {got:?}");
            }
            let circle = geom::Curve3::circle(
                Point3::new(0.0, 0.0, 5.0 * c),
                Vec3::unit_z(),
                geom_core::Size::fixture(a),
                Vec3::unit_x(),
            );
            let line = geom::Curve3::Line(geom::Line {
                origin: Point3::new(0.0, 0.0, -2.0 * c),
                dir: geom_core::UnitVec3::exact_z(),
            });
            for (carrier, span) in [(&circle, turn), (&line, (0.0, 4.0 * c))] {
                let got = read(carrier, span);
                let off = matches!(got, Ok(Placed::Off));
                assert!(off, "{carrier:?} against a spheroid: {got:?}");
            }
        }
    }

    /// **A conic far from a ring torus reads off** through the pose
    /// ([`geom_brep::curve_face::pose()`]), which reads the ring the torus
    /// holds and decides it nothing further. Red where the conic site
    /// leaves a ring torus unread.
    #[test]
    fn a_conic_far_from_a_ring_torus_reads_off() {
        let ring = geom::Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 0.3, geom_core::Tol::witness()),
        };
        let circle = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 5.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        // The torus holds its ring: the pose classifies its half `R − r`
        // under no row (`geom_core::k_stats::margin_watch`, bit for bit).
        let watch = geom_core::k_stats::margin_watch::watch(&[2.0 - 0.3]);
        assert_eq!(
            conic_or_line_on(&circle, (0.0, core::f64::consts::TAU), &ring, band()).unwrap(),
            Placed::Off,
            "a circle far above a ring torus reads off"
        );
        assert_eq!(watch.finish(), [], "the ring half decided again");
    }

    /// **An undecided reading escalates**, as the conic arms beside the
    /// spiric's escalate, and never reads off. There are two cases:
    /// - an offset in the band's gap off zero, where the regime is
    ///   undecided;
    /// - a spiric hugging its meridian cylinder at an offset whose
    ///   samples land in the band's gap, none decided off.
    ///
    /// Red where an undecided reading reads off or unread.
    #[test]
    fn an_undecided_spiric_reading_escalates() {
        let escalated = |r: &Result<Placed, crate::boolean::BooleanError>| {
            matches!(r, Err(crate::boolean::BooleanError::Escalated(..)))
        };
        let b = band();
        let wall = |offset: f64, big: f64, small: f64| geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(offset, big, 0.0),
                Vec3::unit_x(),
                Vec3::unit_y(),
            ),
            radius: geom::Radius::fixture(small, geom_core::Tol::witness()),
        };
        let gap = (b.zero() + b.escalate()) / 2.0;
        let r = conic_or_line_on(&spiric(gap), (-0.5, 0.5), &wall(gap, 2.5, 0.3), b);
        assert!(escalated(&r), "an offset in the band's gap: {r:?}");
        let (big, small) = (2.0, 0.5);
        let span = (-1.0, 1.0);
        let found = (0..400)
            .map(|k| {
                let target = b.zero() + (b.escalate() - b.zero()) * f64::from(k) / 400.0;
                spiric_of(big, small, (2.0 * (big - small) * target).sqrt())
            })
            .find(|s| {
                let reads: Vec<_> = [0.25, 0.5, 0.75]
                    .iter()
                    .map(|f| {
                        read(
                            &wall(0.0, big, small),
                            s.eval(span.0 + (span.1 - span.0) * f),
                        )
                    })
                    .collect();
                reads
                    .iter()
                    .all(|r| !matches!(r, Ok(Sign::Positive | Sign::Negative)))
                    && reads.iter().any(Result::is_err)
            })
            .expect("an offset whose samples read in the band's gap, none off");
        let r = conic_or_line_on(&found, span, &wall(0.0, big, small), b);
        assert!(escalated(&r), "samples in the band's gap: {r:?}");
    }
}

/// **The slit pass's floor on a reverted spline face** ([`spline_floor`]):
/// the floor's outward normal at the in-trim foot is the chart's in the
/// face's sense, so the reverted face reads the original's negation.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod reverted_floor {
    use geom_core::{Band, Point3, Tol, Vec3};

    /// **The cube's spline top reads `+z` at its middle as built and
    /// `−z` reverted.** `Body::revert` keeps the chart and its trim and
    /// flips the face's `sense`; a floor read off the chart's normal
    /// without the bit would read `+z` on both.
    #[test]
    fn a_reverted_spline_floor_reads_its_outward_normal_negated() {
        use crate::sector_face::tests::{planar_chart, spline_topped_cube};
        let band = Band::linear(Tol::witness()).unwrap();
        let chart = planar_chart(vec![0.0, 0.0, 1.0, 1.0], 1, &[0.0, 1.0]);
        let (body, top) = spline_topped_cube(chart, geom_brep::FaceSense::ALONG);
        let reverted = body.revert().unwrap();
        assert!(
            reverted.get_face(top).unwrap().sense == geom_brep::FaceSense::AGAINST,
            "the reverted top is the sense-false one"
        );
        let p = Point3::new(0.5, 0.5, 1.0);
        for (b, z, what) in [(&body, 1.0, "as built"), (&reverted, -1.0, "reverted")] {
            let n = super::spline_floor(b, top, p, band)
                .unwrap_or_else(|e| panic!("{what}: {e:?}"))
                .unwrap_or_else(|| panic!("{what}: the middle reads at an in-trim foot"));
            assert!(
                (n - Vec3::new(0.0, 0.0, z)).norm() < 1e-12,
                "{what}: {n:?}, want z = {z}"
            );
        }
    }
}

/// [`holding`]'s ladder ([`super::pieces_hold`]): where no piece lies in
/// the face, a piece the door could not place refuses ahead of one read in
/// band before it; a piece in the face answers past one in band.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod piece_rung_rows {
    use super::{BooleanError, PieceRead, PieceStop, PieceUnread, pieces_hold};

    #[test]
    fn an_unread_piece_refuses_ahead_of_an_earlier_in_band_one() {
        let in_band = || {
            BooleanError::escalated_on(
                super::BooleanDecision::VertexOnVertex,
                geom_core::Indeterminate {
                    margin: geom_core::MarginDiag::value(5e-9),
                    band: geom_core::Band::new(1e-9, 1e-8).unwrap(),
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                    terminal_sliver: false,
                },
            )
        };
        let got = pieces_hold(
            [
                Err(in_band()),
                Ok(PieceRead::NotIn),
                Ok(PieceRead::Unread(None)),
            ],
            |reading| reading,
        );
        assert!(
            matches!(got, Err(PieceStop::Kept(PieceUnread::Door(None)))),
            "the unread piece: {got:?}"
        );
        let got = pieces_hold([Err(in_band()), Ok(PieceRead::In)], |reading| reading);
        assert!(matches!(got, Ok(true)), "{got:?}");
    }

    /// **A refusal of the whole query stops the reading, and is never set aside
    /// as a piece not placed**: a corrupt face, ahead of a piece in it.
    #[test]
    #[allow(clippy::result_large_err)] // the Err is the door's typed refusal
    fn a_refusal_of_the_whole_query_is_told_from_a_piece_not_placed() {
        use super::ContainError;
        let unread = |why: Option<ContainError>| BooleanError::ClassificationInvariant {
            what: if why.is_some() {
                "a refusal"
            } else {
                "no verdict"
            },
        };
        let corrupt = || ContainError::StaleFace(crate::FaceKey::default());
        assert!(corrupt().refusal().is_err(), "the premise");
        let read = |first| {
            let got = pieces_hold([Ok(PieceRead::Unread(first)), Ok(PieceRead::In)], |r| r);
            got.map_err(|stop| stop.kept(unread))
        };
        let got = read(Some(corrupt()));
        assert!(
            matches!(
                got,
                Err(Err(BooleanError::ClassificationInvariant {
                    what: "a refusal"
                }))
            ),
            "of the query: {got:?}"
        );
        assert!(
            matches!(read(None), Ok(true)),
            "a piece in the face answers"
        );
        let got = pieces_hold([Ok(PieceRead::Unread(None))], |reading| reading);
        let got = got.map_err(|stop| stop.kept(unread));
        assert!(
            matches!(
                got,
                Err(Ok(BooleanError::ClassificationInvariant {
                    what: "no verdict"
                }))
            ),
            "one piece, not placed: {got:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod lone_rim_rows {
    use super::*;
    use crate::test_support_fixtures::{plant_ring_face, seamless_cone_band};

    /// **A circle alone in its loop on both its faces is parted whole**: a rim of a
    /// cone's band that has no seam, a loop of the band and the whole outline of the
    /// disc that caps it, parted into a third face on the disc's plane. Each of the two
    /// circles bounds one side with one half-edge: the face divided holds one as a
    /// ring and the disc parted off it the other, and the rim's own two faces keep
    /// their keys, each with one of the two where the rim was.
    ///
    /// *Breaks if* the two-edge face is taken from a run that leaves the rim out,
    /// where the parting's ring holds one half-edge and does not part.
    #[test]
    fn a_circle_alone_in_its_loops_is_parted_into_two() {
        let tol = Tol::witness();
        let (mut body, band) = seamless_cone_band(1.0, 2.0, tol);
        let one = |body: &Body<f64>, l| match body.loop_halves(l).unwrap()[..] {
            [he] => he,
            ref more => panic!("{more:?}: one circle"),
        };
        let loops = |body: &Body<f64>, f| -> Vec<_> {
            body.face(f).unwrap().loops().map(|(l, ..)| l).collect()
        };
        // The band's rim whose plus half runs in the band, and its cap.
        let (at_loop, rim) = loops(&body, band)
            .into_iter()
            .map(|l| (l, body.get_half_edge(one(&body, l)).unwrap().edge))
            .find(|&(l, e)| body.get_edge(e).unwrap().he_plus == one(&body, l))
            .unwrap();
        let minus = body.get_edge(rim).unwrap().he_minus;
        let cap = body.face_of_half_edge(minus).unwrap();
        // The third face, a square of the cap, counterclockwise about its outward
        // normal.
        let z = body.half_edge_start_point(minus).unwrap().z;
        let mut square = [(0.1, 0.1), (0.4, 0.1), (0.4, 0.4), (0.1, 0.4)];
        if z < 1.5 {
            square.reverse();
        }
        let square = square.map(|(x, y)| Point3::new(x, y, z));
        let floor = plant_ring_face(&mut body, minus, &square, tol)
            .membrane
            .face;
        let vertices = body.vertices().count();
        let made = part(&mut body, rim, floor, &[], Band::linear(tol).unwrap(), tol)
            .unwrap()
            .parted;
        let piece = made.divided.unwrap();
        let circle = |l| body.get_half_edge(one(&body, l)).unwrap().edge;
        let both = |mut two: [EdgeKey; 2]| {
            two.sort();
            two
        };
        let want = both([made.kept, made.minted]);
        let circles = |f| loops(&body, f).into_iter().map(circle).collect::<Vec<_>>();
        // The divided face keeps the square for its outline, and its one ring is a
        // circle; the disc parted off it is its outline alone.
        let held = loops(&body, floor);
        let [_, ring] = held[..] else {
            panic!("the divided face's one ring: {held:?}");
        };
        let [parted] = circles(piece)[..] else {
            panic!("the disc's outline alone");
        };
        assert_eq!(
            both([circle(ring), parted]),
            want,
            "the divided face's sides"
        );
        assert!(
            loops(&body, band).contains(&at_loop),
            "the band keeps its loop"
        );
        // The cap holds the rim for its outline, and the square as a ring.
        let outline = loops(&body, cap)[0];
        assert_eq!(
            both([circle(at_loop), circle(outline)]),
            want,
            "the rim's own two faces"
        );
        assert_eq!(
            body.vertices().count(),
            vertices + 1,
            "a vertex to each circle, and none of the strut"
        );
    }
}

/// **Two crossings that one record names go with the two contacts that stood
/// there by their order along the edge** ([`stood_at`]), whichever way the
/// edge runs, whichever contact was put down first, and whichever operand's
/// vertex says where it was.
///
/// Red where the two change places, and where two that no order tells apart
/// are said to be anything.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod stood_at_rows {
    use super::super::ops::{CrossingOf, OpContacts, VertexContact};
    use super::{Crossed, Crossing, stood_at};
    use crate::Cell;
    use crate::entity::{EdgeKey, VertexKey};
    use geom_brep::curve_pair::Span;
    use geom_core::{Band, Point3, Tol};
    use std::collections::BTreeMap;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn key<K: From<slotmap::KeyData>>(i: u64) -> K {
        K::from(slotmap::KeyData::from_ffi((1 << 32) | i))
    }

    /// The vertices that [`stood_at`] gives the crossings at `x = 3` and
    /// `x = 3 + apart` of a line along x, the contact at the first of vertex
    /// 1 and at the second of vertex 2. `back`: the line runs toward −x.
    /// `swapped`: the contact at the second is put down first. `other`: the
    /// second contact's vertex stood in the other edge.
    fn read(apart: f64, back: bool, swapped: bool, other: bool) -> [Option<VertexKey>; 2] {
        let (line, arc) = (key::<EdgeKey>(1), key::<EdgeKey>(2));
        let at = [3.0, 3.0 + apart].map(|x| Point3::new(x, 0.0, 0.0));
        let ends = [0.0, 10.0].map(|x| Point3::new(x, 0.0, 0.0));
        let (from, to) = if back {
            (ends[1], ends[0])
        } else {
            (ends[0], ends[1])
        };
        let (chord, length) = geom::Line::chord(from, to);
        let carrier = geom::Curve3::Line(chord);
        let along = Span::new(&carrier, (0.0, length));
        let named = [Cell::Edge(line), Cell::Edge(arc)];
        let crossing = |point: Point3<f64>| Crossing {
            at: (point - from).norm(),
            point,
            crossed: Crossed::Edge(arc, 0.0),
            named: vec![named],
        };
        // From the line's far end back.
        let order = if back { [0, 1] } else { [1, 0] };
        let ordered = order.map(|k| crossing(at[k]));
        let stood = [key::<VertexKey>(1), key::<VertexKey>(2)];
        let one: VertexContact = [(line, vec![stood[0]]), (arc, Vec::new())];
        let two: VertexContact = if other {
            [(line, Vec::new()), (arc, vec![stood[1]])]
        } else {
            [(line, vec![stood[1]]), (arc, Vec::new())]
        };
        let of = if swapped {
            vec![two, one]
        } else {
            vec![one, two]
        };
        let contacts = OpContacts::of_crossing(named, CrossingOf::Vertices(of));
        let points = BTreeMap::from([(stood[0], at[0]), (stood[1], at[1])]);
        let got = stood_at(&along, &ordered, (&contacts, &points), band());
        let mut read = [None; 2];
        for (k, one) in order.into_iter().zip(got) {
            read[k] = one.and_then(|c| c.iter().find_map(|(_, s)| s.first().copied()));
        }
        read
    }

    #[test]
    fn each_crossing_is_of_the_contact_that_stood_there() {
        let both = [Some(key::<VertexKey>(1)), Some(key::<VertexKey>(2))];
        for bits in 0..8 {
            let [back, swapped, other] = [1, 2, 4].map(|b| bits & b != 0);
            let got = read(4.0, back, swapped, other);
            assert_eq!(got, both, "back {back}, swapped {swapped}, other {other}");
        }
    }

    /// Nearer than the tolerance they are one point, and past it, within the
    /// band, their order does not read: neither is said to be of either.
    #[test]
    fn two_crossings_that_no_order_tells_apart_are_of_nothing_said() {
        for apart in [
            0.5 * band().zero(),
            0.5 * (band().zero() + band().escalate()),
        ] {
            for bits in 0..8 {
                let [back, swapped, other] = [1, 2, 4].map(|b| bits & b != 0);
                let got = read(apart, back, swapped, other);
                assert_eq!(got, [None, None], "{apart}: {back} {swapped} {other}");
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod parting_order_rows {
    use super::parting_order;
    use crate::boolean::{BooleanDecision, BooleanError};
    use geom_core::{Band, Point3, Vec3};

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// The one-point refusal the rows tell apart from an escalation.
    fn one_point() -> BooleanError {
        BooleanError::Band(Band::new(-1.0, 1.0).unwrap_err())
    }

    fn read(c: &geom::Curve3<f64>, gap: f64) -> Result<bool, BooleanError> {
        parting_order(c, (0.5 + gap, 0.5), band(), one_point)
    }

    fn is_one_point(r: &Result<bool, BooleanError>) -> bool {
        matches!(r, Err(BooleanError::Band(_)))
    }

    fn is_escalated(r: &Result<bool, BooleanError>) -> bool {
        matches!(
            r,
            Err(BooleanError::Escalated(asked)) if matches!(asked.decision(), BooleanDecision::PartingOrder)
        )
    }

    /// **Each acted-on side of a parting order is read at its own bound**
    /// (`parting_order`'s docs). On a line the two bounds are one speed:
    /// apart past the band orders, a gap within it is one point. On a
    /// thin ellipse (semi-axes 3 and 0.05) a gap of `1e-8` reads within
    /// the zero at the inf (`5e-10` m) and past the escalation at the sup
    /// (`3e-8` m): the order is not sound and neither is one point, so it
    /// escalates on both bounds. Ten times that gap is apart at the inf
    /// and orders.
    #[test]
    fn a_parting_order_is_read_at_the_inf_and_one_point_at_the_sup() {
        let line = geom::Curve3::line(
            Point3::new(1.0, 2.0, 3.0),
            geom::stated_direction(Vec3::new(0.0, 0.6, 0.8)),
        );
        assert!(read(&line, 1e-6).unwrap());
        assert!(!read(&line, -1e-6).unwrap());
        assert!(is_one_point(&read(&line, 1e-10)));
        let thin = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(3.0),
            geom_core::Size::fixture(0.05),
        ));
        assert!(is_escalated(&read(&thin, 1e-8)), "{:?}", read(&thin, 1e-8));
        assert!(is_escalated(&read(&thin, -1e-8)));
        assert!(read(&thin, 1e-6).unwrap());
        assert!(is_one_point(&read(&thin, 1e-11)));
    }

    /// A quadratic that runs out to `(reach, 0, 0)` and back (`P0 = P2`):
    /// its hodograph passes through the origin, so its speed floor is not
    /// decided positive, and its sup is about `2·reach`.
    fn there_and_back(reach: f64) -> geom::Curve3<f64> {
        let c = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
                    .unwrap(),
                vec![
                    Point3::origin(),
                    Point3::new(reach, 0.0, 0.0),
                    Point3::origin(),
                ],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let floor = geom::carrier_speed::speed_inf(&c).get();
        assert!(
            !geom_core::structure_ascends(0.0, floor),
            "the premise: floor {floor}"
        );
        c
    }

    /// **A spline whose speed floor certifies nothing orders on the
    /// parameter's own sign** (ledger row F45), and reads its Zero again
    /// at the sup. Two scales tell the lane apart from a metered order:
    /// - a slow one (sup about `2e-3`), where a gap of `1e-7` is past the
    ///   escalation in parameter but within the zero in metres at the
    ///   sup: the flagged lane orders it, a sup-metered order would read
    ///   one point;
    /// - a fast one (sup about `200`), where a gap of `5e-10` is within
    ///   the zero in parameter and `1e-7` m at the sup: the flagged lane's
    ///   Zero is read at the sup and escalates on both bounds, where a
    ///   sup-metered order would order it and a raw Zero taken as one
    ///   point would refuse as one point.
    ///
    /// The lane's own spelling (`decide_flagged` rather than
    /// `Margin::of`, which classifies the same value) is the census's to
    /// pin, not a reading's.
    #[test]
    fn a_spline_with_no_certified_floor_orders_on_the_flagged_lane() {
        let unit = there_and_back(1.0);
        assert!(read(&unit, 1e-6).unwrap());
        assert!(!read(&unit, -1e-6).unwrap());
        assert!(is_one_point(&read(&unit, 1e-11)));
        let slow = there_and_back(1e-3);
        assert!(read(&slow, 1e-7).unwrap(), "{:?}", read(&slow, 1e-7));
        assert!(!read(&slow, -1e-7).unwrap());
        let fast = there_and_back(100.0);
        assert!(
            is_escalated(&read(&fast, 5e-10)),
            "{:?}",
            read(&fast, 5e-10)
        );
        assert!(is_escalated(&read(&fast, -5e-10)));
        assert!(is_one_point(&read(&fast, 1e-12)));
    }
}

/// [`line_backing`]'s reading, over hand-made records: which records
/// decide a line in a face, and which cites its record carries.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod line_backing_rows {
    use super::{Placing, end_backing};
    use crate::Cell;
    use crate::coincidence::{Cited, Cites};
    use crate::contact_records::{Contact, ContactRecords};
    use crate::entity::{EdgeKey, FaceKey, VertexKey};

    fn key(n: u64) -> slotmap::KeyData {
        slotmap::KeyData::from_ffi((1u64 << 32) | n)
    }

    /// The line `E` from `S` to `T`, in face `F`; `W` a vertex of `F`'s
    /// loops, `X` a vertex off them.
    struct Scene {
        e: EdgeKey,
        s: VertexKey,
        t: VertexKey,
        f: FaceKey,
        w: VertexKey,
        x: VertexKey,
    }

    fn scene() -> Scene {
        Scene {
            e: key(1).into(),
            s: key(2).into(),
            t: key(3).into(),
            f: key(4).into(),
            w: key(5).into(),
            x: key(6).into(),
        }
    }

    /// The records `rows`, the `k`-th citing decision `k`.
    fn records(rows: &[(Cell, Cell)]) -> ContactRecords {
        let mut out = ContactRecords::default();
        for (k, &(a, b)) in rows.iter().enumerate() {
            let row = u32::try_from(k).unwrap();
            out.push(Cited::new(Contact::of(a, b).unwrap(), Cites::decided(row)));
        }
        out
    }

    /// [`super::line_backing`] of the line `e` between `ends`, its ends read
    /// with nothing settled.
    fn line_backing(
        records: &ContactRecords,
        e: EdgeKey,
        ends: [VertexKey; 2],
        f: FaceKey,
        joined: &[(VertexKey, VertexKey)],
        on_loops: impl Fn(VertexKey) -> bool,
    ) -> Placing {
        let ends = ends.map(|v| end_backing(records, v, f, joined, &on_loops, &[]));
        super::line_backing(records, e, f, &ends)
    }

    fn cited(rows: &[u32]) -> Placing {
        let rows = rows.iter().map(|&r| crate::Backing::Decided(r));
        Placing::Cited(Cites::of(rows).unwrap())
    }

    /// **Each case reads as its decisions say**: an edge-on-face record
    /// decides the line; otherwise both ends must be decided, by a
    /// vertex-on-face record, a vertex-vertex record to a vertex of the
    /// face's loops, or as such a vertex; one end undecided leaves the line
    /// so, and both ends structural with no record leave it to the parting's
    /// own row.
    /// The cites are exactly the deciding records' rows: red where the
    /// reading drops a kind of record (one row too few), takes one end
    /// for both, or reads a vertex-vertex record to a vertex off the
    /// face as a placement.
    #[test]
    fn a_line_is_decided_by_its_edge_on_face_record_or_both_ends() {
        let Scene { e, s, t, f, w, x } = scene();
        let (edge, face) = (Cell::Edge(e), Cell::Face(f));
        let v = Cell::Vertex;
        let on_loops = |q: VertexKey| q == w;
        type Case<'a> = (
            &'a str,
            Vec<(Cell, Cell)>,
            Vec<(VertexKey, VertexKey)>,
            Placing,
        );
        let cases: Vec<Case> = vec![
            ("edge on face", vec![(edge, face)], vec![], cited(&[0])),
            (
                "edge on face and its ends",
                vec![(edge, face), (v(s), face), (v(t), face)],
                vec![],
                cited(&[0, 1, 2]),
            ),
            (
                "both ends on face",
                vec![(v(s), face), (v(t), face)],
                vec![],
                cited(&[0, 1]),
            ),
            (
                "one end on face",
                vec![(v(s), face)],
                vec![],
                Placing::Undecided,
            ),
            (
                "one end joined to a loop vertex, the other on face",
                vec![(v(s), v(w)), (v(t), face)],
                vec![(s, w)],
                cited(&[0, 1]),
            ),
            (
                "one end joined to a loop vertex, the other undecided",
                vec![(v(s), v(w))],
                vec![(s, w)],
                Placing::Undecided,
            ),
            (
                "one end tied to a vertex off the face, the other on face",
                vec![(v(s), v(x)), (v(t), face)],
                vec![(s, x)],
                Placing::Undecided,
            ),
            ("nothing", vec![], vec![], Placing::Undecided),
        ];
        for (what, rows, joined, want) in cases {
            let got = line_backing(&records(&rows), e, [s, t], f, &joined, on_loops);
            assert_eq!(got, want, "{what}");
        }
        // An end that is a vertex of the face's loops is decided by
        // structure: with the other on a record the line is cited; with
        // both ends there and no record, the parting decides it.
        let got = line_backing(&records(&[(v(t), face)]), e, [w, t], f, &[], on_loops);
        assert_eq!(got, cited(&[0]), "one end a loop vertex, the other on face");
        let got = line_backing(&ContactRecords::default(), e, [w, w], f, &[], on_loops);
        assert_eq!(got, Placing::Uncited, "both ends loop vertices, no record");
        // An end that an earlier parting put there is decided by what put it
        // there: red where the reading takes it for structure.
        let put = Cites::decided(7);
        let ends = [&[&put][..], &[]]
            .map(|by| end_backing(&ContactRecords::default(), w, f, &[], on_loops, by));
        assert_eq!(
            super::line_backing(&ContactRecords::default(), e, f, &ends),
            Placing::Cited(put.clone()),
            "both ends loop vertices, one put there by a decision"
        );
        // A vertex of another face's loops on the one surface: what put it there
        // does not put it on this face. Red where the surface alone answers.
        let read = end_backing(&ContactRecords::default(), x, f, &[], on_loops, &[&put]);
        assert_eq!(read, Placing::Undecided, "a vertex off this face's loops");
    }
}

#[cfg(test)]
#[path = "edge_in_face_question_rows.rs"]
mod edge_in_face_question_rows;

#[cfg(test)]
#[path = "closed_disc_rows.rs"]
mod closed_disc_rows;
