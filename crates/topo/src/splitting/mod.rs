//! Plane-splitting (M3 PRs 2 + 3): ch. 14 end to end, re-derived under
//! our conventions. PR 2 built **reduction + vertex-neighborhood
//! classification** (`splitgenerate` + `splitclassify`, this module +
//! `classify`/`neighborhood`/`rules`/`insert`); PR 3 adds **joining**
//! (`join` — `splitconnect`, with each face's crossings in `order`
//! along its section and the `containment` trilean for ring re-homing),
//! **finish** (`finish` — `splitfinish`: section-face promotion,
//! component distribution, the carve into two result bodies), the
//! public [`split`] op, and **slicing** ([`plane_section`], `section`).
//!
//! The doors that take an operand ([`split`], [`split_reduce`],
//! [`plane_section`], [`vertex_sides`]) take a finished one
//! ([`crate::AtRestPolicy::Finished`]), and read nothing it promises
//! again.
//!
//! Pipeline of [`split_reduce`] (functional: operates on a clone, the
//! operand is untouched):
//!
//! 1. **Carrier gate (the C5 table, scoped to the plane's reach)**:
//!    a face of a kind the pipeline has no `(kind × plane)` arm for
//!    (`classify`'s `armed`) refuses typed
//!    ([`SplitReduceError::CurvedBooleanUnsupported`]) only when the
//!    plane may meet its reach along the plane's normal, less the face's
//!    own error; one behind a reach that clears passes through the split whole. Every edge carrier
//!    passes: the crossing reading (step 3) answers for each.
//! 2. **Vertex sweep (F6)**: every vertex classified against the plane
//!    through the Q1 trilean `SplitClassifyRead::VertexSide` — definitely-off ⇒
//!    clean side, coincident ⇒ [`PlaneSide::On`], in-band ⇒ the typed
//!    [`SplitReduceError::SliverVertex`] escalation (**no snapping**:
//!    the book conscripts near vertices into ON; we refuse — the
//!    operand is ill-conditioned at this ε). Verdicts are cached per
//!    vertex (one predicate site, one evaluation per vertex).
//!
//!    **A body all on one side ends here** (`classify::on_one_side`), before
//!    a coincident vertex is read against the sections at it: one nowhere
//!    past the plane by more than the band's zero goes whole to its side,
//!    with nothing on the other, whatever it touches the plane at. What
//!    follows reads a plane that is not shown to miss.
//! 3. **Crossing insertion**: edges whose cached endpoint verdicts are
//!    strictly opposite are split by [`crate::Body::split_edge`](crate::construction::Construct::split_edge) at the
//!    interpolated carrier parameter — the crossing goes through the
//!    certified lane (the span's place of the parameter plus full
//!    child re-certification), never a raw interpolation trusted blind.
//!    New vertices are ON **by construction** (declared coincidence —
//!    round-8 ladder), not re-measured.
//! 4. **Neighborhood classification** per ON vertex: the vertex's star
//!    ([`crate::star`]), each edge's side of the plane and what each
//!    corner passes between two read as `neighborhood` says
//!    ([`BoundClass`]), rule (a) via the F3
//!    primitive [`geom_brep::enters_material`] and rule (b) per the F4
//!    adjudication ([`rules`] — the derivation lives there).
//! 5. **Null-edge insertion** (`insert`): one
//!    [`crate::Body::mev_null`](crate::construction::Construct::mev_null) per corner of the section at the
//!    vertex, hung as the tree the corners make (a star of one per
//!    ABOVE-run where the runs lie apart; deeper where runs nest),
//!    orientation recorded as F9 **data**
//!    (`NullEdge { below_end, above_end }`).
//! 6. **The section on the spline walls** (`wall_runs`): which arc of
//!    the plane's section each null-edge half on one leaves along, and
//!    which half ends it.
//!
//! The result ([`SplitReduction`]) is the annotated body the joining
//! step consumes: cached per-vertex sides, the ON set, and the minted
//! null edges with their side attributes. [`split`] composes
//! reduce → join → finish's carve into two sides, then on each side:
//! tier 2, the fusion of a pinch's cones where the section's corners
//! pair their germs (`section_cones`), the coplanar merges and edge
//! joins (`finish::end_maximal`), tier 2 again, and the pcurves.
//! [`plane_section`] stops after join and reads the polygons off the
//! scratch clone.

mod classify;
pub(in crate::splitting) mod finish;
mod insert;
pub(in crate::splitting) mod join;
#[cfg(test)]
mod lens_rest_rows;
#[cfg(any(test, feature = "test-support"))]
pub mod levers;
pub(in crate::splitting) mod neighborhood;
pub use classify::SplitClassifyRead;
pub use join::SplitJoinRead;
#[cfg(any(test, feature = "test-support"))]
pub use levers::SplitLeverRead;
pub use order::SplitOrderRead;
pub use parallel_face::SplitFaceRead;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod gap_end_rows;
mod order;
pub mod parallel_face;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod parallel_face_rows;
#[cfg(test)]
mod reassembly;
pub mod rules;
mod section;
mod section_cones;
mod section_loops;
#[cfg(test)]
mod section_restatement_rows;
#[cfg(test)]
mod still_edge_rows;
#[cfg(test)]
mod walk_order_rows;
mod wall_runs;
pub use section_loops::UnplacedHole;
pub use wall_runs::WallSectionFault;

use crate::vertex_section::VertexSectionRead;
use geom_brep::curve_face::CrossWhy;
use geom_brep::recourse::{LeverOnly, Reading, RefusedArm};
use geom_core::{Band, BandError, Indeterminate, MarginDiag, Point3, Real, UnitVec3, Vec3};

use crate::PlaneSide;
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, ShellKey, SolidKey, VertexKey};
use crate::euler::EulerOpError;
use crate::null::NullEdge;
use geom_core::Tol;
use slotmap::SecondaryMap;
use std::collections::BTreeMap;

use crate::chord_join::{ApexSectionReading, JoinError};
pub use finish::{
    FinishDesync, HalfSpaceReading, PlanePieces, SplitFinishError, SplitNaming, SplitPart,
    SplitResult,
};
pub use neighborhood::{BoundClass, classify_neighborhood};
pub use section::{
    Section, SectionEdge, SectionError, SectionPolygon, SectionRegion, plane_section,
};

/// The splitting plane: a point on the plane and its unit normal. The
/// positive side (`(p − origin)·normal > 0`) is **Above**.
///
/// The normal is a [`UnitVec3`], so its length is decided where the
/// caller mints it (`UnitVec3::new`) rather than assumed here: every
/// conic section of a curved face reads the normal's components as
/// direction cosines, and a longer vector reads as a shallower tilt.
#[derive(Clone, Copy, Debug)]
pub struct SplitPlane<T: Real> {
    /// A point on the plane.
    pub origin: Point3<T>,
    /// The unit normal; Above is the side it points to.
    pub normal: UnitVec3<T>,
}

impl<T: Real> SplitPlane<T> {
    /// The plane as a surface, for the curve × face reading, charted in
    /// the plane's own frame ([`geom::cover::BoxAxes::aimed`], the frame
    /// the carrier gate reads reaches in).
    pub(in crate::splitting) fn surface(&self) -> geom::Surface<T> {
        geom::Surface::Plane {
            frame: self.frame(),
        }
    }

    /// The plane's frame for reading loops in it: its axis the normal,
    /// the witness the caller minted, held bit for bit, and its `u_ref`
    /// the normal's own orthonormal basis's first row, the one
    /// [`Self::surface`] charts with. The frame is the one they state
    /// about the held normal
    /// ([`geom_core::RigidMotion::squared_about_stated`]), its
    /// stated-point read at an enclosure scalar kept, with nothing left
    /// to decide.
    pub(in crate::splitting) fn frame(&self) -> geom::Frame<T> {
        geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            self.origin,
            self.normal,
            geom::cover::BoxAxes::aimed(self.normal).rows()[1],
        ))
    }
}

/// **What an edge's crossing window asks**, as the split ends it
/// ([`SplitReduceError::CrossingEscalated`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CrossingReading {
    /// A pose rung, or a stretch no root was placed in: whether the plane
    /// coincides with the carrier, which takes the split's levers.
    Pose(PoseQuestion),
    /// The crossing decision a root's placement makes (the lever split).
    Crossing(geom_brep::edge_crossing::CrossingDecision),
    /// Whether an end of the edge lies on the plane: that vertex's
    /// question, and [`SplitReduceError::SliverVertex`]'s words.
    End,
    /// Readings that contradict, or a carrier misread: a kernel fault.
    Fault(&'static str),
    /// A window no margin reads: a carrier no lane reads at this scalar,
    /// or a limit of the lane's.
    Unread,
}

/// **What a pose window asks of an edge and the plane that cuts it**
/// ([`CrossingReading::Pose`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PoseQuestion {
    /// Whether a straight edge runs along the plane.
    Along,
    /// Whether a curved edge's plane is parallel to it.
    Parallel,
    /// Whether it cuts the edge, grazes it or misses it.
    Meets,
}

impl CrossingReading {
    /// What the reading decides, as a clause with no colon or dash of
    /// its own.
    fn subject(self) -> &'static str {
        match self {
            Self::Crossing(decision) => decision.subject(),
            Self::Pose(PoseQuestion::Along) => {
                "whether a straight edge runs along the plane that cuts it"
            }
            Self::Pose(PoseQuestion::Parallel) => {
                "whether a curved edge's plane is parallel to the plane that cuts it"
            }
            Self::Pose(PoseQuestion::Meets) => {
                "whether a plane cuts a curved edge, grazes it or misses it"
            }
            Self::End => VERTEX_ON_PLANE,
            Self::Fault(_) | Self::Unread => "where the split plane crosses an edge",
        }
    }
}

/// **The reading a crossing window is** ([`CrossingReading`]). A pose
/// rung in band asks whether the plane coincides with the carrier. A
/// placement in the band's gap is a crossing decision: a root against an
/// end of the span ([`MeetFault::Escalated`], `OnEdge`) or two roots the
/// band cannot order ([`MeetFault::Touch`], `Order`). The ring
/// composite's `Touch` is no pair of roots: it is a stretch where the
/// spline meets the surface in band, which the composite cannot split
/// into a crossing, a graze or a miss, so it asks what a pose rung in
/// band asks (whether the plane cuts the edge, grazes it or misses it)
/// and takes the coincidence lever. An end of the span in the band's gap
/// ([`CrossWhy::End`]) is no crossing's: it asks whether that vertex lies
/// on the plane.
///
/// [`MeetFault::Escalated`]: geom_brep::curve_pair::MeetFault::Escalated
/// [`MeetFault::Touch`]: geom_brep::curve_pair::MeetFault::Touch
fn window_reading(why: CrossWhy) -> CrossingReading {
    use geom_brep::curve_face::{PoseRefusal, PoseRung};
    use geom_brep::curve_pair::MeetFault;
    use geom_brep::edge_crossing::CrossingDecision;
    match why {
        CrossWhy::Pose(PoseRefusal::InBand { rung, .. }) => CrossingReading::Pose(match rung {
            PoseRung::AxisParallel => PoseQuestion::Along,
            PoseRung::PlaneParallel => PoseQuestion::Parallel,
            _ => PoseQuestion::Meets,
        }),
        CrossWhy::Pose(PoseRefusal::Fault(what)) => CrossingReading::Fault(what),
        CrossWhy::Pose(
            PoseRefusal::Meter { .. } | PoseRefusal::KernelLimit(_) | PoseRefusal::Unbuilt(_),
        ) => CrossingReading::Unread,
        CrossWhy::End { .. } => CrossingReading::End,
        CrossWhy::Method {
            door: geom_brep::curve_face::Door::SplineComposite,
            fault: MeetFault::Touch(_),
        } => CrossingReading::Pose(PoseQuestion::Meets),
        CrossWhy::Method { fault, .. } => match fault {
            MeetFault::Escalated(_) => CrossingReading::Crossing(CrossingDecision::OnEdge),
            MeetFault::Touch(_) => CrossingReading::Crossing(CrossingDecision::Order),
            MeetFault::Contradiction { readings } => CrossingReading::Fault(readings),
            MeetFault::Desync => CrossingReading::Fault("a carrier read by an arm not its own"),
            MeetFault::Unsettled(_)
            | MeetFault::Unwalked(_)
            | MeetFault::Unsupported { .. }
            | MeetFault::SurfaceUnread { .. } => CrossingReading::Unread,
        },
    }
}

/// Which reading of where the split plane leaves the faces round a
/// vertex escalated ([`SplitReduceError::SectionGermsEscalated`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionGermReading {
    /// Whether a face meets the plane along a line there
    /// (`germ_line`, the star's germ rule).
    Line,
    /// The order of two germs about the plane's normal (`germ_side`,
    /// `GermOrderRead::Sense`, `germ_order`, the star's one order), or of
    /// two along one tangent by how their sections curve off it
    /// (`geom_brep::EntersRead::SectorOrder2`, `geom_brep::EntersRead::SectorOrder2Arm`).
    Order,
}

/// Why the germs round a vertex fix no corners of the section there
/// ([`SplitReduceError::SectionGermsUnordered`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionGermFault {
    /// A face whose bounds lie on two sides of the plane meets it along
    /// no line: its bounds both lie in the plane, or it lies in it to
    /// the tolerance.
    NoLine,
    /// Two germs of different sectors lie along one direction, to the
    /// tolerance, and their sections curve alike off it.
    Coincident,
    /// Two germs lie along one direction, and a face's section has no
    /// curvature to read there: its surface is singular at the vertex
    /// (a cone's apex) or meets the plane tangentially.
    Singular,
    /// The germs as read do not alternate between the material's starts
    /// and ends. Argued to need faces within the tolerance of one
    /// another, which the readings decided apart rule out; not reached.
    Alternation,
    /// The corners as read cross as chords of the vertex's orbit. Argued
    /// as `Alternation` is; not reached.
    Crossing,
}

/// One minted null edge, with its F9 orientation attribute and birth
/// site — the record PR 3's joining consumes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NullEdgeRecord {
    /// The vertex this null edge was minted at: the ON vertex whose
    /// neighborhood classification minted it, or a copy minted there
    /// before it; the end of `attr` that is not the minted copy.
    pub at_vertex: VertexKey,
    /// The null edge itself.
    pub edge: EdgeKey,
    /// The F9 side attribute (`above_end` = the end standing for the
    /// piece above the plane) — orientation as data.
    pub attr: NullEdge,
    /// True for a dangling null edge (the plane crosses one corner twice, whose
    /// edges are on one side — the strut case, either way round).
    pub dangling: bool,
}

/// The reduction result: the annotated clone plus the classification
/// data PR 3's joining step consumes. The operand body is untouched.
#[derive(Debug)]
pub struct SplitReduction<T: Real> {
    /// The clone with crossings split and null edges inserted.
    pub body: Body<T>,
    /// The plane the reduction classified against.
    pub plane: SplitPlane<T>,
    /// Cached per-vertex side verdicts — every operand vertex, plus
    /// crossing vertices and null-edge copies (both ON by
    /// construction).
    pub sides: SecondaryMap<VertexKey, PlaneSide>,
    /// The ON-vertex set (`soov`), in deterministic discovery order:
    /// operand vertices in arena order, then crossing vertices in edge
    /// arena order. Null-edge copies are deliberately NOT members (they
    /// are the products of classification, not its inputs).
    pub on_vertices: Vec<VertexKey>,
    /// The side the whole operand is shown to be on, where it is: nothing
    /// was read of what the plane cuts, since it cuts nothing.
    pub(in crate::splitting) whole: Option<PlaneSide>,
    /// Every null edge minted, in insertion order.
    pub null_edges: Vec<NullEdgeRecord>,
    /// Each null-edge half whose face is a cone at its apex there or a
    /// spline wall, with the unit direction the section leaves the site in
    /// beside it: the germ its cut was read at (`insert`), which the join
    /// puts the half on its arc of the section by.
    pub(in crate::splitting) section_germs: SecondaryMap<HalfEdgeKey, Vec3<T>>,
    /// The arc of the section each null-edge half on a spline wall leaves
    /// along, and the half that ends it ([`wall_runs`]).
    pub(in crate::splitting) wall_runs: wall_runs::WallRuns<T>,
    /// The pinches the ON verdicts decided, in ON-vertex order, keyed in
    /// the operand ([`crate::coincidence`]).
    pub coincidences: ReducedRows,
    /// Each edge a crossing split and the vertex and piece it minted, in
    /// mint order, checked as each was minted.
    pub edge_pieces: crate::lineage::EdgeSplits,
}

impl<T: Real> SplitReduction<T> {
    /// `body` whole on `side`, each vertex on the plane or off it by its own
    /// `offsets`.
    fn uncut(
        body: Body<T>,
        plane: &SplitPlane<T>,
        side: PlaneSide,
        offsets: classify::Offsets<T>,
    ) -> Self {
        let classify::CrossingSplits {
            pieces: edge_pieces,
            lies,
        } = classify::CrossingSplits::none();
        Self {
            body,
            plane: *plane,
            on_vertices: offsets.on_plane().collect(),
            sides: offsets.sides,
            whole: Some(side),
            null_edges: Vec::new(),
            section_germs: SecondaryMap::new(),
            wall_runs: wall_runs::WallRuns::default(),
            coincidences: ReducedRows {
                rows: Vec::new(),
                on_margins: SecondaryMap::new(),
                lies,
                one_run: Vec::new(),
            },
            edge_pieces,
        }
    }
}

/// **The reduce's coincidence rows** (D10): what a split of a body on both
/// sides of the plane records. One shown whole on one side
/// ([`SplitReduction::uncut`]) reads no coincidence and has none. Its fields are private, so it is mintable
/// anywhere in `crate::splitting`'s subtree, the same scope as
/// `finish::RawSplit::from_reduction`; outside tests the reduce is the
/// one site that mints it. With no `Default` and no `take`, a split's
/// record moves out of its reduction once, by value.
///
/// Beside the rows it holds the decisions an operand edge ON the plane is
/// read by ([`Self::edge_margin`]): the margin each ON vertex was decided on,
/// and the margin of each curved edge the crossing reading found lying in
/// the plane (`Pose::Lies`); and each operand vertex decided ON at a margin
/// whose neighbourhood leaves fewer than two runs on a side, with that
/// margin, which a side holding it inside one of its section faces
/// records a touch of ([`finish::Sides::minted_contacts`]).
#[derive(Debug)]
pub struct ReducedRows {
    rows: Vec<crate::Coincidence>,
    on_margins: SecondaryMap<VertexKey, MarginDiag>,
    lies: std::collections::BTreeMap<EdgeKey, MarginDiag>,
    one_run: Vec<(VertexKey, MarginDiag)>,
}

impl ReducedRows {
    /// **The margin of the decision that put operand edge `edge` in the
    /// plane**, its ends `ends`, a line where `line` ([`edge_in_plane`]),
    /// which the `SplitOn` row two of its copies on one side cite is
    /// decided at ([`finish::Sides::minted_contacts`]).
    pub(in crate::splitting) fn edge_margin(
        &self,
        edge: EdgeKey,
        ends: [VertexKey; 2],
        line: bool,
    ) -> Option<MarginDiag> {
        edge_in_plane(edge, ends, line, &self.on_margins, &self.lies)
    }
}

/// **The margin of the decision that put operand edge `edge` in the
/// plane**, its ends `ends`: a curved edge's crossing reading, the
/// carrier decided lying in the plane over its span at the within-band
/// reader's margin (`Pose::Lies`, `lies`); a line's (`line`) two ends'
/// ON verdicts (`margins`), the worse of the two: its residual is affine,
/// so the crossing reading reads it `Lies` where both its carrier's ends
/// decide on the plane, and the ends' records are checked against that
/// answer ([`classify::insert_crossings`]).
/// `None` where that decision was not taken: a curved edge the crossing
/// reading did not read `Lies` (a window at an end, a touch) though the
/// neighbourhood put it in the plane, or a line with an end not ON. The
/// germ reading at a vertex is local to it and decides nothing of the
/// edge's interior.
fn edge_in_plane(
    edge: EdgeKey,
    ends: [VertexKey; 2],
    line: bool,
    margins: &SecondaryMap<VertexKey, MarginDiag>,
    lies: &std::collections::BTreeMap<EdgeKey, MarginDiag>,
) -> Option<MarginDiag> {
    if !line {
        return lies.get(&edge).copied();
    }
    let [a, b] = ends.map(|v| margins.get(v).copied());
    Some(a?.worst(b?))
}

/// **The split's `SplitOn` row of operand cell `key` ON the plane**
/// (the tool), decided at `margin`, in `rows`: a vertex whose
/// neighbourhood leaves two runs on a side, or one a side holds inside
/// its section face, or an edge lying in the plane a coincident pair of
/// the split's runs over. Its index, the
/// cell's row once however many records cite it.
pub(in crate::splitting) fn split_on_row<K: crate::lineage::LineageKey>(
    rows: &mut Vec<crate::Coincidence>,
    key: K,
    margin: MarginDiag,
) -> u32 {
    let cells = [
        crate::RowCell::Input {
            input: crate::Operand::A,
            cell: key.cell(),
        },
        crate::RowCell::Tool,
    ];
    let at = |k: usize| u32::try_from(k).unwrap_or_else(|_| unreachable!("a row index fits u32"));
    if let Some(k) = rows.iter().position(|r| r.cells == cells) {
        return at(k);
    }
    rows.push(crate::Coincidence {
        cells,
        more: [None; 3],
        relation: crate::Relation::OnCarrier,
        site: crate::DecisionSite::SplitOn,
        margin,
        discharge: crate::Discharge::of(margin),
    });
    at(rows.len() - 1)
}

/// **A knife edge the split would mint and cannot declare.** The plane
/// is tangent to a curved wall that bends away from its material (a
/// hole's wall touched from inside): material lies on both sides of the
/// plane at the contact, and the piece on the wall's side meets the cut
/// face tangentially along it, tapering to an edge of wedge 0. A split
/// has no declaration channel, so it refuses every such edge (D1). One
/// refusal, raised by whichever stage reads the contact first
/// ([`SplitReduceError::KnifeEdge`], [`SplitFinishError::KnifeEdge`];
/// [`SplitError::knife_edge`] reads either).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnifeEdge {
    /// The curved wall the plane is tangent to.
    pub wall: FaceKey,
    /// Where the contact was read.
    pub at: KnifeEdgeSite,
}

/// Where a [`KnifeEdge`]'s contact was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnifeEdgeSite {
    /// An edge that runs along the contact: a seam of the wall, or the
    /// edge between the wall and a face in the plane.
    Edge(EdgeKey),
    /// An ON vertex the contact passes through where no edge runs along
    /// it (the contact crosses a rim mid-wall).
    Vertex(VertexKey),
}

impl core::fmt::Display for KnifeEdge {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the split plane is tangent to a curved face where it cuts, so a piece would \
             taper to a knife edge nobody asked for. Recourse: move the split plane off the \
             tangency"
        )
    }
}

/// Typed failure of [`split_reduce`]; the returned operand clone is
/// dropped, the operand itself was never touched.
#[derive(Debug, Clone)]
pub enum SplitReduceError {
    /// The run's tolerance cannot form a valid band (D4 residue).
    Band(BandError),
    /// The plane may meet a face whose `(kind × plane)` arm of the C5
    /// dispatch table the split pipeline does not execute (`Plane`,
    /// `Cylinder`, `EllipticCylinder`, `Cone` and `Nurbs` are; C12.1). "May meet": the face's padded
    /// reach box, read in the plane's own frame so that it turns with
    /// the body, is not certainly on one side of the plane; a face
    /// behind a box that clears does not refuse.
    CurvedBooleanUnsupported {
        /// The offending face.
        face: FaceKey,
        /// Its surface kind (the table row).
        kind: geom::SurfaceKind,
    },
    /// The section the plane cuts in a spline wall it may reach could not
    /// be cut along, `why` naming what was not read of it
    /// ([`wall_runs`]).
    WallSection {
        /// The wall.
        face: FaceKey,
        /// What was not read.
        why: WallSectionFault,
    },
    /// Whether the whole body is on one side of the plane is not decided: the
    /// reading of a spline wall or edge ran out of its bound
    /// ([`census::stands_on::one_side`](crate::census)).
    SideSpent {
        /// The wall or the edge.
        at: EntityId,
        /// The bound.
        out: geom_core::work::RanOut,
    },
    /// The crossing reading of an edge against the plane left a window
    /// ([`geom_brep::curve_face::cross()`]): a pose rung or a root's
    /// placement in the band (the operand/plane pair is ill-conditioned at
    /// this ε), a carrier no lane reads at this scalar, or readings that
    /// contradict ([`window_reading`]).
    CrossingEscalated {
        /// The crossing edge.
        edge: EdgeKey,
        /// Why the stretch was not read.
        fault: CrossWhy,
    },
    /// The split plane is tangent to a curved face at an ON vertex
    /// (the local normal is plane-parallel) AND the second-order
    /// descent ties: the surface osculates the plane (its largest
    /// tangent-plane normal curvature is exactly zero at the site —
    /// `SplitRuleRead::Osculation`), so even the C12.2 lane cannot
    /// classify the contact — the surfaces under-determine it. Since
    /// M5 PR 9 a DEFINITELY-bending tangent contact classifies one
    /// order down instead of refusing here; in-band bending escalates
    /// (F6).
    TangencyUnsupported {
        /// The tangent face.
        face: FaceKey,
        /// The ON vertex where the contact was classified.
        vertex: VertexKey,
    },
    /// The plane is tangent to a curved wall that bends away from its
    /// material, read where the reduction finds the wall tangent at an
    /// ON vertex (`rules::apply_rule_a`): the knife edge [`KnifeEdge`]
    /// names.
    KnifeEdge(KnifeEdge),
    /// Whether a vertex lies on the plane is undecided (F6): its distance
    /// from the plane, or that of the end of an edge's curve there
    /// ([`CrossWhy::End`]), lies in the ambiguity band, beyond ε, or cannot
    /// be read. No snapping — resolution is an explicit repair/adoption op
    /// (D7 machinery).
    SliverVertex {
        /// The offending vertex.
        vertex: VertexKey,
        /// The escalation diagnostics.
        diag: Indeterminate,
    },
    /// Whether a vertex on the plane lies on the section the plane cuts
    /// in a face at it is undecided ([`crate::vertex_section`]): its
    /// reading against that section, margin `δ / sin ψ`, lies in the
    /// ambiguity band; or whether the plane is tangent at the vertex to a
    /// face it cuts there is undecided, its sine levered at the face's
    /// reach in band. The split's twin of the Boolean's
    /// `Coincide::VertexOnSection`; no snapping.
    SliverSection {
        /// The vertex on the plane.
        vertex: VertexKey,
        /// The escalation diagnostics.
        diag: Indeterminate,
    },
    /// A sector-level reading at an ON vertex (the face's extent, the
    /// coplanarity gate, the material sense, wideness, the side that a corner
    /// goes to between its edges, or a grazed wall's material) cannot place the vertex's
    /// neighbourhood at this ε.
    SliverSector {
        /// The ON vertex being classified.
        vertex: VertexKey,
        /// The sector's face.
        face: FaceKey,
        /// How the refused reading stands.
        reading: SectorReading,
    },
    /// Where the plane leaves the faces round an ON vertex could not be
    /// read: a reading landed in the band, so which germs bound each
    /// corner of the section there is undecided.
    SectionGermsEscalated {
        /// The ON vertex.
        vertex: VertexKey,
        /// Which reading escalated.
        reading: SectionGermReading,
        /// The escalation diagnostics (named predicate inside).
        diag: Indeterminate,
    },
    /// The directions in which the plane leaves the faces round an ON
    /// vertex fix no corners of the section there; `fault` names why.
    SectionGermsUnordered {
        /// The ON vertex.
        vertex: VertexKey,
        /// What fixed no corners.
        fault: SectionGermFault,
    },
    /// The walk read the plane crossing a cone face at its apex, and the
    /// section table, asked for the ruling the plane leaves the apex
    /// along inside one of the face's sectors, does not agree:
    /// `reading` says how.
    ApexSection {
        /// The apex vertex.
        vertex: VertexKey,
        /// The cone face.
        face: FaceKey,
        /// How the table's section disagrees with the walk.
        reading: ApexSectionReading,
    },
    /// A vertex of a cone face lies within the band of the cone's axis
    /// but definitely off its apex: its tangent plane there is read
    /// ill-conditioned, so the face's corner at the vertex does not read.
    VertexNearConeAxis {
        /// The vertex.
        vertex: VertexKey,
        /// The cone face.
        face: FaceKey,
        /// The band the axis's distance was read in.
        band: Band,
    },
    /// A vertex of a cone face lies within the band of the cone's axis
    /// ([`crate::face_normal::cone_point`] escalated): whether the
    /// face has a tangent plane there or is at its apex is undecided.
    ApexUndecided {
        /// The vertex.
        vertex: VertexKey,
        /// The cone face.
        face: FaceKey,
        /// The escalation.
        diag: Indeterminate,
    },
    /// A sector's bounding chord has **no finite length**: its
    /// components overflow the norm (past ~1e154), or one of them is
    /// not a number. Distinct from
    /// [`SplitReduceError::SliverSector`] on purpose — nothing about
    /// this is a band question, and no tolerance lever reaches it.
    NonFiniteSectorChord {
        /// The vertex being classified.
        vertex: VertexKey,
        /// The sector's face.
        face: FaceKey,
    },
    /// A sector's bounding chord has a length that **underflowed out
    /// of the format**: its components are too small for the norm to
    /// hold (below ~1e-162 at `f64`), so it measures exactly zero while
    /// still naming a direction. Distinct from
    /// [`SplitReduceError::SliverSector`] on purpose — the chord is
    /// not a sliver and no tolerance lever reaches it, because the
    /// squared norm is zero at every eps.
    UnderflowedSectorChord {
        /// The vertex being classified.
        vertex: VertexKey,
        /// The sector's face.
        face: FaceKey,
    },
    /// Two cyclically-consecutive entries remained ON after rule (a) —
    /// the "no consecutive ONs" invariant failed. For a planar operand
    /// this means a coplanar sector escaped the gate (documented
    /// invariant, checked loudly rather than assumed). A conic's
    /// in-plane departure reads one order down first
    /// ([`geom_brep::conic_bend_side`]: an arc grazing the plane
    /// classifies by which side it bends to), so reaching this refusal
    /// on a conic boundary means a whole conic edge lay within the band
    /// of the plane (an undecided bend escalates upstream instead).
    ConsecutiveOnSectors {
        /// The ON vertex whose neighborhood violated the invariant.
        vertex: VertexKey,
    },
    /// The vertex [`classify_neighborhood`] was asked about does not
    /// resolve in the body.
    StaleVertex {
        /// The caller's vertex.
        vertex: VertexKey,
    },
    /// The vertex is a lone vertex: no edge leaves it, so it has no
    /// neighborhood to classify.
    LoneVertex {
        /// The lone vertex.
        vertex: VertexKey,
    },
    /// An edge leaving the vertex [`classify_neighborhood`] was asked
    /// about has no carrier: a sector is read off its edge's carrier, and
    /// this edge has none. The pipeline never hands it one (the
    /// finished-body gate runs tier 2 first); a caller of the public read
    /// over a mid-surgery body can.
    NoCarrierAtVertex {
        /// The caller's vertex.
        vertex: VertexKey,
        /// The null edge leaving it.
        edge: EdgeKey,
    },
    /// The side map [`classify_neighborhood`] was handed holds no
    /// verdict for a vertex its neighborhood reaches.
    UnrecordedSide {
        /// The vertex with no verdict.
        vertex: VertexKey,
    },
    /// A face whose boundary gives no reach from below
    /// (`cover::boundary_reach_below_past_scaffolding`), so nothing levers
    /// a definite tilt of the split plane against it: a loop of it is a
    /// lone vertex, or no edge of it holds a curve.
    FaceReachUnread {
        /// The face.
        face: FaceKey,
        /// Why its boundary gives no reach.
        why: crate::cover::BoundaryReachUnread,
    },
    /// A face with no cover (`topo::face_cover`), so no finite lever arm
    /// meters a predicate across it: a ruled face whose outer loop is a
    /// lone vertex, a carrier with no region, or a boundary edge with no
    /// cover (a gap of null scaffolding among them).
    UncoveredFace {
        /// The face.
        face: FaceKey,
        /// Why it has no cover.
        why: crate::cover::FaceUncovered,
    },
    /// A face at the vertex has no surface yet (its slot is pending), so
    /// its sector has no carrier to read. A finished body carries no
    /// such face; [`classify_neighborhood`] is public and takes any
    /// body, and the split's carrier gate reads every face first.
    PendingFace {
        /// The face.
        face: FaceKey,
    },
    /// `split_edge` refused while inserting the crossing vertex on an
    /// edge whose endpoints straddle the plane — typically the
    /// certification lane's `ResidualExceeded` re-certifying the
    /// children of a large-coordinate crossing at a strict ε row. The
    /// inner typed error is nested whole; this variant only adds the
    /// crossing site.
    CrossingInsertion {
        /// The straddling edge being split.
        edge: EdgeKey,
        /// Its endpoint vertices (the strictly Above/Below pair).
        endpoints: (VertexKey, VertexKey),
        /// The underlying Euler refusal, untouched (boxed: it is the
        /// largest payload any split refusal carries).
        source: Box<EulerOpError>,
    },
    /// An underlying Euler operation refused (`split_edge` includes the
    /// certified-interiority refusals and escalations).
    Euler(EulerOpError),
    /// The crossing insertion's edge division list refused a row where
    /// a split added it ([`crate::lineage::EdgeSplits`]): a
    /// kernel defect, since each split records the piece it just
    /// minted.
    LineageRow(crate::lineage::RowRefusal),
}

/// **How the reading a [`SplitReduceError::SliverSector`] refuses
/// stands**, which its ending follows from (D4 ¶1 (i)): every arm ends
/// in the split's lever, read at the operation, and a margin that could
/// not be read adds its note.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SectorReading {
    /// A sector predicate's escalation: its margin in the band or
    /// unreadable, or a gate's rejection of the sign it decided
    /// ([`geom_core::MarginDiag::rejected_sign`]).
    Escalated(Indeterminate),
    /// A wall the plane grazes holds its material across from the edges
    /// beside it in the vertex's cycle: the wall's outward normal over its
    /// face extent and those edges' own sides, decided apart.
    GrazeAgainstNeighbours {
        /// The sense margin the wall's material side was decided on.
        margin: MarginDiag,
    },
    /// At a smooth edge in the plane, one face reads the plane tangent
    /// over its own face extent and the other reads it clear over its own:
    /// two decided readings of the plane's tilt, over two arms, that
    /// disagree.
    SmoothEdgeDisagrees(TangencyReadings),
}

/// The two decided readings a [`SectorReading::SmoothEdgeDisagrees`]
/// holds: `SplitFaceRead::Coplanar`'s sine margins, each over its face's
/// extent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TangencyReadings {
    /// The grazed face's, decided zero.
    pub tangent: MarginDiag,
    /// The other face's, decided past the band.
    pub clear: MarginDiag,
    /// The band both were decided against.
    pub band: Band,
}

impl SectorReading {
    /// The refused arm the shared table reads this reading as.
    #[must_use]
    pub fn arm(&self) -> RefusedArm<'_> {
        match self {
            Self::Escalated(diag) => RefusedArm::Undecided(diag),
            Self::GrazeAgainstNeighbours { margin } => RefusedArm::SignCertain(Some(*margin)),
            Self::SmoothEdgeDisagrees(TangencyReadings { clear, .. }) => {
                RefusedArm::SignCertain(Some(*clear))
            }
        }
    }

    /// The one ending a refusal of this reading carries.
    #[must_use]
    pub fn ending(&self) -> String {
        LeverOnly {
            lever: SPLIT_COINCIDENCE_RECOURSE,
        }
        // reads-at: build — the split's coincidence lever, read at the split's build
        .recourse(self.arm(), Reading::Build)
    }
}

impl core::fmt::Display for SectorReading {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Escalated(diag) => diag.payload().fmt(f),
            Self::GrazeAgainstNeighbours { margin } => write!(
                f,
                "a wall the plane grazes holds its material across from the edges beside it \
                 (margin {margin:e})"
            ),
            Self::SmoothEdgeDisagrees(TangencyReadings { tangent, clear, .. }) => write!(
                f,
                "the faces at a smooth edge in the plane read it tangent (margin {tangent:e}) and \
                 clear (margin {clear:e}), each over its own extent"
            ),
        }
    }
}

impl From<BandError> for SplitReduceError {
    fn from(e: BandError) -> Self {
        Self::Band(e)
    }
}

impl From<EulerOpError> for SplitReduceError {
    fn from(e: EulerOpError) -> Self {
        Self::Euler(e.from_driver())
    }
}

/// The recourse a split's escalations carry: a split takes no
/// declarations, so its plane is the first lever.
pub(in crate::splitting) use geom_core::SPLIT_PLANE_RECOURSE as SPLIT_COINCIDENCE_RECOURSE;

/// What a vertex read in band of the split plane leaves undecided.
const VERTEX_ON_PLANE: &str = "whether a vertex lies on the split plane";

/// A vertex, or an edge's end there, read in band of the split plane, in
/// words, with the vertex's lever.
fn vertex_undecided(diag: &Indeterminate) -> impl core::fmt::Display + '_ {
    diag.undecided(
        VERTEX_ON_PLANE,
        diag.lever_ending(SPLIT_COINCIDENCE_RECOURSE),
    )
}

impl SplitReduceError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use core::fmt::Display as _;
        use geom_core::RANGE_ENDING;
        match self {
            Self::Band(e) => write!(f, "{e}"),
            Self::CurvedBooleanUnsupported { kind, .. } => write!(
                f,
                "the split plane may meet {}, and the split cannot cut such a face yet. \
                 Recourse: move the split plane clear of that face's bounding box",
                match kind {
                    geom::SurfaceKind::Approx => "an approximated spline face",
                    geom::SurfaceKind::Cone => "a cone face",
                    geom::SurfaceKind::Sphere => "a sphere face",
                    geom::SurfaceKind::EllipticCylinder => "an elliptic cylinder face",
                    geom::SurfaceKind::Spheroid => "a spheroid face",
                    geom::SurfaceKind::Torus => "a torus face",
                    geom::SurfaceKind::Spindle => "a spindle face",
                    geom::SurfaceKind::Plane => "a plane face",
                    geom::SurfaceKind::Cylinder => "a cylinder face",
                    geom::SurfaceKind::Nurbs => "a spline (NURBS) face",
                }
            ),
            // The fault's routing is the Boolean's too: a crossing
            // decision ends as that decision does, and a coincidence
            // between the plane and the conic takes the split's levers,
            // since a split takes no declaration.
            Self::CrossingEscalated { fault, .. } => {
                let reading = window_reading(*fault);
                let undecided = |diag: Indeterminate, ending, f: &mut core::fmt::Formatter<'_>| {
                    geom_brep::recourse::undecided_at(&diag, reading.subject(), ending).fmt(f)
                };
                match (fault.diag(), reading) {
                    (Some(diag), CrossingReading::End) => vertex_undecided(&diag).fmt(f),
                    // The coincidence lever is the same at every door; a
                    // crossing decision's ending is read at this one.
                    (Some(diag), CrossingReading::Pose(_)) => {
                        let lever = geom_core::lever_recourse(SPLIT_COINCIDENCE_RECOURSE, None);
                        undecided(diag, Some(lever), f)
                    }
                    (Some(diag), CrossingReading::Crossing(decision)) => {
                        undecided(diag, at.map(|at| decision.ending_of(&diag, at)), f)
                    }
                    (_, CrossingReading::Fault(readings)) => {
                        write!(f, "{}: {readings}", reading.subject())?;
                        geom_brep::recourse::defect_ended(f, at)
                    }
                    (
                        _,
                        CrossingReading::Pose(_)
                        | CrossingReading::Crossing(_)
                        | CrossingReading::End
                        | CrossingReading::Unread,
                    ) => {
                        write!(f, "{} could not be read", reading.subject())?;
                        match at {
                            Some(_) => write!(
                                f,
                                ". {}",
                                geom_core::lever_recourse(SPLIT_COINCIDENCE_RECOURSE, None)
                            ),
                            None => Ok(()),
                        }
                    }
                }
            }
            Self::WallSection { why, .. } => why.write(f, at),
            Self::SideSpent { at: spline, out } => write!(
                f,
                "whether the body is all on one side of the split plane is not decided at \
                 {spline}: {out}. {}",
                geom_core::KERNEL_LIMIT_RECOURSE
            ),
            Self::TangencyUnsupported { .. } => write!(
                f,
                "the split plane is tangent to a curved face at a vertex, and a tangent \
                 cut is not supported yet. Recourse: move the split plane off the tangency"
            ),
            Self::KnifeEdge(k) => write!(f, "{k}"),
            Self::SliverVertex { diag, .. } => vertex_undecided(diag).fmt(f),
            Self::SliverSection { diag, .. } => diag
                .undecided(
                    if diag.predicate == VertexSectionRead::Side.erased() {
                        "whether a vertex on the split plane lies on the section that plane \
                         cuts in a face at the vertex"
                    } else {
                        "whether the split plane is tangent at a vertex to a face it cuts there"
                    },
                    diag.ending(SPLIT_COINCIDENCE_RECOURSE),
                )
                .fmt(f),
            Self::SliverSector { reading, .. } => write!(
                f,
                concat!(
                    geom_core::undecided!(
                        "which side of the split plane a face leaves a vertex on",
                        payload
                    ),
                    ". {}"
                ),
                reading,
                reading.ending()
            ),
            Self::SectionGermsEscalated { reading, diag, .. } => match reading {
                SectionGermReading::Line => write!(
                    f,
                    "a face round a vertex lies too nearly in the split plane to say where \
                     the plane leaves it ({}). Recourse: {SPLIT_COINCIDENCE_RECOURSE}",
                    diag.payload()
                ),
                SectionGermReading::Order => write!(
                    f,
                    "where the split plane leaves two faces round a vertex is too close to \
                     order ({}). Recourse: {SPLIT_COINCIDENCE_RECOURSE}",
                    diag.payload()
                ),
            },
            Self::SectionGermsUnordered { fault, .. } => {
                let what = match fault {
                    SectionGermFault::NoLine => {
                        "a face round a vertex leaves the split plane along no line"
                    }
                    SectionGermFault::Coincident => {
                        "the split plane leaves two faces round a vertex along one direction, \
                         curving alike off it"
                    }
                    SectionGermFault::Singular => {
                        "the split plane leaves two faces round a vertex along one direction, \
                         and one face has no curvature to read there"
                    }
                    SectionGermFault::Alternation => {
                        "material and gap do not alternate round a vertex in the split plane"
                    }
                    SectionGermFault::Crossing => {
                        "the corners of the section round a vertex cross one another"
                    }
                };
                write!(f, "{what}. Recourse: {SPLIT_COINCIDENCE_RECOURSE}")
            }
            Self::ApexSection { reading, .. } => {
                let what = reading.what();
                write!(
                    f,
                    "the split plane passes through the tip of a cone, and {what}. Recourse: \
                     {SPLIT_COINCIDENCE_RECOURSE}"
                )
            }
            Self::VertexNearConeAxis { .. } => write!(
                f,
                "a corner of a cone face lies so near the cone's tip that the face's \
                 direction there cannot be read at this tolerance. Recourse: move the plane \
                 or the solid so the corner lies clear of the cone's tip, or tighten the \
                 tolerance"
            ),
            Self::ApexUndecided { diag, .. } => write!(
                f,
                "a corner of a cone face lies too near the cone's axis to say whether it is \
                 the cone's tip ({}). Recourse: {SPLIT_COINCIDENCE_RECOURSE}",
                diag.payload()
            ),
            Self::NonFiniteSectorChord { .. } => write!(
                f,
                "a chord at a vertex has no finite length (a component overflows the norm \
                 or is not a number). {RANGE_ENDING}"
            ),
            Self::UnderflowedSectorChord { .. } => write!(
                f,
                "a chord at a vertex has a length that underflows to zero. \
                 {RANGE_ENDING}"
            ),
            Self::ConsecutiveOnSectors { vertex } => write!(
                f,
                "consecutive on-plane sectors survived at vertex {vertex}, which the \
                 coplanar gate rules out (kernel bug)"
            ),
            Self::StaleVertex { vertex } => {
                write!(f, "vertex {vertex} does not resolve in this body")
            }
            Self::LoneVertex { vertex } => write!(
                f,
                "vertex {vertex} is a lone vertex, with no neighborhood to classify"
            ),
            Self::NoCarrierAtVertex { vertex, edge } => write!(
                f,
                "null edge {edge} leaves vertex {vertex}, and a neighborhood is read off \
                 carriers a null edge does not have"
            ),
            Self::UnrecordedSide { vertex } => write!(
                f,
                "the side map holds no verdict for vertex {vertex}, which the neighborhood \
                 reaches"
            ),
            Self::FaceReachUnread { face, why } => write!(
                f,
                "face {face}'s boundary gives no reach from below ({why}), so no extent to \
                 meter a definite tilt of the split plane across. {}",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING
            ),
            Self::UncoveredFace { face, why } => write!(
                f,
                "face {face} has no cover ({why}), so no extent to meter a predicate across"
            ),
            Self::PendingFace { .. } => write!(
                f,
                "a face of the body has no surface yet, so its sector has no carrier to read: \
                 {}. {}",
                geom_brep::PENDING_SURFACE,
                crate::pcurves::PENDING_SURFACE_RECOURSE
            ),
            Self::CrossingInsertion {
                edge,
                endpoints: (u, v),
                source,
            } => write!(
                f,
                "inserting the plane crossing on edge {edge} (endpoints {u}/{v}) \
                 refused: {}",
                geom_brep::recourse::read_at(source.as_ref(), at)
            ),
            Self::Euler(e) => write!(
                f,
                "an Euler operation refused: {}",
                geom_brep::recourse::read_at(e, at)
            ),
            Self::LineageRow(refusal) => write!(
                f,
                "{}. {}",
                refusal.refused_by("split"),
                geom_core::KERNEL_DEFECT_ENDING
            ),
        }
    }
}

geom_brep::ended_by_write!(SplitReduceError);

impl std::error::Error for SplitReduceError {}

/// The non-mutating prefix of the reduction — the finished-body gate,
/// the carrier gate and the cached vertex sweep — exposed so classification
/// ([`classify_neighborhood`]) can be inspected/reviewed independently
/// of surgery. Returns the per-vertex side cache and the ON set of the
/// body **as given** (crossing vertices only exist after
/// [`split_reduce`] inserts them).
///
/// # Errors
///
/// As the corresponding [`split_reduce`] stages.
pub fn vertex_sides<F: crate::FinishedBody>(
    body: &F,
    plane: &SplitPlane<F::Scalar>,
    tol: Tol,
) -> Result<(SecondaryMap<VertexKey, PlaneSide>, Vec<VertexKey>), SplitReduceError>
where
    F::Scalar: geom_core::Decide,
{
    carrier_gate_and_sides(body, plane, tol)
}

/// [`vertex_sides`] behind the finished-body gate.
pub(in crate::splitting) fn carrier_gate_and_sides<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    tol: Tol,
) -> Result<(SecondaryMap<VertexKey, PlaneSide>, Vec<VertexKey>), SplitReduceError> {
    let band = geom_core::Band::linear(tol)?;
    classify::carrier_gate(body, plane, band)?;
    classify::classify_vertices(body, plane, band).map(|(sides, on, _)| (sides, on))
}

/// **`split_reduce`** — the reduction + neighborhood-classification
/// half of plane splitting (module docs for the pipeline). Functional:
/// `operand` is cloned and never touched; the annotated clone comes
/// back inside [`SplitReduction`].
///
/// Determinism (D9): vertex and edge sweeps run in arena slot order;
/// ON vertices are processed in discovery order; null-edge worklists
/// execute in entry order — no hash iteration anywhere.
///
/// # Errors
///
/// [`SplitReduceError`] — see each variant; the first failure wins and
/// the operand is never mutated (the clone is dropped).
pub fn split_reduce<F: crate::FinishedBody>(
    operand: &F,
    plane: &SplitPlane<F::Scalar>,
    tol: Tol,
) -> Result<SplitReduction<F::Scalar>, SplitReduceError>
where
    F::Scalar: geom_core::Decide,
{
    reduce(operand, plane, tol)
}

/// [`split_reduce`]'s pipeline over a body.
pub(in crate::splitting) fn reduce<T: geom_core::Decide + crate::props::AtRestPolicy>(
    operand: &Body<T>,
    plane: &SplitPlane<T>,
    tol: Tol,
) -> Result<SplitReduction<T>, SplitReduceError> {
    let band = geom_core::Band::linear(tol)?;
    // The crossing insertion and the null-edge insertion are this
    // door's operator sequence; tier 1 is paid once, over the reduced
    // body, rather than once per operator (`crate::surgery`). The
    // guard owns the borrow, so a refusal on the way closes the scope
    // by dropping it.
    let mut reduced = operand.clone();
    let mut body = reduced.begin_surgery();

    classify::carrier_gate(&body, plane, band)?;
    let offsets = classify::vertex_offsets(&body, plane, band)?;
    if let Some(side) = classify::on_one_side(&body, plane, &offsets, band)? {
        body.sweep_and_close();
        return Ok(SplitReduction::uncut(reduced, plane, side, offsets));
    }
    let tips = crate::sector_shape::SlitTips::of(&body);
    let (mut sides, mut on_vertices, on_margins, on_plane) =
        classify::classify_vertices_margined(&body, plane, offsets, &tips, band)?;
    let read = (&mut sides, &mut on_vertices, &on_plane);
    let classify::CrossingSplits {
        pieces: edge_pieces,
        lies,
    } = classify::insert_crossings(&mut body, plane, read, tol)?;

    let mut null_edges = Vec::new();
    let mut section_germs = SecondaryMap::new();
    let mut coincidences = Vec::new();
    let mut one_run = Vec::new();
    for &v in &on_vertices {
        let hood = neighborhood::classify(&body, plane, &sides, v, &tips, band)?;
        let runs = crate::star::runs(&hood.moved());
        // An operand vertex decided ON whose neighbourhood leaves two or
        // more runs on a side: pieces of the solid touch there. A
        // crossing's vertex was minted on the plane, so no margin
        // decided it. One run is a cut, not a touch, unless its side's
        // section face runs on round it, which the finish reads
        // (`finish::Sides::minted_contacts`).
        match (runs.len() >= 2, on_margins.get(v)) {
            (true, Some(&margin)) => {
                split_on_row(&mut coincidences, v, margin);
            }
            (false, Some(&margin)) => one_run.push((v, margin)),
            (_, None) => {}
        }
        let hood = insert::Neighborhood {
            vertex: v,
            star: &hood.star,
            entries: &hood.entries,
            classes: &hood.classes,
            in_plane: &hood.in_plane,
            reaches: &hood.reaches,
        };
        insert::insert_null_edges(
            &mut body,
            plane,
            &hood,
            &mut sides,
            &mut null_edges,
            &mut section_germs,
            band,
        )?;
    }

    let wall_runs = wall_runs::read(&body, plane, &null_edges, &section_germs, band)?;

    body.sweep_and_close();
    Ok(SplitReduction {
        body: reduced,
        plane: *plane,
        sides,
        on_vertices,
        whole: None,
        null_edges,
        section_germs,
        wall_runs,
        coincidences: ReducedRows {
            rows: coincidences,
            on_margins,
            lies,
            one_run,
        },
        edge_pieces,
    })
}

/// Typed failure of the public [`split`] op (and [`plane_section`]):
/// each stage's errors pass through whole.
#[derive(Debug, Clone)]
pub enum SplitError {
    /// The reduction/classification stage refused (M3 PR 2's typed
    /// surface, unchanged).
    Reduce(SplitReduceError),
    /// The joining stage refused (incl. the degenerate one-sided
    /// tangency section).
    Join(JoinError),
    /// The finish stage refused (incl. the degenerate-component net).
    Finish(SplitFinishError),
    /// A side could not be sorted into solids ([`crate::pieces`]): the
    /// piece a shell of it belongs to could not be read.
    Pieces(crate::pieces::PieceSortError),
}

impl From<SplitReduceError> for SplitError {
    fn from(e: SplitReduceError) -> Self {
        Self::Reduce(e)
    }
}

impl From<JoinError> for SplitError {
    fn from(e: JoinError) -> Self {
        Self::Join(e)
    }
}

impl From<SplitFinishError> for SplitError {
    fn from(e: SplitFinishError) -> Self {
        Self::Finish(e)
    }
}

impl SplitError {
    /// The knife edge this refusal names, whichever stage raised it.
    #[must_use]
    pub fn knife_edge(&self) -> Option<&KnifeEdge> {
        match self {
            Self::Reduce(SplitReduceError::KnifeEdge(k))
            | Self::Finish(SplitFinishError::KnifeEdge(k)) => Some(k),
            _ => None,
        }
    }
}

// A stage that names itself is not re-named here: `split_reduce`,
// `split join` and `split finish` each lead with their own stage, so a
// prefix would only stutter once this error is forwarded — the node
// layer prefixes again, and so does the binding.
impl SplitError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use geom_brep::recourse::read_at;
        match self {
            Self::Reduce(e) => write!(f, "{}", read_at(e, at)),
            Self::Join(e) => write!(f, "{}", read_at(e, at)),
            Self::Finish(e) => write!(f, "{}", read_at(e, at)),
            Self::Pieces(e) => write!(
                f,
                "a side of the split could not be sorted into solids: {}",
                read_at(e, at)
            ),
        }
    }
}

geom_brep::ended_by_write!(SplitError);

impl std::error::Error for SplitError {}

/// Runs reduce + join on a scratch clone, returning the joined
/// reduction and the completed sections (shared prefix of [`split`]
/// and [`plane_section`]).
pub(in crate::splitting) fn split_scratch<T: geom_core::Decide + crate::props::AtRestPolicy>(
    operand: &Body<T>,
    plane: &SplitPlane<T>,
    tol: Tol,
) -> Result<
    (
        SplitReduction<T>,
        Vec<join::CompletedSection>,
        join::JoinRows,
    ),
    SplitError,
> {
    let band = geom_core::Band::linear(tol).map_err(SplitReduceError::from)?;
    let mut red = reduce(operand, plane, tol)?;
    // The section join carves the reduced body through the Euler
    // operators; one scope, one sweep at the end of the phase.
    //
    // **Guardless, and this is one of the two sites where it has to
    // be.** A `Surgery` would borrow `red.body` for the scope's whole
    // span, and the next line hands `split_connect` the WHOLE
    // reduction — the sides table, the null-edge records and the body
    // together — so the guard and the call cannot both exist.
    // `red` is a local of this function and the failure path drops it,
    // which is what makes an early `?` between the two lines harmless.
    red.body.enter_surgery();
    let connected = join::split_connect(&mut red, band, tol).map_err(|refused| {
        // A crossing that nothing pairs with, or a section of no area, beside a side
        // that lies in the plane by its shortness, or an edge that bends back to it
        // within the band: which side the material is on there is what was not read.
        let among = match refused {
            JoinError::UnpairedCrossings { face, .. } => Some(face),
            JoinError::DegenerateSection { .. } | JoinError::PartedCrossings { .. } => None,
            _ => return refused.into(),
        };
        let asked = |_, faces: [_; 2]| among.is_none_or(|face| faces.contains(&face));
        neighborhood::short_side(operand, plane, &red.sides, asked, band)
            .or_else(|| {
                classify::leaves_past_the_band(operand, plane, &red.sides, among?, band).err()
            })
            .map_or_else(|| refused.into(), SplitError::Reduce)
    });
    let (completed, rows) = connected?;
    red.body.leave_surgery_and_sweep();
    Ok((red, completed, rows))
}

/// **The direct split run through its join**: the scratch body as the
/// join leaves it, every null edge killed, before the finish. Test
/// vocabulary (`topo::test_support`), for the rows
/// that read the rows a face carries at that point.
///
/// # Errors
///
/// The reduction's or the join's refusal.
#[cfg(any(test, feature = "test-support"))]
pub(in crate::splitting) fn through_the_join<T: geom_core::Decide + crate::props::AtRestPolicy>(
    operand: &T::Finished,
    plane: &SplitPlane<T>,
    tol: Tol,
) -> Result<Body<T>, SplitError> {
    Ok(split_scratch(operand, plane, tol)?.0.body)
}

/// **`split`** — plane-splitting of a solid (ch. 14 end to end):
/// reduce ([`split_reduce`]) → join (`splitconnect`) → finish
/// (`splitfinish`), composed functionally. The operand is never
/// touched; both sides come back as independent bodies
/// ([`SplitResult`]), with a side the plane misses entirely as the
/// typed [`SplitPart::Empty`] (never an empty body value).
///
/// Each side ends with maximal faces, except where a recorded skip
/// ([`SplitNaming::merge_skipped`]) leaves a curved run unglued, and
/// maximal edges: an operand face lying IN the plane and the section
/// faces beside it are one face, its merge recorded in
/// [`SplitNaming::merge_groups`].
///
/// Determinism (D9): every stage sweeps in arena/list order —
/// byte-identical replay is pinned by test.
///
/// # Pinches
///
/// At a vertex where pieces of one side meet (a **pinch**: pieces
/// meeting at a tip line, on either side of the plane or both), the
/// reduction keeps one vertex per piece round it on each side, the
/// tree of the section's corners there (`insert`), so each side's
/// pieces get their own copies and no section closes across another's
/// corner. Piece assignment does not depend on the plane's orientation:
/// `split(S, n)` is `split(S, −n)` with its sides swapped.
///
/// A plane grazing a curved wall makes no pinch: rule (b) lands a
/// convex graze with its material, and rule (a) refuses a concave one
/// in the reduction ([`SplitReduceError::KnifeEdge`]). The result's
/// section-face normals follow this call's plane (above face m = −n,
/// below face m = +n).
///
/// **The operand is a finished body** ([`crate::AtRestPolicy::Finished`]),
/// read for nothing it promises again.
///
/// # Panics
///
/// On a kernel bug: an edge the body stores, re-minted or restated on its
/// own carrier and interval, whose span or winding reads certainly
/// refused at the run's band.
///
/// # Errors
///
/// [`SplitError`], each stage's typed refusals passed through whole (no
/// degenerate body is ever emitted). Each side is gated at tier 2
/// ([`SplitFinishError::ResultInvalid`]) and, as sorted into its
/// solids, finished at its scalar ([`crate::AtRestPolicy::finish`], the
/// gate the Boolean's result passes; [`SplitFinishError::ResultNotAtRest`]
/// carries every finding, and [`SplitFinishError::ResultEscalated`] a
/// refusal every finding of which is the census reading a record of the
/// side in band). So at a certifying scalar no side is returned
/// that [`crate::validate_geometric`] refuses. A pinch side's pieces
/// touching at a vertex need no contact record, since their copies of
/// the pinched vertex share its point key, and the ON verdict that
/// pinched them is in [`SplitResult::coincidences`]. An operand vertex
/// decided ON with one run on its side, which that side's section face
/// runs on round (a pit's apex), is recorded on it, a vertex–face record
/// citing its ON row. Two copies the
/// cut makes of one operand edge lying in the plane on one side (a
/// slit's or a ring's two edges, straight or curved, or two pieces'
/// along it) are recorded on that side, an edge–edge record citing that
/// edge's ON row there ([`crate::DecisionSite::SplitOn`]). Where the cut
/// crosses two line edges that are one segment (their ends on one pair
/// of point keys), its two crossings share one point key too.
pub fn split<F: crate::FinishedBody>(
    operand: &F,
    plane: &SplitPlane<F::Scalar>,
    tol: Tol,
) -> Result<SplitResult<F::Scalar>, SplitError>
where
    F::Scalar: geom_core::Decide,
{
    let band = geom_core::Band::linear(tol).map_err(SplitReduceError::from)?;
    let records = crate::FinishedBody::records(operand);
    // The pipeline reads the operand as one solid; its pieces are kept
    // apart by the solid each shell lies in.
    let solids = OperandSolids::of(operand);
    let pieces: &Body<F::Scalar> = operand;
    let flat;
    let operand: &Body<F::Scalar> = if solids.is_some() {
        let mut body = Body::clone(operand);
        body.merge_all_solids()
            .map_err(|e| SplitError::Finish(finish::SplitFinishError::from(e)))?;
        flat = body;
        &flat
    } else {
        operand
    };
    let (above, below, naming, mut coincidences, mints) =
        split_direct(operand, plane, solids.as_ref(), tol)?.into_parts();
    let [above, below] = [above, below].map(|part| match part {
        finish::RawPart::Body(body) => Some(body),
        finish::RawPart::Empty => None,
    });
    let [above_descent, below_descent] = match &solids {
        Some(solids) => solids
            .descent(operand, above.as_ref(), below.as_ref(), &naming)
            .map_err(SplitError::Pieces)?
            .map(Some),
        None => [None, None],
    };
    // Each side sorted into its pieces.
    let sorted =
        |side, part: Option<Body<F::Scalar>>, descent: Option<BTreeMap<ShellKey, SolidKey>>| {
            let Some(mut body) = part else {
                return Ok(None);
            };
            // The sort reads stored rows on a spline face, which no
            // closed-form lift derives, so it reads them completed. A
            // face completion leaves short is the finish's to report, as
            // at the Boolean's gate: the side answers with the finish's
            // finding set, sorted where the sort reads it whole.
            let not_at_rest =
                |findings| SplitError::from(SplitFinishError::ResultNotAtRest { side, findings });
            // Every shell the sort reads is one the descent named: the
            // completion mints none.
            let of = descent.as_ref().map(|descent| {
                move |shell| {
                    *descent.get(&shell).unwrap_or_else(|| {
                        unreachable!("the descent names every shell of the side ({shell:?})")
                    })
                }
            });
            // No record is handed: the operand's records are carried to
            // the sides below, once both are sorted, so a side refused
            // here answers without what its carry would have found
            // (`work/embed/a-split-sides-refused-finding-set-leaves-out-its-carried-records.md`).
            crate::finish::fed(&mut body, None, tol, |body| {
                crate::pieces::sort_into_pieces(
                    body,
                    band,
                    tol,
                    <F::Scalar as crate::props::AtRestPolicy>::quad_lane(),
                    None,
                    of.as_ref().map(|of| of as crate::pieces::Descent<'_>),
                )
            })
            .map_err(|fed| match fed {
                crate::finish::Fed::NotFinished(findings) => not_at_rest(findings),
                crate::finish::Fed::Read(e) => SplitError::Pieces(e),
            })?;
            Ok::<_, SplitError>(Some(body))
        };
    let (above, below) = (
        sorted(PlaneSide::Above, above, above_descent)?,
        sorted(PlaneSide::Below, below, below_descent)?,
    );
    // The split's lineage, stated once over both sides.
    let sides = finish::Sides::of(above.as_ref(), below.as_ref(), &naming);
    // Every cell each side holds is one the split's lineage states.
    sides
        .accounted(operand)
        .map_err(|desync| SplitError::from(SplitFinishError::Desync(desync)))?;
    // The operand's records ride each side through the split's lineage,
    // a record the cut parts across the cut retired, and each side's gate
    // confirms what landed on it.
    let carried = sides
        .carried_across(
            records,
            band,
            <F::Scalar as crate::props::AtRestPolicy>::region_lane(),
        )
        .map_err(|refusal| SplitError::from(SplitFinishError::Carry { refusal }))?;
    // What the split minted on the plane, each recorded on the side
    // holding it, citing the operand cell's ON row.
    let minted = sides.minted_contacts(&mints, &mut coincidences, band)?;
    let lineage = sides.lineage().clone();
    drop(sides);
    // Each side's gate reads the cells the cut made on it once against
    // the side's other pieces. Its rows follow the split's own, the above
    // side's first.
    let at_rest = |side, part: Option<Body<F::Scalar>>, records, minted, rows: usize| {
        let Some(body) = part else {
            return Ok((finish::SplitPart::Empty, crate::MadeRead::default()));
        };
        let made = crate::Made::of(pieces, &lineage, &body, rows, crate::AddedMaterial::Nothing);
        let built = crate::Built::of(body).recording(records).recording(minted);
        <F::Scalar as crate::props::AtRestPolicy>::finish_made(built, &made, tol)
            .map(|crate::FinishedMade { body, read }| (finish::SplitPart::Body(body), read))
            .map_err(|findings| SplitError::from(SplitFinishError::at_rest(side, findings)))
    };
    let own = coincidences.len();
    let (above, above_made) = at_rest(PlaneSide::Above, above, carried.above, minted.above, own)?;
    let (below, below_made) = at_rest(
        PlaneSide::Below,
        below,
        carried.below,
        minted.below,
        own + above_made.rows.len(),
    )?;
    Ok(SplitResult {
        above,
        below,
        naming,
        coincidences,
        made: [above_made, below_made],
    })
}

/// **The operand's solids**, for an operand holding two or more: the
/// solid each of its shells lies in. The pipeline reads such an operand
/// as one solid; these keep its solids apart as separate pieces (DESIGN
/// `[operations.operators]`: a split over an assembly acts on its
/// pieces), in the section nesting ([`section_loops::may_hold`]) and in
/// each side's piece sort ([`Self::descent`]).
pub(in crate::splitting) struct OperandSolids(BTreeMap<ShellKey, SolidKey>);

impl OperandSolids {
    /// `operand`'s solids, or `None` for an operand of one solid.
    fn of<T: Real>(operand: &Body<T>) -> Option<Self> {
        operand.solids().nth(1)?;
        Some(Self(
            operand
                .shells()
                .map(|(k, shell)| (k, shell.solid))
                .collect(),
        ))
    }

    /// The operand solid loop `l` of the split's working body lies in.
    /// Every shell before the distribution is one of the operand's: the
    /// split mints shells only when it parts them (`movefac`).
    ///
    /// # Errors
    ///
    /// The loop or its face does not resolve.
    pub(in crate::splitting) fn of_loop<T: Real>(
        &self,
        body: &Body<T>,
        l: crate::entity::LoopKey,
    ) -> Result<SolidKey, crate::unresolved::Unresolved> {
        use crate::unresolved::Unresolved;
        let face = body
            .get_loop(l)
            .ok_or(Unresolved::Record(EntityId::Loop(l)))?
            .face;
        let shell = body
            .get_face(face)
            .ok_or(Unresolved::Record(EntityId::Face(face)))?
            .shell;
        Ok(*self.0.get(&shell).unwrap_or_else(|| {
            unreachable!("a shell of the split's working body is the operand's ({shell:?})")
        }))
    }

    /// **Which operand solid each shell of each side descends from**
    /// (`[above, below]`): the solid of every face of `operand` whose
    /// image, read through the split's lineage, is one of the shell's
    /// faces.
    ///
    /// # Errors
    ///
    /// [`crate::pieces::PieceSortError::Descent`] for a shell whose faces
    /// descend from two operand solids, which joins two pieces, or from
    /// none.
    fn descent<T: Real>(
        &self,
        operand: &Body<T>,
        above: Option<&Body<T>>,
        below: Option<&Body<T>>,
        naming: &finish::SplitNaming,
    ) -> Result<[BTreeMap<ShellKey, SolidKey>; 2], crate::pieces::PieceSortError> {
        let sides = finish::Sides::of(above, below, naming);
        let faces = operand.faces().map(|(face, data)| {
            let solid = *self.0.get(&data.shell).unwrap_or_else(|| {
                unreachable!("an operand face lies on an operand shell ({face:?})")
            });
            (face, solid)
        });
        let origins = crate::made::FaceOrigins::of(faces, sides.lineage());
        let side = |side: Option<&Body<T>>| {
            side.into_iter()
                .flat_map(Body::shells)
                .map(|(key, shell)| {
                    let named: Vec<SolidKey> = origins
                        .of_faces(shell.faces.iter().copied())
                        .into_iter()
                        .collect();
                    match named[..] {
                        [one] => Ok((key, one)),
                        _ => Err(crate::pieces::PieceSortError::Descent {
                            shell: key,
                            solids: named.len(),
                        }),
                    }
                })
                .collect::<Result<BTreeMap<_, _>, _>>()
        };
        Ok([side(above)?, side(below)?])
    }
}

/// [`finish::split_finish`] of `operand`'s cut by `plane`, naming the vertex where a
/// cell off its side ([`SplitFinishError::CellOffItsSide`]) is the pose's doing: the
/// section crosses a side that the plane holds between its two ends, and neither
/// reads the change ([`neighborhood::changes_between`]). Where every crossing of a
/// shell is such a one, nothing cuts it, and the join has nothing to refuse.
fn finish_cut<T: geom_core::Decide + crate::props::AtRestPolicy>(
    operand: &Body<T>,
    plane: &SplitPlane<T>,
    (red, completed, rows): (SplitReduction<T>, &[join::CompletedSection], join::JoinRows),
    solids: Option<&OperandSolids>,
    tol: Tol,
) -> Result<finish::RawSplit<T>, SplitError> {
    let band = geom_core::Band::linear(tol).map_err(SplitReduceError::from)?;
    let sides = red.sides.clone();
    finish::split_finish(red, completed, rows, solids, tol).map_err(|refused| {
        if !matches!(refused, SplitFinishError::CellOffItsSide { .. }) {
            return refused.into();
        }
        let asked = |ends, _| neighborhood::changes_between(operand, &sides, ends);
        neighborhood::short_side(operand, plane, &sides, asked, band)
            .map_or_else(|| refused.into(), SplitError::Reduce)
    })
}

/// One run of the split pipeline over an operand read as one solid.
fn split_direct<T: geom_core::Decide + crate::props::AtRestPolicy>(
    operand: &Body<T>,
    plane: &SplitPlane<T>,
    solids: Option<&OperandSolids>,
    tol: Tol,
) -> Result<finish::RawSplit<T>, SplitError> {
    let (red, completed, rows) = split_scratch(operand, plane, tol)?;
    let mut result = finish_cut(operand, plane, (red, &completed, rows), solids, tol)?;
    for (side, part) in [
        (PlaneSide::Above, &mut result.above),
        (PlaneSide::Below, &mut result.below),
    ] {
        if let finish::RawPart::Body(body) = part {
            crate::validate::validate_closed(body)
                .map_err(|errors| SplitFinishError::ResultInvalid { side, errors })?;
            section_cones::fuse_section_cones(body, side, &mut result.naming, tol)?;
            // On this run's own output: a refusal discards it.
            finish::end_maximal(body, side, &mut result.naming, plane.frame(), tol)?;
            // The side's tier-2 gate again, on the body as joined.
            crate::validate::validate_closed(body)
                .map_err(|errors| SplitFinishError::ResultInvalid { side, errors })?;
        }
    }
    Ok(result)
}

/// **A cell off its side keeps its own name where no edge is the cause.**
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod a_cell_off_its_side {
    use super::{PlaneSide, SplitError, SplitFinishError, finish_cut, split_scratch};
    use crate::test_support_fixtures::{prism, split_plane};
    use geom_core::{Point3, Tol, Vec3};

    /// A slab with a side 0.1 long that the plane holds by its shortness, and one
    /// corner's recorded side turned over after the join. The part it is in then
    /// holds a cell off its side, which is the kernel's fault and none of the short
    /// side's: the plane goes by the side, and does not cross it between its ends.
    /// Red where any short side in the body is taken for the cause.
    #[test]
    fn a_side_turned_over_is_refused_as_the_cell_that_it_is() {
        let tol = Tol::witness();
        let corners = [
            (0.0, 0.0),
            (0.1, 0.0),
            (20.0, -15.0),
            (20.0, 15.0),
            (0.0, 15.0),
        ];
        let body = prism::<f64>(&corners, 1.0, tol).body;
        let lean = Vec3::new(3.0 * tol.eps(), 5.0 * tol.eps(), 1.0);
        let plane = split_plane(Point3::new(0.0, 0.0, 1.0), lean.normalize(), tol);
        let run = |turned: bool| {
            let (mut red, completed, rows) = split_scratch(&body, &plane, tol).unwrap();
            if turned {
                let side = |v| red.sides.get(v) == Some(&PlaneSide::Above);
                let v = body.vertices().map(|(v, _)| v).find(|&v| side(v));
                red.sides
                    .insert(v.expect("a corner over the plane"), PlaneSide::Below);
            }
            finish_cut(&body, &plane, (red, &completed, rows), None, tol)
        };
        run(false).expect("the slab is cut");
        match run(true) {
            Err(SplitError::Finish(SplitFinishError::CellOffItsSide { .. })) => {}
            other => panic!("the cell is named: {:?}", other.map(|_| ())),
        }
    }
}

/// **The split accounts for every cell its sides hold.**
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod every_cell_accounted {
    use super::finish::{FinishDesync, Sides};
    use super::split_direct;
    use crate::Cell;
    use crate::test_support_fixtures::{
        FaceGeometry, describe_as_intersections, prism_ops, split_plane,
    };
    use geom_core::{Point3, Tol, Vec3};

    /// The unit cube cut along the diagonal plane `x = y`, through its
    /// two vertical edges there: each edge's two faces leave to opposite
    /// sides, so one side keeps it and the join mints a copy of it on the
    /// other. Every cell either side holds is accounted for; with any one
    /// copy row dropped, that copy is no cell the lineage names (a copy
    /// is stated by its row alone, never as a cell minted in a face's
    /// division), and the check refuses it. Red where the check passes a
    /// side whatever its lineage says, or where a division names a copy.
    #[test]
    fn a_side_holding_a_copy_no_row_states_refuses() {
        let tol = Tol::witness();
        let mut cube = crate::Body::<f64>::new();
        prism_ops(
            &mut cube,
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            (0.0, 1.0),
            Point3::new,
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut cube, tol);
        let plane = split_plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, -1.0, 0.0), tol);
        let (above, below, mut naming, _, _) =
            split_direct(&cube, &plane, None, tol).unwrap().into_parts();
        let body = |part| match part {
            super::finish::RawPart::Body(b) => b,
            super::finish::RawPart::Empty => panic!("a side is empty"),
        };
        let (above, below) = (body(above), body(below));
        let rows = naming.edge_copies.rows().to_vec();
        assert_eq!(
            rows.len(),
            2,
            "one copy of each vertical edge in the plane: {rows:?}"
        );
        let check = |naming: &super::SplitNaming| {
            Sides::of(Some(&above), Some(&below), naming).accounted(&cube)
        };
        assert_eq!(check(&naming), Ok(()), "every cell is accounted for");
        for (k, &(copy, _)) in rows.iter().enumerate() {
            let mut kept = crate::lineage::EdgeCopies::new(crate::lineage::LineageRows::EdgeCopies);
            for (i, &row) in rows.iter().enumerate() {
                if i != k {
                    kept.push(row).unwrap();
                }
            }
            naming.edge_copies = kept;
            match check(&naming) {
                Err(FinishDesync::CellUnstated { cell, .. }) => {
                    assert_eq!(
                        cell,
                        Cell::Edge(copy),
                        "row {k}: the copy whose row was dropped"
                    );
                }
                other => panic!("row {k} dropped: a copy no row states: {other:?}"),
            }
        }
    }
}

/// **The split's gate reads the records its carry lands.**
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod gate_reads_carried_records {
    use super::{SplitError, SplitFinishError, split};
    use crate::test_support_fixtures::split_plane;
    use crate::validate::unconfirmed::{
        blocks_holding_an_in_band_record, kiss_holding_a_false_record, the_false_record_alone,
    };
    use geom_core::{Point3, Tol, Vec3};

    /// A finished operand holding a record with no touch behind it
    /// ([`kiss_holding_a_false_record`]), split by a plane clear of both
    /// its faces: the record lands by lineage, unread, on the side that
    /// keeps them, and that side's gate refuses it. Red where the gate
    /// takes its carried records on their word: the side finishes.
    #[test]
    fn the_split_refuses_a_carried_record_its_gate_does_not_confirm() {
        let tol = Tol::witness();
        let operand = kiss_holding_a_false_record(tol);
        let plane = split_plane(Point3::new(0.0, 0.0, -5.0), Vec3::new(0.0, 0.0, 1.0), tol);
        match split(&operand, &plane, tol) {
            Err(SplitError::Finish(SplitFinishError::ResultNotAtRest { findings, .. })) => {
                assert!(the_false_record_alone(&findings), "{findings:?}");
            }
            other => panic!("the split refuses at its gate: {:?}", other.map(|_| ())),
        }
    }

    /// **A side whose census reads a carried record in band refuses as
    /// the escalation it is.** The record lands on the side that keeps
    /// both blocks, and its gate reads the faces `3ε` apart. Red where the
    /// split folds the reading into [`SplitFinishError::ResultNotAtRest`],
    /// or drops its decision, predicate or margin.
    #[test]
    fn a_side_whose_census_reads_in_band_refuses_as_the_escalation() {
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let operand = blocks_holding_an_in_band_record(tol);
        let plane = split_plane(Point3::new(0.0, 0.0, -5.0), Vec3::new(0.0, 0.0, 1.0), tol);
        match split(&operand, &plane, tol) {
            Err(SplitError::Finish(
                ref err @ SplitFinishError::ResultEscalated {
                    side,
                    escalation,
                    ref findings,
                },
            )) => {
                assert_eq!(side, crate::PlaneSide::Above, "the side: {err:?}");
                let margin = escalation
                    .cause
                    .margin
                    .diagnostic_f64_for_error_text()
                    .value()
                    .unwrap_or(f64::NAN);
                assert!(
                    band.zero() < margin.abs() && margin.abs() < band.escalate(),
                    "the margin {margin:e} is in band: {err:?}"
                );
                assert!(
                    findings
                        .iter()
                        .all(|f| crate::CensusEscalation::of(f).is_some())
                        && crate::CensusEscalation::of(&findings[0]) == Some(escalation),
                    "every finding an in-band reading, the first carried: {findings:?}"
                );
                assert!(
                    matches!(
                        escalation.decision,
                        crate::CensusDecision::Touch {
                            a: crate::EntityId::Face(a),
                            b: crate::EntityId::Face(b),
                        } if a != b
                    ),
                    "the decision, of two faces: {err:?}"
                );
                assert_eq!(
                    escalation.cause.predicate,
                    geom_brep::PlaneEqRead::Offset.erased(),
                    "the predicate: {err:?}"
                );
                let text =
                    SplitError::Finish(err.clone()).render(geom_brep::recourse::Reading::Build);
                let own = findings[0].render(geom_brep::recourse::Reading::AtRest);
                let recourse = escalation.recourse();
                assert!(
                    own.ends_with(recourse.as_ref())
                        && text.ends_with(recourse.as_ref())
                        && text.contains("how two faces of the body lie against each other")
                        && !text.contains(super::SPLIT_COINCIDENCE_RECOURSE),
                    "the decision's subject, ending in the finding's own recourse \
                     {recourse:?}, not the plane's: {text}"
                );
            }
            other => panic!(
                "the split refuses as the escalation: {:?}",
                other.map(|_| ())
            ),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod edge_in_plane_rows {
    use geom_core::{Margin, Tol};
    use slotmap::{SecondaryMap, SlotMap};

    use super::edge_in_plane;
    use crate::entity::{EdgeKey, VertexKey};

    /// A margin of `k` of the run's ε, decided Zero at its band.
    fn read(k: f64) -> geom_core::MarginDiag {
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        geom_core::k_stats::decide_reported(
            geom_core::test_support::StandIn::Reading,
            Margin::of(k * tol.eps()),
            band,
        )
        .unwrap()
        .margin
    }

    /// **The row of an edge in the plane carries the decision that put
    /// it there**: an arc's `Lies` margin, whatever its ends read; a
    /// line's worse end; and none for an arc no `Lies` read. Red on a row
    /// that reads one end, reads the ends for an arc, or falls back to
    /// them where the arc was not read in the plane.
    #[test]
    fn an_edges_row_reads_its_lies_or_its_worse_end() {
        let mut vertices: SlotMap<VertexKey, ()> = SlotMap::with_key();
        let (a, b) = (vertices.insert(()), vertices.insert(()));
        let mut edges: SlotMap<EdgeKey, ()> = SlotMap::with_key();
        let (arc, unread, line) = (edges.insert(()), edges.insert(()), edges.insert(()));
        let mut margins = SecondaryMap::new();
        margins.insert(a, read(0.1));
        margins.insert(b, read(0.3));
        let lies = std::collections::BTreeMap::from([(arc, read(0.5))]);
        assert_eq!(
            edge_in_plane(arc, [a, b], false, &margins, &lies),
            Some(read(0.5)),
            "an arc's row is its Lies reading"
        );
        assert_eq!(
            edge_in_plane(unread, [a, b], false, &margins, &lies),
            None,
            "an arc no Lies read has no row, whatever its ends read"
        );
        for ends in [[a, b], [b, a]] {
            assert_eq!(
                edge_in_plane(line, ends, true, &margins, &lies),
                Some(read(0.3)),
                "a line's row is its worse end, {ends:?}"
            );
        }
    }
}
