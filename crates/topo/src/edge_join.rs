//! **The join**: a vertex of valence 2 whose two edges lie on one
//! structural carrier between the same two faces, or are both the wrap
//! edge of one face, is no corner, so the two edges are one edge cut for
//! no reason (`docs/DESIGN.md`, maximal edges). The join kills the
//! vertex and makes the two edges one.
//!
//! **The join door** ([`Body::join_edges`](crate::construction::Construct::join_edges)) is the one public spelling:
//! every door that finishes a body ends with it (`docs/DESIGN.md`, the
//! merge stage), and it returns each join it made ([`EdgeJoin`]) for a
//! door that carries records or names keyed by the body's cells. The
//! door is whole: the kills run on a staged clone, so on any refusal
//! the body is as found (a reading in the band refuses before any kill,
//! and a reading or kill that refuses later refuses on the clone), and
//! it leaves no pcurve row keyed by a dead cell or stated over the
//! interval a kept edge had. A door that is not the boolean carries
//! its refusal typed ([`JoinRefusal`]); the split's halves reach it
//! through the merge door. The offset doors, the shell and the blend
//! join on their own staging (`Body::join_edges_within`), the offset
//! doors and the blend over their own scope alone.
//!
//! The boolean's output stages run it after the merge (`boolean::join_stage`)
//! and write, per join, the substitution rows that say the edge it makes
//! took in the cells it replaces. The op's one substitution door
//! (`boolean::ops::carry`) places every contact record naming those cells
//! by them: on the joined edge where the touch is inside it, and on the
//! cells that own the touch where the joined edge's end does
//! (`contact_records::landings`). The output stages also hand back the
//! class Zero of each join made on an iso family whose class gates decided
//! one ([`ClassZero`]), which the op records as a coincidence
//! (`[coincidence.door]`).
//!
//! Joinable is one predicate ([`joinable`]), shared by the join and by
//! [`joinable_vertices`]. The two edges' face pairs are one pair: two
//! distinct faces, or one face both edges are the wrap edge of, a
//! station on that face's seam (DESIGN `[topology]`'s seam clause), the
//! one loop passing the vertex twice and the kill taking both of its
//! visits. The edges lie on one carrier by structure:
//! - **planar**: both faces on `Plane` carriers of distinct keys, both
//!   edges certified lines described as the `Intersection` of those
//!   keys. Two planes that decidedly cross at the vertex meet in one
//!   line. An `Intersection` proves its line in both planes and nothing
//!   about the angle, so where the crossing is not decided the carriers
//!   are read, as the last arm reads them, and coplanar faces sharing a
//!   bent boundary are never joined.
//! - **a locus of the surface pair**: both edges `Intersection`, or
//!   both `TangentIntersection`, citing the faces' two surface keys, and
//!   the locus one regular curve at the vertex: the surfaces definitely
//!   transverse there, or, for the tangent arm, definitely determined
//!   one order up (`geom_brep::WedgeRead::SecondOrder`). A shared row
//!   states its locus whichever way the surfaces meet, so it joins on
//!   either arm, on the tangent one if it touches along its whole length,
//!   and where the band leaves open how analytic surfaces meet, the
//!   carriers are read.
//!   A spline face has no implicit form to read its normal off, so beside one the pair is read as the
//!   describer of its edges reads it, at the vertex's place on the face's
//!   own chart, off each edge's image there ([`class_beside_a_spline`]).
//!   A vertex on an interior crease of the chart is never joined; a face
//!   with no one normal there otherwise refuses typed
//!   ([`JoinReading::SplineFace`]).
//! - **an iso family of one chart**: the chart regular at the vertex,
//!   and both edges on one iso family of it. Either both faces are on
//!   one surface key and both edges are `Chart` images in it, or both
//!   edges are shared rows of the two faces' surfaces
//!   (`geom_brep::SharedRow`) and run along one family of either one's
//!   chart. A row's certificate puts the edge on its iso curve, so two
//!   such rows are one curve, a tangency that has no certificate of its
//!   own among them. Where the faces touch at the vertex, both rows
//!   touch along their whole length too: an edge ends where its crease
//!   changes sign (`[topology.conventions]`).
//! - **a spline in one chart**: both edges `Chart` images in the faces' one
//!   surface, a spline carrier on either. A spline follows no iso family, so
//!   the carriers decide ([`spline_corner`]): two stretches of one statement
//!   that meet end to end are one edge, two that definitely turn at the
//!   vertex are a corner, and two that run on into each other and are stated
//!   apart refuse typed, as on the arm below.
//! - **one carrier of the pair**: an `OnPair` edge beside an `OnPair`, a
//!   `TangentIntersection` or a shared row's edge, both citing the faces'
//!   two surface keys, planes included. The pair under-determines an `OnPair`'s
//!   locus (two coincident planes share every line in them), so the
//!   pair does not decide the branch: the carrier does, the locus such
//!   an edge states ([`one_carrier`]). The two are one where each edge
//!   lies on the other's carrier run on through the vertex: by
//!   structure where they are pieces of one stated carrier, else read
//!   at each one's stations, so the answer does not hang on which edge
//!   the join keeps. A spline carrier on either side, stated apart from the
//!   other, has no run on read, and its join refuses typed. A
//!   tangency piece beside an `OnPair` one is one seam the must-carry
//!   rule described two ways over two spans, so it joins the same way.
//!
//! A joined smooth pair, `TangentIntersection` or `OnPair`, is asked
//! the must-carry rule again over the joined span, and stores what it
//! answers.
//!
//! The joined edge runs on the kept edge's carrier through the vertex,
//! so the kept edge is one whose carrier has no crease there
//! ([`crease_at`]: a spline carrier at its clamped end, or at an
//! interior knot of multiplicity at least its degree). The carrier read
//! is the one the edge stores: an edge on a periodic spline reads a
//! clamped view that ends at each of its vertices, but the loop it is a
//! span of runs on through them with simple knots only, so a periodic
//! stored carrier has no crease anywhere in its loop and its vertices
//! join as a circle's do. A clamped spline beside a line or a circle on
//! the same locus is the edge the join kills, whether it ends at the
//! vertex or, as a section's chord does, runs on through it: the joined
//! edge is the curve that is exact and that runs on to any far end. Where
//! both carriers crease there, as two spline pieces meeting at a knot of
//! full multiplicity do, the vertex is never joined, whatever arm their
//! faces take: every face chart and edge carrier is C¹ by its knot structure strictly inside its cell
//! (Ev's PR 5913 ruling), so it is the vertex the knot structure puts
//! there. Whether an end lies on a crease is two parameters compared
//! exactly ([`crease_read`]). It is decided as a crease or as none, which
//! picks the kept edge ([`kept_edge`]: the edge with none, no join where
//! both have one, and where neither has one the edge that is no clamped
//! spline; of two clamped splines the one that runs on over the whole of
//! the other ([`Piece::spans`]), and the second where neither rule parts
//! them). An enclosure of the parameter that straddles a crease is
//! undecided. A vertex otherwise joinable is then neither joined nor left: it refuses typed, as every
//! reading in the band does ([`JoinUndecided`], [`JoinReading::Crease`]),
//! at the join and at tier 3's check 11 alike ([`joinable_at_rest`]). A
//! vertex the structural tests reject is rejected whatever its crease
//! reads.
//!
//! Where the joined edge's far parameter comes from, rung by rung, is
//! [`joined_spec`]'s.
//!
//! Distinct components of one locus never share a point, and one iso
//! family has one member through a regular point, so the vertex decides
//! the branch and nothing is compared between the two edges, except on
//! the carrier arm, whose locus is the carrier itself. A surface
//! singularity (a cone's apex) or a chart's (a sphere's pole) is never
//! joinable; a reading in the margin band refuses typed
//! ([`JoinUndecided`]).
//!
//! A vertex that shares its point key with another vertex is one cone of
//! a pinch (Ev, PR 4057: a pinch is one vertex per cone), or a corner of
//! one lump touching another where a boolean decided them one point
//! (`ops::record_classes`). Joined alone, its edge would run through the
//! other vertex, a vertex-on-edge contact no record names. So it is not
//! joinable, except by a boolean's records, in two cases. The cones of one
//! shell's pinch go together or not at all ([`joins_at`]), where the records
//! tie them ([`tied`]): their edges are lines that then lie along each other,
//! or cross at the point. And a vertex goes alone that its operands' carried
//! records name, where no other vertex of its shell sits on its key
//! ([`free_vertices`]): the carry places those records after the join, so
//! the contact stays named.
//!
//! **The closed join.** Two edges that share both ends join into one
//! closed edge: the kill leaves the kept edge a self-loop at the far
//! vertex. Where no other edge ends there, that vertex is the edge's
//! *conventional vertex* (DESIGN.md, maximal edges): a vertex whose only
//! edge is one closed edge, at both its ends ([`crate::cell::is_conventional_vertex`]).
//! It has no identity of its own, so the join substitutes it, as well as
//! the killed vertex, onto the kept edge.

use std::collections::{BTreeMap, BTreeSet};

use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Indeterminate, Margin, Real, Sign, Tol};

use crate::body::Body;
use crate::cell::Cell;
use crate::describe::{complete_faces_beside, describe_edges};
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::euler::EulerOpError;
use crate::geometry::PointKey;
use crate::live::proven;
use crate::merge_faces::DescribeRefusal;
use crate::readback::edge_sides_of;
use crate::{BooleanError, BooleanErrorKind};

geom_core::decisions! {
    /// Whether two edges join into one.
    pub enum EdgeJoinRead {
        /// A face is regular at the shared vertex.
        RegularPoint,
        /// The two faces meet at a crease.
        CreaseAt,
        /// The two edges are on one carrier.
        OneCarrierPast,
        /// The far end is on the first edge's carrier.
        CarriedFar,
        /// Two edges on one spline meet on it at one place.
        OnePlace,
        /// The joined edge comes a turn round.
        FarATurnOn,
        /// The joined edge is short of a turn.
        FarShortOfATurn,
        /// A knot of a spline edge stands apart from the shared vertex.
        KnotApart,
        /// A spline edge has a direction at the shared vertex.
        SplineDirection,
        /// The two edges turn at the shared vertex.
        Turns,
    }
}

/// A joinable vertex's two edges: `gone` dies with the vertex, `kept`
/// becomes the joined edge; `he` is `gone`'s half-edge that ends at the
/// vertex, the one `kev` kills it through. `far` is `gone`'s other end;
/// where it is `kept`'s other end too the join is closed.
struct Join<T> {
    he: HalfEdgeKey,
    gone: EdgeKey,
    kept: EdgeKey,
    far: VertexKey,
    closed: bool,
    planar: bool,
    /// Where the two edges are one on an iso family their carriers were
    /// read on, the worst Zero either reading's class gates decided
    /// ([`geom_brep::IsoReading::zero`], [`geom_core::MarginDiag::worst`]),
    /// `None` where neither decided one; where `gone` was read on
    /// `kept`'s carrier, the most either edge misses the other's by
    /// ([`OneCarrier::On`]).
    class: Option<geom_core::MarginDiag>,
    /// Where the join is on the carrier arm ([`one_carrier`]), `gone`'s
    /// far parameter on `kept`'s carrier as that reading walked to it, or
    /// `None` where it read none ([`OneCarrier::Unread`]), which the join
    /// refuses typed.
    run_on: Option<Option<T>>,
}

/// **The class Zero a join acted on**: `gone` and `kept` (keys as the
/// join found them) were made one edge because each carrier was read on
/// one iso family of one chart, and `margin` is the larger of the Zeros
/// both readings' class gates decided ([`geom_brep::IsoReading::zero`]);
/// or because `gone` was read on
/// `kept`'s carrier, and `margin` is the most `gone` misses it by
/// ([`OneCarrier::On`]). The boolean records it as a coincidence
/// (`[coincidence.door]`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ClassZero {
    pub(crate) gone: EdgeKey,
    pub(crate) kept: EdgeKey,
    pub(crate) margin: geom_core::MarginDiag,
}

/// **What each edge a run of joins made covers**, read off the joins'
/// records alone, in the order made: each live `kept` edge → every
/// edge it holds, itself first, then each `gone` in the order the joins
/// took them, a later join's `gone` that was an earlier one's `kept`
/// bringing its own cover with it. The one chase every door that
/// carries records or names over a join reads (the boolean's
/// [`crate::BooleanNaming::joined_edge`], and the split's, the shell's
/// and the blend's emitters); an edge no join touched has no row.
#[must_use]
pub fn join_covers(joins: &[EdgeJoin]) -> BTreeMap<EdgeKey, Vec<EdgeKey>> {
    let mut covers: BTreeMap<EdgeKey, Vec<EdgeKey>> = BTreeMap::new();
    for j in joins {
        let gone = covers.remove(&j.gone).unwrap_or_else(|| vec![j.gone]);
        covers
            .entry(j.kept)
            .or_insert_with(|| vec![j.kept])
            .extend(gone);
    }
    covers
}

/// The live edge `edge` is part of after `joins`: itself, or the edge a
/// join killed it into, followed through every later join. Its twin is
/// folded in `splitting::finish`'s `minted_contacts`, over one side's
/// joins, which the engine pin keeps from calling it.
#[must_use]
pub fn joined_edge(joins: &[EdgeJoin], edge: EdgeKey) -> EdgeKey {
    joins
        .iter()
        .fold(edge, |at, j| if j.gone == at { j.kept } else { at })
}

/// The live cell `cell` is after `joins`: a joined-away vertex or edge is
/// the edge that holds its interior now ([`joined_edge`]), and every
/// other cell is itself.
#[must_use]
pub fn joined_cell(joins: &[EdgeJoin], cell: Cell) -> Cell {
    match cell {
        Cell::Vertex(v) => joins
            .iter()
            .find(|j| j.vertex == v)
            .map_or(cell, |j| Cell::Edge(joined_edge(joins, j.kept))),
        Cell::Edge(e) => Cell::Edge(joined_edge(joins, e)),
        Cell::Face(_) => cell,
    }
}

/// One join an output stage made (the Boolean's `join_stage`): `vertex` and `gone`
/// are dead, and `kept` holds both their interiors and its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeJoin {
    /// The joined-away vertex.
    pub vertex: VertexKey,
    /// The edge killed with it.
    pub gone: EdgeKey,
    /// The edge that is the two edges now.
    pub kept: EdgeKey,
    /// Where the join closed `kept` into a self-loop that is the
    /// surviving vertex's only edge: that vertex, now conventional.
    pub conventional: Option<VertexKey>,
}

/// **A joinable reading the band cannot decide**: whether `vertex` is
/// a regular point of the carrier its two edges lie on, or which iso
/// family an edge's chart image is on, read inside the margin band, so
/// the vertex is neither joined nor left (D4 ¶3). Its own Display is
/// the Boolean's refusal ([`BooleanError::JoinUndecided`]); the join
/// door ([`JoinRefusal`]) and the at-rest check
/// (`ValidationError::JoinUndecidedAtRest`) render it from
/// [`JoinUndecided::diag`] themselves.
#[derive(Clone, Debug, PartialEq)]
pub struct JoinUndecided {
    /// The valence-2 vertex.
    pub vertex: VertexKey,
    /// The reading that escalated.
    pub reading: JoinReading,
}

impl JoinUndecided {
    /// **What escalated, split once**: a margin the band could not
    /// decide, or a reading that carries none. [`Self::diag`] and
    /// [`Self::refusal`] both read it.
    const fn escalation(&self) -> JoinEscalation<'_> {
        match &self.reading {
            JoinReading::Regularity(diag)
            | JoinReading::Crease(diag)
            | JoinReading::Carrier(diag)
            | JoinReading::Direction(diag)
            | JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Undecided(diag)) => {
                JoinEscalation::Margin(diag)
            }
            JoinReading::CarrierUnwalked(why) => JoinEscalation::Unwalked(*why),
            JoinReading::SplineFace(SplineFaceUnread::NoNormal(Err(diag))) => {
                JoinEscalation::Margin(diag)
            }
            JoinReading::SplineFace(_) => JoinEscalation::FaceUnread,
            JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Image(e)) => {
                JoinEscalation::Image(e)
            }
        }
    }

    /// The escalation this refusal carries, where its reading is a
    /// margin the band could not decide: what a reader over stored
    /// geometry ends at rest itself ([`JOIN_SUBJECT`], [`JOIN_LEVER`]).
    #[must_use]
    pub fn diag(&self) -> Option<&Indeterminate> {
        match self.escalation() {
            JoinEscalation::Margin(diag) => Some(diag),
            JoinEscalation::Unwalked(_) | JoinEscalation::FaceUnread | JoinEscalation::Image(_) => {
                None
            }
        }
    }

    /// What this refusal is to a ladder ([`geom_core::ladder::Refusal`]):
    /// a margin in band ranked by it, an unwalked carrier by its own
    /// standing, a face not read a limit, an image's refusal an
    /// abort. A reader at rest ends a
    /// margin that could not be read in its lever and a note, and stands
    /// it as a ladder keeps it ([`geom_core::ladder::Kept::of`]).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for an image's refusal.
    pub fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        match self.escalation() {
            JoinEscalation::Margin(diag) => Ok(geom_core::ladder::Refusal::Margin(*diag)),
            JoinEscalation::Unwalked(why) => Ok(why.refusal()),
            JoinEscalation::FaceUnread => Ok(geom_core::ladder::Refusal::Limit),
            JoinEscalation::Image(_) => Err(geom_core::ladder::Aborts),
        }
    }

    /// **What this refusal is to a caller of a door over a body at
    /// rest** (`ValidationError::JoinUndecidedAtRest`): a chart image's own
    /// refusal stands as the image's words end it at a build, which the
    /// finding renders, the join's ladder reading past it as a control
    /// ([`Self::refusal`]); every other reading as [`Self::refusal`].
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] where the image's ending is a defect.
    pub fn at_rest_refusal(&self) -> geom_brep::recourse::Standing {
        match self.escalation() {
            // reads-at: build — the image's escalation is the join's, built at the Boolean
            JoinEscalation::Image(e) => e.standing(geom_brep::recourse::Reading::Build),
            JoinEscalation::Margin(_)
            | JoinEscalation::Unwalked(_)
            | JoinEscalation::FaceUnread => self.refusal(),
        }
    }
}

/// What a join's reading escalated on ([`JoinUndecided::escalation`]).
enum JoinEscalation<'a> {
    /// A margin the band could not decide.
    Margin(&'a Indeterminate),
    /// A spline carrier's piece walk that could not run.
    Unwalked(geom::PieceWalkRefusal),
    /// A face not read at the vertex, with no margin to decide.
    FaceUnread,
    /// An image's chart class refused.
    Image(&'a geom_brep::PcurveCertifyError),
}

/// The question an undecided join asks ([`JoinRefusal::Undecided`]).
pub const JOIN_SUBJECT: &str = "whether two edges meeting at a vertex on one curve are one edge";

/// The question a spline edge with no direction at the vertex leaves open
/// ([`JoinReading::Direction`]).
const DIRECTION_SUBJECT: &str =
    "whether a spline edge has a direction at the vertex where it meets another edge";

/// The undecided join's geometry lever.
pub const JOIN_LEVER: &str = "move the vertex clear of the pole, apex or tangency it sits near";

/// Which reading of [`JoinUndecided`] escalated.
#[derive(Clone, Debug, PartialEq)]
pub enum JoinReading {
    /// A regularity margin at the vertex: its distance from a surface
    /// or chart singularity, the pair's wedge, or the tangent arm's
    /// second order.
    Regularity(Indeterminate),
    /// The class arm of an edge's chart image.
    ChartClass(geom_brep::IsoFamilyRefusal),
    /// Whether an edge's end parameter lies on one of its spline
    /// carrier's creases ([`crease_at`]): an enclosure of the parameter
    /// straddles a crease.
    Crease(Indeterminate),
    /// Whether an edge lies on the other's carrier ([`one_carrier`]), or
    /// whether the two turn at the vertex ([`spline_corner`]): a reading in
    /// the band.
    Carrier(Indeterminate),
    /// Whether a spline edge has a direction at the vertex
    /// ([`spline_corner`]): its speed there is none, or in the band.
    Direction(Indeterminate),
    /// Whether an edge lies on the other's carrier: a spline's walk that
    /// could not run.
    CarrierUnwalked(geom::PieceWalkRefusal),
    /// Whether the edges' two faces cross at the vertex: a spline face
    /// among them that could not be read there.
    SplineFace(SplineFaceUnread),
}

impl JoinReading {
    /// A station's refused reading on the other edge's carrier.
    fn carrier(refusal: geom::CarrierRefusal) -> Self {
        refusal
            .escalation()
            .map_or_else(Self::CarrierUnwalked, Self::Carrier)
    }
}

/// Why a spline face was not read at a join's vertex
/// ([`JoinReading::SplineFace`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SplineFaceUnread {
    /// Its chart has no one normal at the vertex: the vertex lies within
    /// the band of an interior crease of the chart, or on or within the band
    /// of the line where a closed chart's two ends meet or of a point where
    /// the chart's normal vanishes.
    NoNormal(geom_brep::CreaseReading),
    /// It has no image of the edge in its chart to read the vertex's
    /// place off.
    Unplaced,
    /// The faces read as meeting smoothly at a place read off a fit,
    /// which is not every admitted fit's reading.
    SmoothAtAFit,
}

impl core::fmt::Display for SplineFaceUnread {
    /// The whole sentence: which edge, and what of its face could not be
    /// read. A distance in the band ends in the lever its margin sizes;
    /// every other arm is a limit of the reading, "not yet".
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use crate::merge_faces::EdgeDescribeFailure as Failure;
        let failure = match self {
            Self::NoNormal(_) => Failure::Crease,
            Self::Unplaced => Failure::Unplaced,
            Self::SmoothAtAFit => Failure::SmoothAtAFit,
        };
        write!(
            f,
            "{JOIN_SUBJECT} could not be read at one of them: {}. {}",
            failure.clause(),
            geom_core::NOT_YET_ENDING
        )
    }
}

/// The whole refusal: a regularity reading asks [`JOIN_SUBJECT`], a
/// sized margin, and ends in [`Indeterminate::ending`] under
/// [`geom_core::COINCIDENCE_RECOURSE`]; a chart-class reading asks its
/// own question ([`geom_brep::ISO_FAMILY_CLAUSE`]), a form selection on
/// no size the user chose, and ends in that lever alone
/// ([`geom_brep::recourse::LeverOnly`]).
///
/// `at` ends the image's own refusal at the door that reads it; `None`
/// writes it as its payload, as `Display` does.
impl JoinUndecided {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match &self.reading {
            JoinReading::Regularity(diag)
            | JoinReading::Crease(diag)
            | JoinReading::Carrier(diag)
            | JoinReading::SplineFace(SplineFaceUnread::NoNormal(Err(diag))) => write!(
                f,
                "{}",
                diag.undecided(JOIN_SUBJECT, diag.ending(geom_core::COINCIDENCE_RECOURSE))
            ),
            JoinReading::Direction(diag) => write!(
                f,
                "{}",
                diag.undecided(
                    DIRECTION_SUBJECT,
                    diag.ending(geom_core::COINCIDENCE_RECOURSE)
                )
            ),
            JoinReading::CarrierUnwalked(why) => write!(f, "{}", UnwalkedCarrier(*why)),
            JoinReading::SplineFace(why) => write!(f, "{why}"),
            JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Undecided(diag)) => write!(
                f,
                "{}",
                diag.undecided(
                    format_args!(
                        "whether an edge meeting another at a vertex on one curve {}",
                        geom_brep::ISO_FAMILY_CLAUSE
                    ),
                    diag.lever_ending(geom_core::COINCIDENCE_RECOURSE)
                )
            ),
            // The image's own refusal, no class reading: an incidence read
            // among them ends by its own ending, never as undecided.
            JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Image(e)) => write!(
                f,
                "two edges meeting at a vertex on one surface read their family off a chart image \
                 that did not derive: {}",
                geom_brep::recourse::read_at(e, at)
            ),
        }
    }
}

geom_brep::ended_by_write!(JoinUndecided);

/// The text of a carrier reading whose spline walk could not run
/// ([`JoinReading::CarrierUnwalked`]): the walk's own sentence and the
/// recourse its standing ends with ([`geom::PieceWalkRefusal::recourse`]).
struct UnwalkedCarrier(geom::PieceWalkRefusal);

impl core::fmt::Display for UnwalkedCarrier {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "whether an edge meeting another at a vertex lies on the other's carrier could not \
             be read: {}. {}",
            self.0.sentence(),
            self.0.recourse()
        )
    }
}

/// `d`'s certified curve, where it is a line: the one home of "a
/// certified line edge".
pub(crate) fn certified_line<'a, T: Real>(
    d: crate::live::EdgeView<'a, T>,
) -> Option<&'a geom_brep::EdgeCurve<T>> {
    d.certified().filter(|c| !c.carrier().is_curved())
}

/// What one pass reads off the body before it asks any vertex: every
/// half-edge starting at each vertex, the point keys more than one
/// vertex sits on (a pinch's cones, or touching lumps), and the
/// vertices the caller frees from that rule ([`free_vertices`]).
struct Pass<'f> {
    starts: BTreeMap<VertexKey, Vec<HalfEdgeKey>>,
    shared: BTreeMap<PointKey, Vec<VertexKey>>,
    freed: &'f Freed,
}

/// **The vertices that a boolean's records free from the rule on a shared
/// point** (module docs). Empty where no record is read: at rest, and at every
/// door but the boolean's.
#[derive(Default)]
pub(crate) struct Freed {
    /// Those that go alone ([`free_vertices`]).
    pub(crate) alone: BTreeSet<VertexKey>,
    /// Two of one shell on one point that go together, the lesser key first
    /// ([`tied`]).
    pub(crate) pairs: BTreeSet<[VertexKey; 2]>,
}

impl Freed {
    /// Whether the records tie every two of `on`.
    fn ties(&self, on: &[VertexKey]) -> bool {
        on.iter().enumerate().all(|(i, &w)| {
            on[i + 1..]
                .iter()
                .all(|&u| self.pairs.contains(&[w.min(u), w.max(u)]))
        })
    }
}

/// **The pairs of one shell's vertices on one point whose touch stays said
/// once both are joined away** ([`Freed`]). Each has two edges, all four are
/// lines, and either
///
/// - the edges run along each other on both sides of the point, which `contacts`
///   says of each two or their ends do, on two points both times: joined, the
///   longer edges lie along each other, as the shorter ones did; or
/// - `contacts` holds the two vertices, and no face bounds both: joined, the
///   record is of two lines that cross at the point.
///
/// A vertex that `contacts` puts on an edge or a face is in no pair: what it
/// touches is not joined with it. Nor is one with more edges than two, as one is
/// that was put on an edge for a face to be divided there.
///
/// Curves are left out. Two that touch at a point do so inside both once they
/// are joined, which the gate refuses where no record names it, and a mesh of
/// a face that both bound has no vertex to turn on.
pub(crate) fn tied<T: Real>(
    body: &Body<T>,
    contacts: &crate::contact_records::ContactRecords,
) -> BTreeSet<[VertexKey; 2]> {
    let mut on: BTreeMap<PointKey, Vec<VertexKey>> = BTreeMap::new();
    for (w, v) in body.vertices() {
        on.entry(v.point).or_default().push(w);
    }
    on.retain(|_, on| on.len() > 1);
    if on.is_empty() {
        return BTreeSet::new();
    }
    let shared: BTreeSet<VertexKey> = on.values().flatten().copied().collect();
    let mut starts: BTreeMap<VertexKey, Vec<HalfEdgeKey>> = BTreeMap::new();
    for (k, h) in body.half_edges() {
        if shared.contains(&h.start) {
            starts.entry(h.start).or_default().push(k);
        }
    }
    // A vertex's two edges, each a line, with the point key at its other end,
    // and the faces they bound.
    type Two = ([(EdgeKey, PointKey); 2], BTreeSet<FaceKey>);
    let two = |w: VertexKey| -> Option<Two> {
        let &[h1, h2] = starts.get(&w)?.as_slice() else {
            return None;
        };
        let line = |h| {
            let edge = body.get_half_edge(h)?.edge;
            certified_line(body.linked_edge(edge, EntityId::HalfEdge(h), "edge"))?;
            let far = body.get_half_edge(body.mate(h)?)?.start;
            Some((edge, body.get_vertex(far)?.point))
        };
        let faces = [h1, h2].into_iter().flat_map(|h| [Some(h), body.mate(h)]);
        let faces = faces.filter_map(|h| body.face_of_half_edge(h?)).collect();
        Some(([line(h1)?, line(h2)?], faces))
    };
    let ordered = |a: VertexKey, b: VertexKey| [a.min(b), a.max(b)];
    let met: BTreeSet<_> = (contacts.vertex_vertex())
        .map(|(a, b)| ordered(a, b))
        .collect();
    let along: BTreeSet<_> = (contacts.edge_edge())
        .map(|(a, b)| [a.min(b), a.max(b)])
        .collect();
    let runs_along = |(e, far): (EdgeKey, PointKey), (f, other): (EdgeKey, PointKey)| {
        e != f && (far == other || along.contains(&[e.min(f), e.max(f)]))
    };
    let edges = contacts.vertex_edge().map(|(w, _)| w);
    let elsewhere: BTreeSet<VertexKey> = edges
        .chain(contacts.vertex_face().map(|(w, _)| w))
        .collect();
    let mut pairs = BTreeSet::new();
    for on in on.values() {
        for (i, &w) in on.iter().enumerate() {
            for &u in &on[i + 1..] {
                let rests = elsewhere.contains(&w) || elsewhere.contains(&u);
                if rests || shell_of(body, w) != shell_of(body, u) {
                    continue;
                }
                let (Some((a, a_faces)), Some((b, b_faces))) = (two(w), two(u)) else {
                    continue;
                };
                let both = |b: [_; 2]| runs_along(a[0], b[0]) && runs_along(a[1], b[1]);
                let crosses = || met.contains(&ordered(w, u)) && a_faces.is_disjoint(&b_faces);
                if both(b) || both([b[1], b[0]]) || crosses() {
                    pairs.insert(ordered(w, u));
                }
            }
        }
    }
    pairs
}

impl<'f> Pass<'f> {
    fn of<T: Real>(body: &Body<T>, freed: &'f Freed) -> Self {
        let mut starts: BTreeMap<VertexKey, Vec<HalfEdgeKey>> = BTreeMap::new();
        for (k, h) in body.half_edges() {
            starts.entry(h.start).or_default().push(k);
        }
        let mut shared: BTreeMap<PointKey, Vec<VertexKey>> = BTreeMap::new();
        for (w, v) in body.vertices() {
            shared.entry(v.point).or_default().push(w);
        }
        shared.retain(|_, on| on.len() > 1);
        Self {
            starts,
            shared,
            freed,
        }
    }
}

/// Of `recorded`, the vertices no other vertex of their own shell
/// shares a point key with: corners of a lump touching another lump,
/// not cones of one shell's pinch. The boolean's join frees them
/// (the Boolean's `join_stage`).
pub(crate) fn free_vertices<T: Real>(
    body: &Body<T>,
    recorded: &BTreeSet<VertexKey>,
) -> BTreeSet<VertexKey> {
    // A vertex no edge leaves lies in no shell, and the join takes none.
    let mut at: BTreeMap<VertexKey, (crate::entity::ShellKey, PointKey)> = BTreeMap::new();
    for (w, v) in body.vertices() {
        if let Some(shell) = shell_of(body, w) {
            at.insert(w, (shell, v.point));
        }
    }
    let mut on: BTreeMap<(crate::entity::ShellKey, PointKey), usize> = BTreeMap::new();
    for &k in at.values() {
        *on.entry(k).or_default() += 1;
    }
    recorded
        .iter()
        .copied()
        .filter(|w| at.get(w).is_some_and(|k| on[k] == 1))
        .collect()
}

/// The structural carrier an edge's description names on a face pair:
/// a locus of the surface pair (transverse, tangent, or a row of both
/// charts, which says nothing of how the surfaces meet), an iso family
/// of one surface's chart, or, for a locus the pair under-determines
/// (`OnPair`), the edge's own carrier.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Locus {
    Transverse,
    Tangent,
    Row,
    Iso(geom_brep::IsoFamily),
    Carrier,
}

/// Whether `s`'s chart is singular at its point `p`: on one of its
/// singular points, from their one home
/// ([`geom_brep::chart_singularity::singular_points`]: a sphere's poles,
/// a cone's apex, a sheet's apexes, a spline net's collapsed sides),
/// where a chart coordinate stops naming a point. A pole is never
/// joinable, whichever arm the edges are on: no chart image runs one
/// branch through it.
pub(crate) fn singular_at<T: Decide>(
    s: &geom::Surface<T>,
    p: geom_core::Point3<T>,
    band: Band,
) -> Result<bool, Indeterminate> {
    let mut points = geom_brep::chart_singularity::singular_points(s).into_iter();
    let Some((_, first)) = points.next() else {
        return Ok(false);
    };
    let arm = points.fold((p - first).norm(), |d, (_, x)| d.min((p - x).norm()));
    geom_core::k_stats::decide(EdgeJoinRead::RegularPoint, Margin::of(arm), band)
        .map(|sign| sign != Sign::Positive)
        .map_err(Escalation::erased)
}

/// What `e`'s carrier holds at its end `w`, decided ([`crease_at`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Crease {
    /// The end's parameter is decided equal to one of the carrier's
    /// creases.
    Decided,
    /// Decided apart from every crease, or the carrier is no spline.
    No,
}

/// Whether `e`'s carrier holds a crease run at its end `w`: a spline
/// carrier whose parameter there is one point and is its own clamped
/// end, or an interior knot of multiplicity at least its degree. A
/// carrier run on through `w` would carry a knot of that multiplicity,
/// so `w` is the vertex the knot structure puts there, not one a join
/// takes back (module docs). The parameter's exact equality with one of
/// the carrier's own knots ([`crease_read`]).
///
/// # Errors
///
/// The undecided channel's escalation, where an enclosure of the
/// parameter straddles a crease and none is decided equal.
fn crease_at<T: Decide>(
    body: &Body<T>,
    d: crate::live::EdgeView<'_, T>,
    w: VertexKey,
) -> Result<Crease, Indeterminate> {
    let Some(c) = d.certified() else {
        return Ok(Crease::No);
    };
    // The stored carrier: an edge on a periodic spline reads a clamped
    // view that ends at `w`, but the loop it is a span of runs on
    // through `w` with no knot of that multiplicity, as a circle does.
    let geom::Curve3::Nurbs(n) = c.stored_carrier().curve() else {
        return Ok(Crease::No);
    };
    let (t0, t1) = c.params();
    let starts_at_w = body.get_half_edge(d.record().he_plus).map(|h| h.start) == Some(w);
    let t = if starts_at_w { t0 } else { t1 };
    let knots = n.knot_values();
    let (a, b) = knots.domain();
    crease_read(t, [a, b].into_iter().chain(knots.crease_values()))
}

/// **`t` against a carrier's creases** ([`crease_at`]): equal as two
/// parameters compared exactly read it ([`geom_core::k_stats::param_order`]),
/// where only a zero difference is Zero and only an enclosure straddling
/// it is undecided. A decided crease answers whatever the others read.
///
/// # Errors
///
/// The first straddle's escalation, where no crease is decided equal.
fn crease_read<T: Decide>(
    t: T,
    creases: impl IntoIterator<Item = T>,
) -> Result<Crease, Indeterminate> {
    let mut undecided = None;
    for k in creases {
        match geom_core::k_stats::param_order(EdgeJoinRead::CreaseAt, t, k) {
            Ok(Sign::Zero) => return Ok(Crease::Decided),
            Ok(Sign::Positive | Sign::Negative) => {}
            Err(why) => {
                undecided.get_or_insert(why.erased());
            }
        }
    }
    undecided.map_or(Ok(Crease::No), Err)
}

/// Which of a join's two edges is kept ([`kept_edge`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kept {
    /// The first edge is kept, the second goes.
    First,
    /// The second edge is kept, the first goes.
    Second,
}

/// **Which edge a join keeps, by the two edges' decided creases at the
/// vertex and whether each runs on a clamped spline** (module docs): the
/// edge whose carrier has no crease there, and `None` where both have one,
/// the vertex the knot structure puts there. Where neither has one, a
/// clamped spline is kept only where the other is one too, and of two
/// alike the second. The two readings are decided: an undecided one never
/// reaches here, since it is the join's undecided reading
/// ([`JoinReading::Crease`]).
fn kept_edge(
    (first, first_runs): (Crease, RunsOn),
    (second, second_runs): (Crease, RunsOn),
) -> Option<Kept> {
    match (first, second) {
        (Crease::Decided, Crease::Decided) => None,
        (Crease::No, Crease::Decided) => Some(Kept::First),
        (Crease::No, Crease::No)
            if (first_runs, second_runs) == (RunsOn::Endless, RunsOn::ClampedSpline) =>
        {
            Some(Kept::First)
        }
        (Crease::Decided | Crease::No, Crease::No) => Some(Kept::Second),
    }
}

/// What an edge's stored carrier is to a join ([`kept_edge`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RunsOn {
    /// A spline with an end, which it does not run past.
    ClampedSpline,
    /// A closed form or a periodic spline, which has none.
    Endless,
}

impl RunsOn {
    fn of<T: Real>(carrier: &geom::Curve3<T>) -> Self {
        match carrier {
            geom::Curve3::Nurbs(_) => Self::ClampedSpline,
            _ => Self::Endless,
        }
    }
}

/// Whether, of two edges on clamped splines, the first's runs on through
/// `w` over the whole of the second and the second's does not run on over
/// the first ([`Piece::spans`]): the first is then the one to keep, in
/// whichever order the arena lists them. Two pieces of one statement each
/// run on over the other, so neither is asked and the second is kept.
fn only_the_first_reaches<T: geom::StoresFoot>(
    body: &Body<T>,
    (e1, e2): (EdgeKey, EdgeKey),
    w: VertexKey,
    band: Band,
) -> bool {
    let (Some(first), Some(second)) = (Piece::of(body, e1, w), Piece::of(body, e2, w)) else {
        return false;
    };
    if first.carrier().states_as(second.carrier()) {
        return false;
    }
    let clamped = |p: &Piece<'_, T>| RunsOn::of(p.carrier()) == RunsOn::ClampedSpline;
    let reaches = |a: &Piece<'_, T>, b| matches!(a.spans(b, band), Ok(Some(_)));
    clamped(&first) && clamped(&second) && !reaches(&second, &first) && reaches(&first, &second)
}

/// `w`'s join, if `w` is joinable (module docs).
///
/// # Errors
///
/// As [`joins_at`].
fn joinable<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    w: VertexKey,
    pass: &Pass<'_>,
    band: Band,
) -> Result<Option<Join<T>>, JoinUndecided> {
    let joins = joins_at(body, w, pass, band)?;
    Ok(joins.into_iter().find_map(|(v, j)| (v == w).then_some(j)))
}

/// **The joins that take `w` out**, none where it is not joinable: its own,
/// and where it shares its point, that of every vertex there, which the
/// boolean's records have to tie ([`Freed`]). All are read
/// off `body` as it is, before any is made, so the point is left whole or
/// not touched. No two of them share an edge, so making one changes nothing
/// that another was read from.
///
/// # Errors
///
/// [`JoinUndecided`] where a reading at one of them lands in the margin band
/// and none of them is decided to stay.
fn joins_at<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    w: VertexKey,
    pass: &Pass<'_>,
    band: Band,
) -> Result<Vec<(VertexKey, Join<T>)>, JoinUndecided> {
    let point = proven(&body.vertices, w, EntityId::Vertex).point;
    let on = match pass.shared.get(&point) {
        Some(on) if !pass.freed.alone.contains(&w) => on.as_slice(),
        _ => core::slice::from_ref(&w),
    };
    if on.len() > 1 {
        let mut edges = BTreeSet::new();
        let apart = on
            .iter()
            .flat_map(|v| pass.starts.get(v))
            .flatten()
            .all(|&h| edges.insert(proven(&body.half_edges, h, EntityId::HalfEdge).edge));
        if !apart || !pass.freed.ties(on) {
            return Ok(Vec::new());
        }
    }
    let mut joins = Vec::with_capacity(on.len());
    let mut undecided = None;
    for &v in on {
        // An undecided reading waits until the last is read: a vertex decided to
        // stay keeps every other on its point, whatever theirs read.
        match joined_at(body, v, pass, band) {
            Ok(Some(join)) => joins.push((v, join)),
            Ok(None) => return Ok(Vec::new()),
            Err(why) => {
                undecided.get_or_insert(why);
            }
        }
    }
    undecided.map_or(Ok(joins), Err)
}

/// The shell that vertex `w` lies in: none where no edge leaves it.
fn shell_of<T: Real>(body: &Body<T>, w: VertexKey) -> Option<crate::entity::ShellKey> {
    let he = body.get_vertex(w)?.emanating?;
    let face = body.get_face(body.face_of_half_edge(he)?)?;
    Some(face.shell)
}

/// The join that would take `w` out, by its own two edges alone, whatever
/// else stands on its point. The half-edges in `pass` were read out of the
/// arena, so every hop past them is a link.
///
/// # Errors
///
/// [`JoinUndecided`] where a regularity reading at `w` lands in the
/// margin band.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: where the edges' carriers decide the vertex, the pair's undecided class decides nothing"
)]
fn joined_at<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    w: VertexKey,
    pass: &Pass<'_>,
    band: Band,
) -> Result<Option<Join<T>>, JoinUndecided> {
    let [h1, h2] = pass.starts.get(&w).map_or(&[][..], Vec::as_slice) else {
        return Ok(None);
    };
    let edge = |h: HalfEdgeKey| proven(&body.half_edges, h, EntityId::HalfEdge).edge;
    let (e1, e2) = (edge(*h1), edge(*h2));
    if e1 == e2 {
        return Ok(None);
    }
    let link = |e: EdgeKey, h: HalfEdgeKey| body.linked_edge(e, EntityId::HalfEdge(h), "edge");
    // The joined edge runs on the kept carrier through `w` (module docs,
    // [`kept_edge`]): two decided creases pick the kept edge, or that `w`
    // is not joined. A crease the band leaves undecided is the join's
    // undecided reading, as every other one is, but only for a vertex
    // otherwise joinable: the tests below run in arena order, and the
    // refusal stands where a join would be built (`join`, below).
    let crease = |e, h| {
        crease_at(body, link(e, h), w).map_err(|diag| JoinUndecided {
            vertex: w,
            reading: JoinReading::Crease(diag),
        })
    };
    // An edge with no certified curve is none a join takes.
    let runs_on_of = |e, h| {
        link(e, h)
            .certified()
            .map_or(RunsOn::Endless, |c| RunsOn::of(c.stored_carrier()))
    };
    let creases = (crease(e1, *h1), crease(e2, *h2));
    let (h1, h2, e1, e2) = match &creases {
        (Ok(c1), Ok(c2)) => match kept_edge((*c1, runs_on_of(e1, *h1)), (*c2, runs_on_of(e2, *h2)))
        {
            None => return Ok(None),
            Some(Kept::First) => (h2, h1, e2, e1),
            // A crease decides first: a creased edge is never kept.
            Some(Kept::Second)
                if *c1 == Crease::No && only_the_first_reaches(body, (e1, e2), w, band) =>
            {
                (h2, h1, e2, e1)
            }
            Some(Kept::Second) => (h1, h2, e1, e2),
        },
        _ => (h1, h2, e1, e2),
    };
    let undecided_crease = || match &creases {
        (Err(why), _) | (_, Err(why)) => Err(why.clone()),
        _ => Ok(()),
    };
    let (d1, d2) = (link(e1, *h1), link(e2, *h2));
    let (s1, s2) = (
        edge_sides_of(body, e1, d1.record()),
        edge_sides_of(body, e2, d2.record()),
    );
    let pair = |s: crate::readback::EdgeSides| {
        let (f, g) = s.faces();
        if f <= g { (f, g) } else { (g, f) }
    };
    let (f, g) = pair(s1);
    // One face on both sides: a station only where both pieces are its
    // wrap edge, so the joined edge's wrap claim holds over its span.
    let wrap_station = || crate::validate::wraps(body, e1) && crate::validate::wraps(body, e2);
    if pair(s2) != (f, g) || (f == g && !wrap_station()) {
        return Ok(None);
    }
    let Some(he) = body.mate(*h1) else {
        return Ok(None);
    };
    let far_of = |h: HalfEdgeKey| {
        let m = body.mate(h)?;
        Some(proven(&body.half_edges, m, EntityId::HalfEdge).start)
    };
    let (Some(far), Some(far2)) = (far_of(*h1), far_of(*h2)) else {
        return Ok(None);
    };
    // Where a join would be built: an undecided crease refuses it here.
    let join = |planar, class, run_on| {
        undecided_crease()?;
        Ok(Some(Join {
            he,
            gone: e1,
            kept: e2,
            far,
            closed: far == far2,
            planar,
            class,
            run_on,
        }))
    };
    let (sf, sg) = s1.surfaces();
    let surface = |side: crate::readback::EdgeSide| body.proven_face(side.face).surface().ok();
    // A pending face carries no description a join could keep: the
    // validator and the merge door read this over bodies mid-build.
    let (Some(surf_f), Some(surf_g)) = (surface(s1.plus), surface(s1.minus)) else {
        return Ok(None);
    };
    let planes = geom::Surface::are_planes([surf_f, surf_g]);
    let beside_a_spline = [surf_f, surf_g].iter().any(|s| s.spline_chart().is_some());
    // The locus of an edge whose description names the faces' pair.
    let pair_locus = |d: crate::live::EdgeView<'_, T>| {
        let on = |pair: &geom_brep::SurfacePair| {
            sf != sg && *pair == geom_brep::SurfacePair::new(sf, sg)
        };
        match d.certified()?.description() {
            geom_brep::EdgeDescription::Intersection { pair, selector } if on(pair) => {
                Some(match selector {
                    geom_brep::CurveSelector::Witness(_) => Locus::Transverse,
                    geom_brep::CurveSelector::Structural(geom_brep::Structural::SharedRow(_)) => {
                        Locus::Row
                    }
                    // Its band states how the faces meet along a blend's
                    // row, so two pieces are one row where they are one
                    // carrier.
                    geom_brep::CurveSelector::Structural(geom_brep::Structural::BandRow(_)) => {
                        Locus::Carrier
                    }
                })
            }
            geom_brep::EdgeDescription::TangentIntersection { pair, .. } if on(pair) => {
                Some(Locus::Tangent)
            }
            geom_brep::EdgeDescription::OnPair { pair } if on(pair) => Some(Locus::Carrier),
            _ => None,
        }
    };
    if planes && [d1, d2].into_iter().any(|d| certified_line(d).is_none()) {
        return Ok(None);
    }
    let undecided = |reading| JoinUndecided { vertex: w, reading };
    let regularity = |diag| undecided(JoinReading::Regularity(diag));
    let p = body.linked_vertex_point(w, EntityId::HalfEdge(*h1), "start");
    let on_the_chart = |d: crate::live::EdgeView<'_, T>| {
        d.certified().is_some_and(|c| {
            matches!(c.description(), geom_brep::EdgeDescription::Chart(chart)
                if sf == sg && chart.surface == sf)
        })
    };
    // Two images in one chart, a spline's among them: a spline follows no iso
    // family, so what the two carriers say at `w` decides.
    if on_the_chart(d1)
        && on_the_chart(d2)
        && let (Some(kept), Some(gone)) = (Piece::of(body, e2, w), Piece::of(body, e1, w))
        && (kept.on_a_spline() || gone.on_a_spline())
    {
        if singular_at(surf_f, p, band).map_err(regularity)? {
            return Ok(None);
        }
        return match spline_corner(&kept.stretch(), &gone.stretch(), band).map_err(undecided)? {
            SplineCorner::Same(far) => join(false, None, Some(Some(far))),
            SplineCorner::Corner => Ok(None),
            SplineCorner::Smooth => join(false, None, Some(None)),
        };
    }
    let locus_of = |d: crate::live::EdgeView<'_, T>| {
        let Some(c) = d.certified() else {
            return Ok(None);
        };
        Ok(match (pair_locus(d), c.description()) {
            (Some(locus), _) => Some((locus, None)),
            (None, geom_brep::EdgeDescription::Chart(chart)) if sf == sg && chart.surface == sf => {
                geom_brep::chart_iso_family(c.carrier(), c.params(), surf_f, band)
                    .map_err(|e| undecided(JoinReading::ChartClass(e)))?
                    .map(|read| (Locus::Iso(read.family), read.zero))
            }
            (None, _) => None,
        })
    };
    // Each iso reading's Zero rides beside its locus, which alone is
    // compared.
    let Some((locus, gone_zero)) = locus_of(d1)? else {
        return Ok(None);
    };
    let Some((kept_locus, kept_zero)) = locus_of(d2)? else {
        return Ok(None);
    };
    // A tangency piece beside an `OnPair` one is one seam the rule
    // described two ways over two spans: its carrier decides, as the
    // pair's does.
    let carried = match (locus, kept_locus) {
        (Locus::Carrier, Locus::Carrier | Locus::Tangent | Locus::Row)
        | (Locus::Tangent | Locus::Row, Locus::Carrier) => true,
        (Locus::Row, Locus::Transverse | Locus::Tangent)
        | (Locus::Transverse | Locus::Tangent, Locus::Row) => false,
        // Two coincident plane records share every line in them.
        (Locus::Carrier, Locus::Transverse) | (Locus::Transverse, Locus::Carrier) if planes => true,
        (a, b) if a == b => false,
        _ => return Ok(None),
    };
    for s in [surf_f, surf_g] {
        // question-mark: hand-rolled — work/onecopy/question-mark-ladders-the-gate-registered.md:
        // joinable's regularity read over the two surfaces, either of which answers None.
        if singular_at(s, p, band).map_err(regularity)? {
            return Ok(None);
        }
    }
    let by_carrier = || {
        let (Some(kept), Some(gone)) = (Piece::of(body, e2, w), Piece::of(body, e1, w)) else {
            return Ok(None);
        };
        let read = one_carrier(&kept, &gone, band)
            .map_err(|refusal| undecided(JoinReading::carrier(refusal)))?;
        match read {
            OneCarrier::Off => Ok(None),
            // The vertex is joinable, and the join refuses typed where no
            // run-on is read ([`joined_spec`]).
            OneCarrier::Unread => join(false, None, Some(None)),
            OneCarrier::Same(far) => join(false, None, Some(Some(far))),
            OneCarrier::On { far, zero } => join(false, Some(zero), Some(Some(far))),
        }
    };
    if carried {
        return by_carrier();
    }
    if matches!(locus, Locus::Iso(_)) {
        return join(
            false,
            geom_core::MarginDiag::worst_of(kept_zero, gone_zero),
            None,
        );
    }
    // The pair's reading at `w`, levered at the two faces' extent as
    // every reader of their wedge is (`crate::wedge_reach`), read from
    // both edges so the lever does not depend on which edge the arena
    // lists first.
    let reads = [e1, e2].map(|e| crate::edge_wedge_reach(body, e, band));
    let farther;
    let reach = match &reads {
        [Some(a), Some(b)] => {
            farther = crate::wedge_reach::Farther(a, b);
            farther.bounds()
        }
        [Some(read), None] | [None, Some(read)] => read.bounds(),
        [None, None] => return Ok(None),
    };
    // Whether the pair meets in one curve at `w`, the locus both edges state.
    let pair_decides = || {
        let class = if beside_a_spline {
            match class_beside_a_spline(body, w, [(e1, s1), (e2, s2)], p, reach, band)
                .map_err(undecided)?
            {
                Some(class) => class,
                None => return Ok(false),
            }
        } else {
            geom_brep::classify_dihedral(surf_f, surf_g, p, reach, band)
                .map_err(|e| regularity(e.diag()))?
                .class()
        };
        // A row states its locus on either arm, so the other piece picks it.
        let either = |arm| {
            [locus, kept_locus]
                .iter()
                .all(|l| *l == arm || *l == Locus::Row)
        };
        Ok(match class {
            geom_brep::DihedralClass::Transverse => either(Locus::Transverse),
            geom_brep::DihedralClass::Smooth if either(Locus::Tangent) => {
                // The faces touch at `w`. A row beside it may be a crease that
                // closes there, and two creases may be of two signs: an edge
                // ends where its crease turns. So each row has to touch along
                // its whole length.
                // Both are read before either refuses: one that does not touch
                // answers whatever the other's margin.
                let touch = [(e1, locus), (e2, kept_locus)].map(|(edge, stated)| {
                    if stated == Locus::Row {
                        crate::edge_wedge::touches_throughout(body, edge, band)
                    } else {
                        Ok(true)
                    }
                });
                if touch.iter().any(|read| matches!(read, Ok(false))) {
                    return Ok(false);
                }
                let [first, second] = touch;
                first.and(second).map_err(regularity)?;
                if (locus, kept_locus) == (Locus::Row, Locus::Row) {
                    // One curve by its chart: no second order is asked, which a
                    // tangency with no certificate does not have.
                    one_row_family([d1, d2], [(sf, surf_f), (sg, surf_g)], band).map_err(
                        |diag| {
                            undecided(JoinReading::ChartClass(
                                geom_brep::IsoFamilyRefusal::Undecided(diag),
                            ))
                        },
                    )?
                } else {
                    let Some(tangent) = tangent_at(body, d2, w) else {
                        return Ok(false);
                    };
                    let verdict =
                        geom_brep::tangent_second_order(surf_f, surf_g, p, tangent, reach, band)
                            .verdict;
                    verdict.map_err(regularity)?.sign == Sign::Positive
                }
            }
            geom_brep::DihedralClass::Smooth => false,
        })
    };
    // A row of two analytic walls, and a line in two planes, is proved to lie
    // on both faces and nothing of how they meet there. So where the pair
    // does not decide, neither does what its reading escalated: the two are
    // one where they run on one carrier.
    let class_unproved = !beside_a_spline && (planes || [locus, kept_locus].contains(&Locus::Row));
    let regular = if class_unproved {
        let decided = |read: &Result<bool, JoinUndecided>| match read {
            Ok(one) => *one || !planes,
            Err(_) => false,
        };
        let read = geom_core::k_stats::sealed(pair_decides).splice_where(decided);
        match read {
            Ok(one) if one || !planes => one,
            _ => return by_carrier(),
        }
    } else {
        pair_decides()?
    };
    if regular {
        join(planes, None, None)
    } else {
        Ok(None)
    }
}

/// **Whether two shared rows run along one iso family of either wall's
/// chart**: each edge's own row, read over its own span
/// ([`geom_brep::SharedRow::family_on`]). One wall is enough, since one
/// family has one member through a regular point.
///
/// # Errors
///
/// A row's coefficient in the band.
fn one_row_family<T: Decide>(
    edges: [crate::live::EdgeView<'_, T>; 2],
    walls: [(geom_brep::SurfaceKey, &geom::Surface<T>); 2],
    band: Band,
) -> Result<bool, Indeterminate> {
    let family = |d: crate::live::EdgeView<'_, T>, wall| {
        let Some(c) = d.certified() else {
            return Ok(None);
        };
        match c.description() {
            geom_brep::EdgeDescription::Intersection {
                pair,
                selector:
                    geom_brep::CurveSelector::Structural(geom_brep::Structural::SharedRow(row)),
            } => row.family_on(*pair, wall, c.params(), band),
            _ => Ok(None),
        }
    };
    for wall in walls {
        let [first, second] = edges;
        if let (Some(a), Some(b)) = (family(first, wall)?, family(second, wall)?)
            && a == b
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// **The class of a pair with a spline face at the join's vertex `w`**,
/// at its point `p`: read once from each of `edges`, a spline face at
/// that edge's own parameter of `w` on its image in the face's chart
/// ([`crate::pcurves::seam_face_at`]), the reading the pair's edges were
/// described by at their middles. Transverse only where both edges read
/// it so.
///
/// The chart's point there is the vertex by two certificates the edge
/// holds: its image is within ε of its carrier over the whole edge, ends
/// included (geom-brep's README, C4), and its carrier's ends are pinned
/// within ε of its vertices (tier 3's check 2). So the wall's normal is
/// read within 2 ε of `p`, as at an edge's middle it is within ε.
///
/// `None` where the vertex lies on an interior crease run of a spline
/// face's chart: each edge has the face's normal on its own side of the
/// run and the pair has no one class there, so the vertex is one the knot
/// structure puts there, by its multiplicity and not by how far the
/// normal turns (module docs, on an edge's own crease).
///
/// # Errors
///
/// Either edge's reading undecided, or a spline face not read there.
fn class_beside_a_spline<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    w: VertexKey,
    edges: [(EdgeKey, crate::readback::EdgeSides); 2],
    p: geom_core::Point3<T>,
    reach: geom_brep::ReachBounds<'_, T>,
    band: Band,
) -> Result<Option<geom_brep::DihedralClass>, JoinReading> {
    use crate::pcurves::SeamUnread;
    use geom_brep::DihedralClass::{Smooth, Transverse};
    let mut class = Transverse;
    for (e, sides) in edges {
        let at_w = Piece::of(body, e, w).map(|piece| (piece.curve.carrier(), piece.at_w));
        let tangent = at_w.map(|(carrier, t)| geom_brep::Station::on(carrier, t).tangent());
        let face = |side: crate::readback::EdgeSide| {
            let surface = body.proven_face(side.face).expect_described();
            crate::pcurves::seam_face_at(body, side.half_edge, surface, at_w, band)
                .ok_or(JoinReading::SplineFace(SplineFaceUnread::Unplaced))
        };
        let faces = [face(sides.plus)?, face(sides.minus)?];
        for side in &faces {
            match side.interior_crease(band) {
                None => {}
                Some(Ok(_)) => return Ok(None),
                Some(in_band) => {
                    return Err(JoinReading::SplineFace(SplineFaceUnread::NoNormal(in_band)));
                }
            }
        }
        match crate::pcurves::seam_reading(faces, p, tangent, reach, band) {
            Ok(Transverse) => {}
            Ok(Smooth) => class = Smooth,
            Err(SeamUnread::Lever(e)) => return Err(JoinReading::Regularity(e.diag())),
            Err(SeamUnread::Crease(reading)) => {
                return Err(JoinReading::SplineFace(SplineFaceUnread::NoNormal(reading)));
            }
            Err(SeamUnread::SmoothAtAFit) => {
                return Err(JoinReading::SplineFace(SplineFaceUnread::SmoothAtAFit));
            }
        }
    }
    Ok(Some(class))
}

/// One edge of a join at `w`, read off the arena once: its certified
/// curve, its parameters at `w` and at its far end, whether its interval
/// starts at `w`, and its far vertex's point.
#[derive(Clone, Copy)]
struct Piece<'b, T: Real> {
    curve: &'b geom_brep::EdgeCurve<T>,
    at_w: T,
    at_far: T,
    starts_at_w: bool,
    far: geom_core::Point3<T>,
}

impl<'b, T: Decide> Piece<'b, T> {
    fn of(body: &'b Body<T>, e: EdgeKey, w: VertexKey) -> Option<Self> {
        let curve = body.edge(e)?.certified()?;
        let (t0, t1) = curve.params();
        let (start, end) = body.edge_vertices(e)?;
        let starts_at_w = start == w;
        let far = if starts_at_w { end } else { start };
        Some(Self {
            curve,
            at_w: if starts_at_w { t0 } else { t1 },
            at_far: if starts_at_w { t1 } else { t0 },
            starts_at_w,
            far: *body.get_point(body.get_vertex(far)?.point)?,
        })
    }

    /// The stored carrier, which a periodic spline's loop runs on
    /// through `w`.
    fn carrier(&self) -> &'b geom_brep::StatedCurve<T> {
        self.curve.stored_carrier()
    }

    /// Whether the edge runs on a spline.
    fn on_a_spline(&self) -> bool {
        matches!(
            self.carrier().kind(),
            geom::CurveKind::Nurbs | geom::CurveKind::Periodic
        )
    }

    /// The edge as [`spline_corner`] reads it.
    fn stretch(&self) -> Stretch<'b, T> {
        Stretch {
            stated: self.carrier(),
            carrier: self.curve.carrier(),
            at_w: self.at_w,
            at_far: self.at_far,
            starts_at_w: self.starts_at_w,
        }
    }

    /// `other`'s far parameter where it is this carrier's own run on
    /// through `w`: by the one statement the two are pieces of
    /// ([`carried_far`]). `None` where they are stated apart, whatever their
    /// numbers.
    ///
    /// # Errors
    ///
    /// As [`carried_far`].
    fn carried(&self, other: &Piece<'_, T>, band: Band) -> Result<Option<T>, Indeterminate> {
        let (kept, gone) = (self.carrier(), other.carrier());
        let at = (other.at_w, other.at_far);
        carried_far(kept, self.at_w, self.starts_at_w, gone, at, band)
    }

    /// `other`'s far parameter where this carrier runs on through `w` over
    /// the whole of `other`: carried ([`Piece::carried`]), or every station
    /// of `other` read on this carrier and the last of them past `w`
    /// ([`runs_on`]). `None` where one reads off, as one past a spline's end
    /// does, or the last stands on this edge's own side of `w`.
    ///
    /// # Errors
    ///
    /// [`Piece::carried`]'s and [`runs_on`]'s.
    fn spans(&self, other: &Piece<'_, T>, band: Band) -> Result<Option<T>, geom::CarrierRefusal>
    where
        T: geom::StoresFoot,
    {
        match self.carried(other, band)? {
            Some(far) => Ok(Some(far)),
            None => Ok(runs_on(self, &self.walk(other, band), band)?.map(|(far, _)| far)),
        }
    }

    /// `other` walked onto this carrier from `w` ([`walk`]).
    fn walk(&self, other: &Piece<'_, T>, band: Band) -> Vec<Station<'b, T>>
    where
        T: geom::StoresFoot,
    {
        walk(
            self.carrier(),
            self.at_w,
            other.carrier(),
            (other.at_w, other.at_far),
            other.far,
            band,
        )
    }
}

/// A stretch of a carrier from a vertex `w`: the curve as it is stated, the
/// one the edge reads (a periodic spline's clamped view), and the parameters
/// at `w` and at the far end.
struct Stretch<'c, T: Real> {
    stated: &'c geom_brep::StatedCurve<T>,
    carrier: &'c geom::Curve3<T>,
    at_w: T,
    at_far: T,
    starts_at_w: bool,
}

impl<T: Decide> Stretch<'_, T> {
    /// The unit direction the edge leaves `w` in, and, of a spline, how far
    /// along it that direction is known to ε.
    ///
    /// A line's and a conic's direction is exact, and has no arm of its own.
    /// An image in one chart does not say what else cut its curve, so a
    /// spline's is read off the fit. A fit is certified to lie within ε of
    /// its curve, which says nothing of a direction by itself. It does where
    /// the curve has the fit's own form over the fit's last span: its degree
    /// `p` and its weights `W`, which lie within a ratio `ρ` of each other.
    /// That form is assumed, and not proved. Where it fails, two edges of one
    /// curve can read as a corner: the vertex stays, on a body that is right
    /// but for an edge drawn in two
    /// (work/sectarms/a-merged-rim-edge-no-longer-says-which-plane-cut-it).
    /// The two then differ by `D / W`, `D`
    /// a polynomial of degree `p` no larger than `ε max W`, and Markov's
    /// inequality bounds `D′` by `2p²ε max W / Δt` and `W′` by
    /// `p² max W / Δt` over a span `Δt` wide. So the derivative at its end is
    /// known to `3p²ρε / Δt`, and the direction to ε at the arm
    /// `|C′| Δt / 3p²ρ`. The span is the one from `w` to the nearest knot, or
    /// to the edge's far end, where the certificate ends.
    ///
    /// # Errors
    ///
    /// Whether a knot stands at `w`, undecided, or the arm not decided to be
    /// any length: the spline has no speed there.
    fn leaves(&self, band: Band) -> Result<(geom_core::Vec3<T>, Option<T>), JoinReading> {
        let along = self.carrier.ders1(self.at_w).1;
        let along = if self.starts_at_w { along } else { -along };
        let geom::Curve3::Nurbs(n) = self.carrier else {
            return Ok((along.normalize(), None));
        };
        let knots = n.knot_values();
        let mut width = (self.at_far - self.at_w).abs();
        for k in knots.breakpoints() {
            let apart = geom_core::k_stats::param_order(EdgeJoinRead::KnotApart, k, self.at_w)
                .map_err(|e| JoinReading::Crease(e.erased()))?;
            if apart != Sign::Zero {
                width = width.min((k - self.at_w).abs());
            }
        }
        let p = knots.degree();
        let bound = core::iter::repeat_n(T::one(), 3 * p.pow(2)).fold(T::zero(), |a, b| a + b);
        let weights = n.held_weights().iter().copied();
        let most = weights.clone().fold(T::zero(), T::max);
        let ratio = weights.fold(T::one(), |ratio, w| ratio.max(most / w));
        let arm = along.norm() * width / (bound * ratio);
        crate::validate::decide_nonzero(EdgeJoinRead::SplineDirection, Margin::of(arm), band)
            .map_err(|e| JoinReading::Direction(e.erased()))?;
        Ok((along.normalize(), Some(arm)))
    }
}

/// What two edges of one chart, a spline among them, are at their vertex
/// ([`spline_corner`]).
enum SplineCorner<T> {
    /// One stated carrier, each edge the other's run on
    /// ([`carried_far`]), and `gone`'s far parameter on it.
    Same(T),
    /// The two turn there, or come back on each other.
    Corner,
    /// They run on into each other and are stated apart: one curve by what is
    /// read, whose far parameter nothing reads yet
    /// (work/splice/a-spline-join-beside-another-carrier-has-no-far-parameter).
    Smooth,
}

/// **Whether two edges of one chart, a spline among them, are one curve
/// through their vertex.** Two stretches of one stated carrier that meet at
/// one place on it, end to end, are. Otherwise the two are a corner where
/// the directions they leave the vertex in are definitely not opposite: `u`
/// and `v` miss that by `|u + v|`, read at the shorter arm over which a
/// spline's direction is known ([`Stretch::leaves`]). Two fits of one curve,
/// one on each side of the vertex, miss it by up to 2ε there, which is no
/// corner.
///
/// # Errors
///
/// A reading the band leaves undecided, or a spline with no direction there.
fn spline_corner<T: Decide>(
    kept: &Stretch<'_, T>,
    gone: &Stretch<'_, T>,
    band: Band,
) -> Result<SplineCorner<T>, JoinReading> {
    let onto = |a: &Stretch<'_, T>, b: &Stretch<'_, T>| {
        let at = (b.at_w, b.at_far);
        carried_far(a.stated, a.at_w, a.starts_at_w, b.stated, at, band)
            .map_err(JoinReading::Carrier)
    };
    if let (Some(far), Some(_)) = (onto(kept, gone)?, onto(gone, kept)?) {
        return Ok(SplineCorner::Same(far));
    }
    let ((u, a), (v, b)) = (kept.leaves(band)?, gone.leaves(band)?);
    let ((Some(arm), _) | (None, Some(arm))) = (a, b) else {
        return Ok(SplineCorner::Corner);
    };
    let arm = b.map_or(arm, |b| arm.min(b));
    // How far the end of the one tangent, `arm` long, stands from the other's
    // run on.
    let turn = Margin::norm3(u * arm + v * arm);
    let read = geom_core::k_stats::decide(EdgeJoinRead::Turns, turn, band)
        .map_err(|e| JoinReading::Carrier(e.erased()))?;
    Ok(if read == Sign::Zero {
        SplineCorner::Smooth
    } else {
        SplineCorner::Corner
    })
}

/// **`gone`, whose parameters `(gw, gx)` are at the vertex and at its far
/// end `far`, walked onto `carrier` from its parameter `tw` there**: the
/// foot of each of `gone`'s certification stations past the vertex in
/// turn, `far` last, each seeded at the last one's place (in the turn
/// nearest it, on a closed carrier), so a foot polished from its seed
/// follows the arc rather than settling on a nearer local minimum a long
/// arc away. The one walk both the join's reading ([`one_carrier`]) and the
/// joined edge's far parameter ([`joined_spec`]) take. The feet are places
/// to read ([`Station::on`]), which certify nothing. A clamped spline ends
/// with its domain, so a station past its end has no foot there. On an open
/// locus it is footed at that end and reads off it. On a closed one it lies
/// on the spline still and is footed past the spline's other end, on the
/// kept edge's own side of the vertex, which [`runs_on`] refuses.
fn walk<'c, T: geom::StoresFoot>(
    carrier: &'c geom::Curve3<T>,
    tw: T,
    gone: &geom::Curve3<T>,
    (gw, gx): (T, T),
    far: geom_core::Point3<T>,
    band: Band,
) -> Vec<Station<'c, T>> {
    let period = carrier.period();
    let mut from = tw;
    let mut feet = Vec::new();
    for i in 1..geom_brep::CERT_SAMPLES {
        let q = if i + 1 == geom_brep::CERT_SAMPLES {
            far
        } else {
            gone.eval(geom_brep::sample_param(gw, gx, i))
        };
        let foot = carrier.foot(q, from, band);
        #[expect(
            clippy::disallowed_methods,
            reason = "a foot's seed: the next sample's foot starts there. The last is taken as the far end's parameter, which no reading certifies (work/onehome/a-joins-periodic-far-end-is-read-off-a-foots-uncertified-parameter.md)"
        )]
        let seed = foot.seed();
        from = period.map_or(seed, |p| p.near(seed, from));
        feet.push(Station { foot, place: from });
    }
    feet
}

/// A station of one edge as a [`walk`] found it on another's carrier: its
/// foot, and the foot's place in the turn the walk reached it in.
struct Station<'c, T: Real> {
    foot: geom::Foot<'c, T>,
    place: T,
}

/// A station read on the carrier ([`Station::on`]).
#[derive(Clone, Copy)]
struct StationOn<T> {
    /// Its parameter, in the turn the walk reached it in.
    t: T,
    /// How far along, in metres, another candidate could lie
    /// ([`geom::OnCarrier::On`]).
    reach: Option<geom_core::solved::Reach>,
    zero: geom_core::MarginDiag,
}

impl<T: geom::StoresFoot> Station<'_, T> {
    /// Whether the station lies on the carrier ([`geom::Foot::on_carrier`]),
    /// with the parameter that reading certifies; `None` off it.
    fn on(&self, band: Band) -> Result<Option<StationOn<T>>, geom::CarrierRefusal> {
        Ok(match self.foot.on_carrier(band)? {
            geom::OnCarrier::Off => None,
            geom::OnCarrier::On { t, margin, reach } => {
                let t = t.recorded();
                Some(StationOn {
                    t: self
                        .foot
                        .carrier()
                        .period()
                        .map_or(t, |p| p.near(t, self.place)),
                    reach,
                    zero: margin,
                })
            }
        })
    }
}

/// **Whether `station` stands past `at` on `carrier`, up it or down it as
/// `up` says**, at every candidate it stands for: the parameters' order,
/// and where its foot was searched, the arc between, metered at the least
/// speed over it ([`geom::carrier_speed::speed_inf_between`]), against the
/// foot's reach.
///
/// # Errors
///
/// The order's escalation, or, of a searched foot, one that stands at `at`
/// within the band, or whose candidates stand past it and short of it.
fn past<T: Decide>(
    carrier: &geom::Curve3<T>,
    station: StationOn<T>,
    at: T,
    up: bool,
    band: Band,
) -> Result<bool, Indeterminate> {
    use geom_core::k_stats::{decide_reported, gate_rejection, param_order};
    let beyond = if up { station.t - at } else { at - station.t };
    let row = EdgeJoinRead::OneCarrierPast;
    let Some(reach) = station.reach else {
        let order = param_order(row, beyond, T::zero()).map_err(Escalation::erased)?;
        return Ok(order == Sign::Positive);
    };
    let least = geom::carrier_speed::speed_inf_between(carrier, at, station.t);
    let arc = Margin::metered(beyond, least).either_way(Some(reach));
    let read = decide_reported(row, arc, band).map_err(Escalation::erased)?;
    match read.sign {
        Sign::Positive => Ok(true),
        Sign::Negative => Ok(false),
        Sign::Zero => Err(gate_rejection(row, read, band, geom_core::SizedPass::NonZero).erased()),
    }
}

/// Whether two edges are one carrier through their shared vertex
/// ([`one_carrier`]), and `gone`'s far parameter on `kept`'s carrier
/// where they are.
#[derive(Clone, Copy, Debug)]
enum OneCarrier<T> {
    /// One stated carrier: each edge runs the other's on
    /// ([`Piece::carried`]), so nothing is measured.
    Same(T),
    /// Every station of each edge read on the other's carrier, past the
    /// vertex; the Zero is the most any station misses by.
    On { far: T, zero: geom_core::MarginDiag },
    /// A clamped spline on either side, stated apart from the other. A station read off a spline can lie
    /// past the spline's end, so that reading does not say that the two
    /// edges are two loci
    /// (work/splice/a-spline-join-beside-another-carrier-has-no-far-parameter).
    Unread,
    /// A station read definitely off, or an edge that does not run on
    /// past the vertex.
    Off,
}

/// **Whether `kept` and `gone` are one carrier through `w`**: the locus
/// an `OnPair` edge states is its carrier, so two such edges are one
/// locus where they are one curve. Two pieces of one stated carrier are
/// that by structure ([`OneCarrier::Same`]). Otherwise each is walked
/// onto the other's carrier ([`Piece::walk`]) and every station read on it
/// ([`Station::on`]), the last past `w`, at every candidate it stands for,
/// on the side away from the carrier's own edge, so the two do not overlap.
/// Both are read ([`runs_on`]), so the answer does not hang on which edge the
/// join keeps: a short piece can lie within the band of a long one's carrier
/// while the long one runs clear of the short one's. A station read
/// definitely off answers [`OneCarrier::Off`] whatever the others read.
///
/// # Errors
///
/// A station's reading the band leaves undecided, or a spline's walk
/// that could not run, where no station reads off.
fn one_carrier<T: geom::StoresFoot>(
    kept: &Piece<'_, T>,
    gone: &Piece<'_, T>,
    band: Band,
) -> Result<OneCarrier<T>, geom::CarrierRefusal> {
    if let (Some(far), Some(_)) = (kept.carried(gone, band)?, gone.carried(kept, band)?) {
        return Ok(OneCarrier::Same(far));
    }
    if [kept, gone]
        .iter()
        .any(|p| RunsOn::of(p.carrier()) == RunsOn::ClampedSpline)
    {
        return Ok(OneCarrier::Unread);
    }
    let (onto_kept, onto_gone) = (kept.walk(gone, band), gone.walk(kept, band));
    // Off on either is the answer, whatever the other leaves undecided.
    let kept_read = runs_on(kept, &onto_kept, band);
    if matches!(kept_read, Ok(None)) {
        return Ok(OneCarrier::Off);
    }
    let gone_read = runs_on(gone, &onto_gone, band);
    if matches!(gone_read, Ok(None)) {
        return Ok(OneCarrier::Off);
    }
    let (Some((far, a)), Some((_, b))) = (kept_read?, gone_read?) else {
        return Ok(OneCarrier::Off);
    };
    Ok(OneCarrier::On {
        far,
        zero: geom_core::MarginDiag::worst(a, b),
    })
}

/// **Whether `stations`, [`walk`]ed onto `onto`'s carrier, lie on it and run
/// on past `w`**, away from `onto`'s own edge: the last one's parameter, and
/// the most any of them misses by; `None` where one reads off, or the last
/// reads on the edge's own side.
///
/// # Errors
///
/// The first reading left undecided, where none reads off. An undecided last
/// station stands nowhere past `w`.
fn runs_on<T: geom::StoresFoot>(
    onto: &Piece<'_, T>,
    stations: &[Station<'_, T>],
    band: Band,
) -> Result<Option<(T, geom_core::MarginDiag)>, geom::CarrierRefusal> {
    let mut zero = None;
    let mut undecided = None;
    let mut last = None;
    for station in stations {
        last = match station.on(band) {
            Ok(Some(on)) => {
                zero = geom_core::MarginDiag::worst_of(zero, Some(on.zero));
                Some(on)
            }
            Ok(None) => return Ok(None),
            Err(why) => {
                undecided.get_or_insert(why);
                None
            }
        };
    }
    if let Some(last) = last {
        match past(onto.carrier(), last, onto.at_w, !onto.starts_at_w, band) {
            Ok(true) => {}
            Ok(false) => return Ok(None),
            Err(why) => {
                undecided.get_or_insert(why.into());
            }
        }
    }
    match undecided {
        Some(why) => Err(why),
        None => Ok(last.map(|on| on.t).zip(zero)),
    }
}

/// `e`'s carrier tangent at its end `w`.
fn tangent_at<T: Decide>(
    body: &Body<T>,
    d: crate::live::EdgeView<'_, T>,
    w: VertexKey,
) -> Option<geom_core::Vec3<T>> {
    let c = d.certified()?;
    let (t0, t1) = c.params();
    let start = body.get_half_edge(d.record().he_plus)?.start;
    Some(c.carrier().ders1(if start == w { t0 } else { t1 }).1)
}

/// Every joinable vertex of `body`, in vertex-arena order: the vertices
/// an op's output must not hold (maximal edges), read through the one
/// predicate the join takes them by.
///
/// # Errors
///
/// [`JoinUndecided`] for the first vertex, in arena order, whose
/// reading lands in `band`.
pub fn joinable_vertices<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    band: Band,
) -> Result<Vec<VertexKey>, JoinUndecided> {
    let none = Freed::default();
    let pass = Pass::of(body, &none);
    let mut out = Vec::new();
    for (w, _) in body.vertices() {
        if joinable(body, w, &pass, band)?.is_some() {
            out.push(w);
        }
    }
    Ok(out)
}

/// **Tier 3's check 11, read** (`docs/DESIGN.md`, maximal edges; Ev's
/// PR 4251 ruling): every vertex of `body`, in vertex-arena order, that
/// the join's own predicate takes (`Ok`) or cannot decide in `band`
/// (`Err`). A finished body holds neither: every finisher ends with the
/// join, and a reading in the band is a size the run's tolerance cannot
/// tell from a regular point, which a tighter tolerance can.
pub(crate) fn joinable_at_rest<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    band: Band,
) -> Vec<Result<VertexKey, JoinUndecided>> {
    let none = Freed::default();
    let pass = Pass::of(body, &none);
    body.vertices()
        .filter_map(|(w, _)| match joinable(body, w, &pass, band) {
            Ok(Some(_)) => Some(Ok(w)),
            Ok(None) => None,
            Err(undecided) => Some(Err(undecided)),
        })
        .collect()
}

/// **Why the join refused**, as a door that is not the boolean carries
/// it ([`crate::MergeCoplanarError::Join`],
/// [`crate::ReplaceFaceError::Join`]): typed, keyless, and worded with
/// one recourse.
#[derive(Clone, Debug, PartialEq)]
pub enum JoinRefusal {
    /// A regularity or chart-class reading at a vertex landed in the
    /// band ([`BooleanError::JoinUndecided`]).
    Undecided(JoinUndecided),
    /// The joined edge's carrier has no period (a closed join), or no
    /// reading of the other edge's far end (a spline that ends before it),
    /// to run it on
    /// ([`BooleanError::JoinCarrierUnsupported`]).
    CarrierUnsupported {
        /// The carrier's kind.
        carrier: geom::CurveKind,
        /// Whether the join closes.
        closed: bool,
    },
    /// The kill, the re-description or the re-mint refused on a body
    /// that passed tier 2: every other [`BooleanError`] the join
    /// raises ([`JoinRefusal::of`]). That mixes causes: Euler
    /// certification's limit, which user geometry reaches at a build;
    /// the pair rule's refusal over the joined span (a seam's lever
    /// rung, its undecided jet, a mixed seam); and the bug-only
    /// [`BooleanError::JoinDesync`]. A build ends in the last resort
    /// ([`geom_core::KERNEL_LIMIT_RECOURSE`]), the one ending honest
    /// across that mix; read over a body at rest or a file, it is a
    /// stored contradiction and ends in the door's defect ending.
    Kernel {
        /// The boolean refusal's kind.
        kind: BooleanErrorKind,
    },
}

/// A refusal kind as its variant's name.
fn error_kind_word(kind: BooleanErrorKind) -> String {
    format!("{kind:?}")
}

impl JoinRefusal {
    /// The join door's refusal, typed for a door that is not the
    /// boolean.
    #[must_use]
    pub fn of(refusal: &BooleanError) -> Self {
        match refusal {
            BooleanError::JoinUndecided(e) => Self::Undecided(e.clone()),
            BooleanError::JoinCarrierUnsupported {
                carrier, closed, ..
            } => Self::CarrierUnsupported {
                carrier: *carrier,
                closed: *closed,
            },
            other => Self::Kernel { kind: other.kind() },
        }
    }
}

impl JoinRefusal {
    /// This refusal's text read at `at`: a reading in band ends in the
    /// join's lever, a poisoned one with the door's unreadable-margin
    /// note ([`geom_brep::recourse::unreadable_margin_note`]), a refused
    /// kill or re-mint as [`Self::Kernel`] says, and a defect in the
    /// door's defect ending ([`geom_brep::recourse::defect_ending`]).
    /// `None` writes the payload alone, its `Display`.
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        const IMAGE: &str = "two edges meeting at a vertex on one surface read their family off a chart image \
             that did not derive";
        match self {
            Self::Undecided(JoinUndecided {
                reading:
                    JoinReading::Regularity(diag)
                    | JoinReading::Crease(diag)
                    | JoinReading::Carrier(diag)
                    | JoinReading::SplineFace(SplineFaceUnread::NoNormal(Err(diag))),
                ..
            })
            | Self::Undecided(JoinUndecided {
                reading: JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Undecided(diag)),
                ..
            }) => {
                write!(f, "{JOIN_SUBJECT} is undecided ({})", diag.payload())?;
                join_ending(f, diag, at)
            }
            Self::Undecided(JoinUndecided {
                reading: JoinReading::Direction(diag),
                ..
            }) => {
                write!(f, "{DIRECTION_SUBJECT} is undecided ({})", diag.payload())?;
                join_ending(f, diag, at)
            }
            Self::Undecided(JoinUndecided {
                reading: JoinReading::CarrierUnwalked(why),
                ..
            }) => write!(f, "{}", UnwalkedCarrier(*why)),
            Self::Undecided(JoinUndecided {
                reading: JoinReading::SplineFace(why),
                ..
            }) => write!(f, "{why}"),
            Self::Undecided(JoinUndecided {
                reading: JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Image(e)),
                ..
            }) => {
                // The image's refusal ends by its own ending at this door:
                // an incidence read by the one map (D3), a lane gap "not
                // yet", an escalation once, as its decision ends it.
                write!(f, "{IMAGE}: {}", geom_brep::recourse::read_at(e, at))
            }
            Self::CarrierUnsupported { carrier, closed } => write!(
                f,
                "two edges meet at a vertex on one {} carrier, which the join cannot run an \
                 edge on {} beside the other edge's carrier yet \
                 (work/splice/a-spline-join-beside-another-carrier-has-no-far-parameter); there \
                 is no way through this yet",
                carrier.name(),
                if *closed {
                    "over a whole period"
                } else {
                    "through the vertex"
                }
            ),
            Self::Kernel { kind } => {
                write!(
                    f,
                    "the join of two edges meeting at a vertex on one curve refused ({})",
                    error_kind_word(*kind)
                )?;
                match at {
                    Some(at) if at.is_build() => {
                        write!(f, ". {}", geom_core::KERNEL_LIMIT_RECOURSE)
                    }
                    at => geom_brep::recourse::defect_ended(f, at),
                }
            }
        }
    }
}

geom_brep::ended_by_write!(JoinRefusal);

/// How the join door ends a margin at `at` ([`JoinRefusal`]): the join's
/// lever, with the door's note where the margin could not be read.
fn join_ending(
    f: &mut core::fmt::Formatter<'_>,
    diag: &Indeterminate,
    at: Option<geom_brep::recourse::ReadAt>,
) -> core::fmt::Result {
    match at {
        None => Ok(()),
        Some(at) if at.is_build() => write!(f, ". {}", diag.ending(JOIN_LEVER)),
        Some(at) => write!(
            f,
            ". {}",
            diag.ending_noted(JOIN_LEVER, geom_brep::recourse::unreadable_margin_note(at))
        ),
    }
}

impl<T: Decide + crate::props::AtRestPolicy> Body<T> {
    /// The door [`Construct::join_edges`](crate::construction::Construct::join_edges) forwards to;
    /// documented there.
    // pcurve-posture: Completes — kills through `kev_describing`, on that entry's terms, drops the
    // dead cells' rows, and completes the faces the joined edge bounds (`complete_kept_faces`)
    pub(crate) fn join_edges(
        &mut self,
        band: Band,
        tol: Tol,
    ) -> Result<Vec<EdgeJoin>, BooleanError> {
        // Nothing to join: no clone. Every reading in the band refuses
        // here, before any kill.
        if joinable_vertices(self, band)
            .map_err(JoinFault::Undecided)?
            .is_empty()
        {
            return Ok(Vec::new());
        }
        // Staged: a refusal past the first kill leaves `self` as found.
        let mut work = self.clone();
        let mut staged = work.begin_surgery();
        let (joined, dead, _) = join_all(&mut staged, band, tol, &|_| true, &Freed::default())?;
        staged.drop_rows(dead);
        staged.sweep_and_close();
        self.adopt(work);
        Ok(joined)
    }

    /// The door [`Construct::join_edges_within`](crate::construction::Construct::join_edges_within) forwards to;
    /// documented there.
    // pcurve-posture: Completes — `join_edges` over the vertices it is handed, on the same terms
    pub(crate) fn join_edges_within(
        &mut self,
        band: Band,
        tol: Tol,
        within: &dyn Fn(VertexKey) -> bool,
    ) -> Result<Vec<EdgeJoin>, BooleanError> {
        let mut body = self.begin_surgery();
        let (joined, dead, _) = join_all(&mut body, band, tol, within, &Freed::default())?;
        if joined.is_empty() {
            // No kill ran: the body is as the caller handed it, so this
            // call has no postcondition to sweep.
            return Ok(joined);
        }
        body.drop_rows(dead);
        body.sweep_and_close();
        Ok(joined)
    }
}

/// **Why a join refused**, before a door says it in its own type: the
/// Boolean's is its `From`, and a door that is not the Boolean carries that
/// one as a [`JoinRefusal`].
#[derive(Clone, Debug)]
pub(crate) enum JoinFault {
    /// A reading at the vertex landed in the band.
    Undecided(JoinUndecided),
    /// The joined edge's carrier has no reading of the far end.
    CarrierUnsupported {
        /// The kept edge.
        edge: EdgeKey,
        /// Its carrier's kind.
        carrier: geom::CurveKind,
        /// Whether the join closes.
        closed: bool,
    },
    /// The body contradicts what the predicate read of it.
    Desync {
        /// What does.
        what: &'static str,
    },
    /// The kill or the re-mint refused.
    Euler(EulerOpError),
    /// The pair rule's reading over the joined span is undecided.
    Seam(geom_brep::MustCarryEscalation),
    /// The joined span is smooth at one station and a corner at another.
    Mixed {
        /// The kept edge.
        edge: EdgeKey,
        /// The two stations.
        stations: Option<geom_brep::MixedStations>,
    },
    /// The joined edge was not described again.
    Described(DescribeRefusal),
}

impl From<EulerOpError> for JoinFault {
    fn from(e: EulerOpError) -> Self {
        Self::Euler(e)
    }
}

/// What [`join_all`] made: the joins in order, the half-edges they
/// killed, and the class Zero of each join that acted on one.
pub(crate) type Joined = (Vec<EdgeJoin>, Vec<HalfEdgeKey>, Vec<ClassZero>);

/// [`Body::join_edges`](crate::construction::Construct::join_edges)' loop, on the staged body.
pub(crate) fn join_all<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    band: Band,
    tol: Tol,
    within: &dyn Fn(VertexKey) -> bool,
    freed: &Freed,
) -> Result<Joined, JoinFault> {
    let mut joined = Vec::new();
    let mut dead = Vec::new();
    let mut zeros = Vec::new();
    loop {
        let pass = Pass::of(body, freed);
        let mut next = Vec::new();
        for (w, _) in body.vertices().filter(|&(w, _)| within(w)) {
            // question-mark: not-a-search — join_all is a fixpoint: each point's joins are read on
            // the body the last ones left.
            next = joins_at(body, w, &pass, band).map_err(JoinFault::Undecided)?;
            if !next.is_empty() && next.iter().all(|&(v, _)| within(v)) {
                break;
            }
            next.clear();
        }
        if next.is_empty() {
            return Ok((joined, dead, zeros));
        }
        for (w, join) in next {
            if let Some(margin) = join.class {
                zeros.push(ClassZero {
                    gone: join.gone,
                    kept: join.kept,
                    margin,
                });
            }
            if let Some(gone) = body.get_edge(join.gone) {
                dead.extend([gone.he_plus, gone.he_minus]);
            }
            // question-mark: not-a-search — join_all is a fixpoint: each join is read on the body the
            // last one left.
            join_one(body, w, &join, band, tol)?;
            complete_kept_faces(body, join.kept, tol);
            // A closed join's survivor is conventional unless another edge
            // still ends there (a seam strut on the rim it closed).
            let conventional = (join.closed && crate::cell::is_conventional_vertex(body, join.far))
                .then_some(join.far);
            joined.push(EdgeJoin {
                vertex: w,
                gone: join.gone,
                kept: join.kept,
                conventional,
            });
        }
    }
}

/// **The faces `kept` bounds, completed** after a join grew it. The kill
/// leaves `kept`'s halves rowless on a face the site mint does not write,
/// and a joined body's faces are read before any finish completes them:
/// the Boolean carries its operands' contact records over the join, and a
/// record on a face with a gap reads as unread
/// (`a_blend_names_a_line_contact_as_its_site::bridged_tubes_lose_their_self_contact`).
fn complete_kept_faces<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    kept: EdgeKey,
    tol: Tol,
) {
    complete_faces_beside(body, &[kept], |_| true, tol);
}

/// **`gone`'s far parameter, carried**: where the two edges are pieces of
/// one stated curve ([`geom_brep::StatedCurve::states_as`]), `gone`'s
/// interval is one of `kept`'s carrier with the vertex at one end, so its
/// far end is the joined edge's far parameter, named as `kept` reads the
/// curve ([`geom_brep::StatedCurve::param_of`]) in the turn `kept`'s own
/// parameter `tw` names the vertex in. `None` where they are two
/// statements, whatever their numbers, or where that far end does not lie
/// past `tw` away from `kept`.
///
/// That the two are one curve is a fact of how they were made and no
/// comparison of values, so a box joins by it where its witness does. That
/// they meet on it at one place is a second fact:
///
/// - **a line, a conic, a spiric** passes a point once in a turn, and both
///   edges name the vertex by a parameter read off that one vertex. So the
///   place is one, and nothing is asked. A vertex moved by up to the band
///   keeps its edges' parameters, and on a needle of an ellipse two places
///   that near one point can stand on either side of the tip, far apart
///   along the curve. That needs the tip's radius of curvature, `b²/a`,
///   under about an eighth of the band. An edge described as an
///   `Intersection` is certified transverse at a margin that is that radius
///   at the tip, so none there is so thin. One described `OnPair` is not
///   asked that (*Not yet* excluded:
///   `work/nearcopy/an-on-pair-ellipse-as-thin-as-the-band-joins-across-its-tip.md`).
/// - **a spline** can pass a point twice, with a loop between. So it is
///   asked whether the arc between the two parameters is within the band
///   ([`EdgeJoinRead::OnePlace`]), metered at the greatest speed there, so
///   that a decided zero bounds the arc. A definite arc carries nothing.
///
/// # Errors
///
/// A spline's arc between the two parameters, undecided: over a box as wide
/// along the curve as the band, at a scalar that keeps no form of its
/// values.
fn carried_far<T: Decide>(
    carrier: &geom_brep::StatedCurve<T>,
    tw: T,
    backward: bool,
    gone: &geom_brep::StatedCurve<T>,
    (gw, gx): (T, T),
    band: Band,
) -> Result<Option<T>, Indeterminate> {
    let (Some(at_w), Some(far)) = (carrier.param_of(gone, gw), carrier.param_of(gone, gx)) else {
        return Ok(None);
    };
    let (at_w, far) = match carrier.period() {
        // Each end certified on its vertex, so no parameter here is half a
        // turn wide, and the turn is always named.
        Some(period) => match period.near_turns(at_w, tw) {
            Some(0) => (at_w, far),
            Some(turns) => (period.moved(at_w, turns), period.moved(far, turns)),
            None => return Ok(None),
        },
        None => (at_w, far),
    };
    let passes_twice = matches!(
        carrier.kind(),
        geom::CurveKind::Nurbs | geom::CurveKind::Periodic
    );
    if passes_twice {
        let speed = geom::carrier_speed::speed_sup_between(carrier, at_w, tw);
        let arc = Margin::metered_sup(at_w - tw, speed);
        let place = geom_core::k_stats::decide(EdgeJoinRead::OnePlace, arc, band);
        if place.map_err(Escalation::erased)? != Sign::Zero {
            return Ok(None);
        }
    }
    let past = if backward { tw - far } else { far - tw };
    let pick = geom_core::k_stats::respell(EdgeJoinRead::CarriedFar, Margin::of(past), "F39");
    Ok(matches!(pick, geom_core::k_stats::Pick::Positive).then_some(far))
}

/// **The far parameter of a join that is not closed, short of a whole
/// turn**: `read`, with how far along another candidate for it could lie,
/// run on from the kept edge's interval `(t0, t1)`, past `t0` where
/// `backward`. Such a join spans less than a turn of a loop, so on a carrier
/// with a period one read past a turn is held to the turn, and only where
/// `far` is the kept edge's own far end, the rounding of a walk that came
/// round to it; `None` on anything else read past a turn.
fn short_of_a_turn<T: Decide>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    backward: bool,
    (read, reach): (T, Option<geom_core::solved::Reach>),
    far: geom_core::Point3<T>,
    band: Band,
) -> Option<T> {
    let Some(period) = carrier.period() else {
        return Some(read);
    };
    let (start, turn, room) = if backward {
        let turn = t1 - period.length();
        (t1, turn, read - turn)
    } else {
        let turn = t0 + period.length();
        (t0, turn, turn - read)
    };
    // The arc left to the turn, metered at the least speed over it, short at
    // every candidate the parameter stands for. The whole carrier's least
    // speed would read a thin ellipse's arc at its fast vertex a fraction of
    // its length.
    let least = geom::carrier_speed::speed_inf_between(carrier, read, turn);
    let room = Margin::metered(room, least);
    let row = EdgeJoinRead::FarShortOfATurn;
    let short = match reach {
        Some(reach) => geom_core::k_stats::decide(row, room.less_reach(reach), band),
        None => geom_core::k_stats::decide(row, room, band),
    };
    if matches!(short, Ok(Sign::Positive)) {
        return Some(read);
    }
    let gap = Margin::of((far - carrier.eval(start)).norm());
    let back = geom_core::k_stats::decide(EdgeJoinRead::FarATurnOn, gap, band);
    matches!(back, Ok(Sign::Zero)).then_some(turn)
}

/// The joined edge's spec: `kept`'s carrier over its interval run on
/// through `w` to `gone`'s far end, its description restated over the
/// new interval. The far end's parameter is a whole period on where the
/// join closes on a periodic carrier; otherwise the one the join's
/// carrier reading walked to ([`one_carrier`]), or `gone`'s own where
/// `gone` lies on `kept`'s very carrier ([`Piece::carried`]), or, where the
/// join does not close, the last station of `gone` walked onto the carrier
/// ([`Piece::walk`]) and read on it ([`Station::on`]). On a clamped spline
/// every station of `gone` is read there ([`Piece::spans`]).
fn joined_spec<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    w: VertexKey,
    join: &Join<T>,
    band: Band,
) -> Result<geom_brep::EdgeCurveSpec<T>, JoinFault> {
    let desync = |what| JoinFault::Desync { what };
    let (Some(kp), Some(gp)) = (Piece::of(body, join.kept, w), Piece::of(body, join.gone, w))
    else {
        return Err(desync("a joined edge is not certified"));
    };
    let kept = kp.curve;
    let carrier = kp.carrier();
    let (t0, t1) = kept.params();
    let backward = kp.starts_at_w;
    let far = gp.far;
    let carried = match join.run_on {
        Some(Some(far)) => Some(far),
        Some(None) => {
            return Err(JoinFault::CarrierUnsupported {
                edge: join.kept,
                carrier: carrier.kind(),
                closed: join.closed,
            });
        }
        // A closed join on a carrier with a period runs once round, below,
        // whatever `gone` names.
        None if join.closed && carrier.period().is_some() => None,
        None => kp.carried(&gp, band).map_err(|diag| {
            JoinFault::Undecided(JoinUndecided {
                vertex: w,
                reading: JoinReading::Carrier(diag),
            })
        })?,
    };
    // A closed join on a periodic carrier runs once round, so its far end
    // is a whole period on, by the carrier's own period (`Curve3::period`;
    // at `Interval`, τ's enclosure), even where `gone` is on the very
    // carrier: its own far end names the same point only up to rounding,
    // and a span a unit in the last place past a turn is no view of the
    // loop. A carrier with no period closes where `gone` does.
    let tx = match (join.closed, carrier.period()) {
        (true, Some(period)) => {
            if backward {
                t1 - period.length()
            } else {
                t0 + period.length()
            }
        }
        _ => match carried {
            Some(tx) => tx,
            None if join.closed => {
                return Err(JoinFault::CarrierUnsupported {
                    edge: join.kept,
                    carrier: carrier.kind(),
                    closed: true,
                });
            }
            None => {
                let unsupported = JoinFault::CarrierUnsupported {
                    edge: join.kept,
                    carrier: carrier.kind(),
                    closed: false,
                };
                let undecided = |refusal| {
                    JoinFault::Undecided(JoinUndecided {
                        vertex: w,
                        reading: JoinReading::carrier(refusal),
                    })
                };
                // A clamped spline has an end to run past, and no turn.
                if RunsOn::of(carrier) == RunsOn::ClampedSpline {
                    kp.spans(&gp, band).map_err(undecided)?.ok_or(unsupported)?
                } else {
                    let feet = kp.walk(&gp, band);
                    // The parameter is stored, so it is one the carrier's
                    // reading certifies, never a foot's place alone.
                    let Some(last) = feet.last() else {
                        return Err(unsupported);
                    };
                    let on = last.on(band).map_err(undecided)?;
                    let Some(StationOn { t: read, reach, .. }) = on else {
                        return Err(unsupported);
                    };
                    short_of_a_turn(carrier, (t0, t1), backward, (read, reach), far, band)
                        .ok_or(unsupported)?
                }
            }
        },
    };
    let (a, b) = if backward { (tx, t1) } else { (t0, tx) };
    // A declaration's parameter is affine in the carrier's, so the kept
    // edge's runs on over the joined span exactly as a split restricts
    // it; certification re-meters it.
    let declared = kept.authority().declared().map(|mc| {
        let span = t1 - t0;
        mc.restrict((a - t0) / span, (b - t0) / span)
    });
    // The join's refusal of a pair or an image the rule refuses over
    // the joined span.
    let refused = |refusal| match refusal {
        geom_brep::PairRefusal::InBand(escalation) => JoinFault::Seam(escalation),
        geom_brep::PairRefusal::Mixed(stations) => JoinFault::Mixed {
            edge: join.kept,
            stations: Some(stations),
        },
    };
    let description = match kept.description() {
        geom_brep::EdgeDescription::Intersection { pair, selector } => {
            geom_brep::EdgeDescriptionSpec::Intersection {
                pair: *pair,
                selector: selector.repinned(carrier, a, b),
            }
        }
        // The joined edge is longer than either piece, and the
        // must-carry verdict reads its extent, so a smooth pair is asked
        // again over the joined span: what it stores is the rule's,
        // whichever of the two descriptions the pieces held.
        geom_brep::EdgeDescription::TangentIntersection { pair, .. }
        | geom_brep::EdgeDescription::OnPair { pair } => Body::reask_on(
            &crate::wedge_reach::FacePoints::of(body),
            *pair,
            crate::edge_faces(body, join.kept),
            carrier,
            (a, b),
            declared,
            band,
        )
        .map_err(refused)?,
        // An image is asked the same, between the joined edge's faces,
        // as every door that keeps one is. The join takes two images only
        // where both faces are on one surface key ([`joinable`]'s iso
        // family of one chart), which the rule leaves alone, so no input
        // reaches its demand here.
        geom_brep::EdgeDescription::Chart(c) => {
            let demanded = if c.wrap {
                None
            } else {
                Body::reask_chart_on(
                    &crate::wedge_reach::FacePoints::of(body),
                    join.kept,
                    carrier,
                    (a, b),
                    band,
                )
                .map_err(refused)?
            };
            demanded.unwrap_or_else(|| geom_brep::EdgeDescriptionSpec::Chart {
                surface: c.surface,
                image: if c.wrap { None } else { Some(c.pcurve.clone()) },
                wrap: c.wrap,
                declared,
            })
        }
        geom_brep::EdgeDescription::Scaffold(_) => {
            return Err(desync("a joined edge is scaffolding at rest"));
        }
    };
    let spec = geom_brep::EdgeCurveSpec {
        description,
        carrier: carrier.clone(),
        param_start: a,
        param_end: b,
    };
    // The kept piece's row was placed over that piece alone.
    Ok(body.placed_spec(crate::EdgeSubject::Keyed(join.kept), spec, band)?)
}

/// Joins at `w` (module docs): `gone` dies with `w` through `kev`, and
/// `kept`, re-based onto `gone`'s far end, is restated over both edges'
/// span: a planar join as the chord its faces then describe, a curved
/// one on its own carrier ([`joined_spec`]).
fn join_one<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    w: VertexKey,
    join: &Join<T>,
    band: Band,
    tol: Tol,
) -> Result<(), JoinFault> {
    let spec = if join.planar {
        let members = body.kev_merged_members(join.he)?;
        members
            .iter()
            .find(|m| m.edge == join.kept)
            .map(|m| crate::EdgeCurveSpec::line_between(m.start, m.end))
            .ok_or(JoinFault::Desync {
                what: "a joined edge is not the kill's merged member",
            })?
    } else {
        joined_spec(body, w, join, band)?
    };
    let killed = body.kev_describing(join.he, &[(join.kept, spec)], tol)?;
    debug_assert_eq!(killed.killed_vertex, w, "the kill takes the joined vertex");
    if !join.planar {
        return Ok(());
    }
    describe_edges(body, [join.kept], &[], band, tol).map_err(JoinFault::Described)
}

/// **An undecided crease is the join's undecided reading**
/// (orchestrator's revised ruling on PR 6709's review): an enclosure of
/// an edge's end parameter straddling a crease of its spline carrier
/// refuses the join through [`JoinUndecided`], the channel every
/// undecided join reading takes, so tier 3's check 11 sees it too. Only
/// a decided pair picks the kept edge. Red where a straddle is read as
/// "no crease" (the reading before PR 6709), as "a crease" (no join, a
/// silent guess either way), or where the undecided channel is dropped
/// at `joinable`.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod crease {
    use geom_core::{Band, Interval, Point3, Tol, Vec3};

    use super::{
        Crease, JoinReading, JoinUndecided, Kept, Pass, RunsOn, crease_read, joinable, kept_edge,
    };
    use crate::body::Body;
    use crate::euler::{FaceSurface, MevSite};
    use crate::test_support_fixtures::fresh_keyed_body;

    #[test]
    fn a_crease_is_read_decided_or_its_straddle_escalates() {
        let knots = [0.0, 0.5, 1.0];
        let at = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
        let creases = || knots.map(|k| at(k, k));
        assert_eq!(crease_read(at(0.5, 0.5), creases()), Ok(Crease::Decided));
        assert_eq!(crease_read(at(0.25, 0.26), creases()), Ok(Crease::No));
        assert!(crease_read(at(0.49, 0.51), creases()).is_err());
        assert_eq!(crease_read(0.5, knots), Ok(Crease::Decided));
        assert_eq!(crease_read(0.5 + 1e-15, knots), Ok(Crease::No));
        let (ends, runs_on, exact) = (
            (Crease::Decided, RunsOn::ClampedSpline),
            (Crease::No, RunsOn::ClampedSpline),
            (Crease::No, RunsOn::Endless),
        );
        for (first, second, kept) in [
            (ends, ends, None),
            (runs_on, ends, Some(Kept::First)),
            (ends, runs_on, Some(Kept::Second)),
            (runs_on, runs_on, Some(Kept::Second)),
            (exact, runs_on, Some(Kept::First)),
            (runs_on, exact, Some(Kept::Second)),
            (exact, exact, Some(Kept::Second)),
        ] {
            assert_eq!(
                kept_edge(first, second),
                kept,
                "{first:?} beside {second:?}"
            );
        }
    }

    /// A hemisphere capped by its equator's disc: the sphere face and the
    /// plane face meet along the equator, read as their intersection. The
    /// equator's upper half is a rational degree-2 spline, two quarter
    /// arcs with a double knot (a crease) at `0.5`, and its lower half a
    /// circle arc. The spline half is split at `t`, and the new vertex is
    /// returned: a vertex on a transverse locus of two faces, the join's
    /// own case. Uncapped (`capped` false), the spline half is a lone wire
    /// on the sphere face, both its sides on that face, which no join
    /// takes.
    fn split_equator<T: geom_core::Decide + crate::props::AtRestPolicy>(
        t: T,
        capped: bool,
    ) -> (Body<T>, crate::VertexKey) {
        let tol = Tol::witness();
        let c = T::from_f64;
        let p3 = |x: f64, y: f64| Point3::new(c(x), c(y), c(0.0));
        let half = core::f64::consts::FRAC_1_SQRT_2;
        let kv =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2)
                .unwrap();
        let upper = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::Knots::from(kv).fixture_at(c),
                vec![
                    p3(1.0, 0.0),
                    p3(1.0, 1.0),
                    p3(0.0, 1.0),
                    p3(-1.0, 1.0),
                    p3(-1.0, 0.0),
                ],
                [1.0, half, 1.0, half, 1.0].map(c).to_vec(),
            )
            .unwrap(),
        ));
        let lower = geom::Curve3::circle(
            p3(0.0, 0.0),
            Vec3::new(c(0.0), c(0.0), c(1.0)),
            geom_core::Size::fixture(c(1.0)),
            Vec3::new(c(1.0), c(0.0), c(0.0)),
        );
        let mut body = fresh_keyed_body::<T>();
        let seed = body
            .mvfs(p3(1.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let sphere = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: geom::Surface::Sphere {
                        frame: geom::Frame::new(
                            p3(0.0, 0.0),
                            Vec3::new(c(0.0), c(0.0), c(1.0)),
                            Vec3::new(c(1.0), c(0.0), c(0.0)),
                        ),
                        radius: geom::Radius::fixture(c(1.0), geom_core::Tol::witness()),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        let plane = body.add_surface(geom::Surface::Plane {
            frame: geom::Frame::new(
                p3(0.0, 0.0),
                Vec3::new(c(0.0), c(0.0), c(-1.0)),
                Vec3::new(c(1.0), c(0.0), c(0.0)),
            ),
        });
        let on_both = |carrier, (t0, t1): (f64, f64), at: (f64, f64)| geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(sphere, plane),
                selector: geom_brep::CurveSelector::Witness(p3(at.0, at.1)),
            },
            carrier,
            param_start: c(t0),
            param_end: c(t1),
        };
        let arc = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p3(-1.0, 0.0),
                on_both(
                    geom_brep::StatedCurve::new(upper.clone()),
                    (0.0, 1.0),
                    (0.0, 1.0),
                ),
                tol,
            )
            .unwrap();
        if capped {
            body.mef(
                crate::euler::MefSite::Chords {
                    he1: arc.he_minus,
                    he2: arc.he_plus,
                },
                on_both(
                    geom_brep::StatedCurve::new(lower),
                    (core::f64::consts::PI, core::f64::consts::TAU),
                    (0.0, -1.0),
                ),
                FaceSurface::Shared {
                    key: plane,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .unwrap();
        }
        let made = body.split_edge(arc.edge, t, tol).unwrap();
        (body, made.vertex)
    }

    fn reading_of<T: geom_core::Decide + crate::props::AtRestPolicy>(
        t: T,
        capped: bool,
    ) -> Result<bool, JoinUndecided> {
        let (body, w) = split_equator(t, capped);
        let none = super::Freed::default();
        let pass = Pass::of(&body, &none);
        let band = Band::linear(Tol::witness()).unwrap();
        joinable(&body, w, &pass, band).map(|join| join.is_some())
    }

    fn reading<T: geom_core::Decide + crate::props::AtRestPolicy>(
        t: T,
    ) -> Result<bool, JoinUndecided> {
        reading_of(t, true)
    }

    #[test]
    fn a_split_straddling_a_crease_refuses_the_join_undecided() {
        // Off the crease: the two pieces join back, at f64 and at a point
        // interval, so the vertex is one the join takes.
        assert!(reading(0.25).unwrap(), "f64 off the crease joins");
        assert!(
            reading(Interval::from_bounds(0.25, 0.25)).unwrap(),
            "a point interval off the crease joins"
        );
        // On the crease, decided: both pieces crease there, no join.
        assert!(!reading(0.5).unwrap(), "f64 on the crease");
        assert!(
            !reading(Interval::from_bounds(0.5, 0.5)).unwrap(),
            "a point interval on the crease"
        );
        // Straddling it: the join's undecided reading, not a guess.
        // Narrow against the band, so the split's point certifies: the
        // straddle is in the parameter, not in the point's place.
        let half = 1e-4 * Band::linear(Tol::witness()).unwrap().zero();
        let got = reading(Interval::from_bounds(0.5 - half, 0.5 + half));
        assert!(
            matches!(
                got,
                Err(JoinUndecided {
                    reading: JoinReading::Crease(_),
                    ..
                })
            ),
            "{got:?}"
        );
        // A vertex no join could take is rejected whatever its crease
        // reads: the lone wire straddling its crease is no join, not a
        // refusal (the crease is read where a join would be built).
        assert!(!reading_of(0.25, false).unwrap(), "a wire off the crease");
        let wire = reading_of(Interval::from_bounds(0.5 - half, 0.5 + half), false);
        assert!(matches!(wire, Ok(false)), "{wire:?}");
    }
}

#[cfg(test)]
mod carry {
    //! **The carry rung** ([`carried_far`]): on one carrier of each kind,
    //! a piece of the kept edge's statement hands over its own far
    //! parameter as the kept edge names it, on either side, run either way,
    //! from either end of an ellipse's seam and in any turn. A curve of
    //! equal numbers stated apart carries nothing, at `f64` too, nor does a
    //! far end on the kept edge's own side, nor a piece a loop of its spline
    //! away.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::sync::Arc;

    use geom::Curve3;
    use geom_brep::StatedCurve;
    use geom_core::{Band, Decide, Indeterminate, Interval, Point3, Real, Tol, Vec3};

    use super::walk;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// [`super::carried_far`] on the run's band.
    fn asked<T: Decide>(
        kept: &StatedCurve<T>,
        tw: T,
        backward: bool,
        gone: &StatedCurve<T>,
        at: (T, T),
    ) -> Result<Option<T>, Indeterminate> {
        super::carried_far(kept, tw, backward, gone, at, band())
    }

    /// [`asked`] where it answers.
    fn carried_far(
        kept: &StatedCurve<f64>,
        tw: f64,
        backward: bool,
        gone: &StatedCurve<f64>,
        at: (f64, f64),
    ) -> Option<f64> {
        asked(kept, tw, backward, gone, at).unwrap()
    }

    /// A curve of each kind.
    fn carriers() -> Vec<(&'static str, Curve3<f64>)> {
        let o = Point3::new(0.25, -0.5, 1.0);
        let (z, x) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let frame = geom::Frame::new(o, z, x);
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2)
            .unwrap();
        let pts = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(3.0, 1.0, 0.0),
        ];
        let net = geom::NurbsCurve3::new(kv, pts, vec![1.0, 0.8, 1.0, 1.0]).unwrap();
        vec![
            (
                "line",
                Curve3::Line(geom::Line {
                    origin: o,
                    dir: geom::stated_direction(x),
                }),
            ),
            (
                "circle",
                Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(1.5))),
            ),
            (
                "ellipse",
                Curve3::Ellipse(geom::Ellipse::new(
                    frame,
                    geom_core::Size::fixture(2.0),
                    geom_core::Size::fixture(1.0),
                )),
            ),
            (
                "spiric",
                Curve3::Spiric {
                    frame,
                    ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
                    offset: 0.75,
                },
            ),
            ("nurbs", Curve3::Nurbs(Arc::new(net))),
        ]
    }

    #[test]
    fn a_piece_carries_on_its_own_statement_and_not_on_a_twin_or_past_the_vertex() {
        for (kind, curve) in carriers() {
            let kept = StatedCurve::new(curve.clone());
            let gone = kept.clone();
            // Kept over [0.2, 0.4], forward to w at 0.4; gone [0.4, 0.7].
            assert_eq!(
                carried_far(&kept, 0.4, false, &gone, (0.4, 0.7)),
                Some(0.7),
                "{kind}: forward, carried"
            );
            // Kept over [0.4, 0.7], w at its start; gone [0.2, 0.4].
            assert_eq!(
                carried_far(&kept, 0.4, true, &gone, (0.4, 0.2)),
                Some(0.2),
                "{kind}: backward, carried"
            );
            assert_eq!(
                carried_far(&kept, 0.4, false, &StatedCurve::new(curve), (0.4, 0.7)),
                None,
                "{kind}: the same numbers stated apart are another statement"
            );
            assert_eq!(
                carried_far(&kept, 0.4, false, &gone, (0.4, 0.3)),
                None,
                "{kind}: a far end on the kept edge's side carries nothing"
            );
        }
    }

    /// **A piece that names the vertex an ulp off is still a run on**, of
    /// every kind: two parameters read off one vertex, or one renamed by a
    /// turn, are rounded apart.
    #[test]
    fn a_piece_that_names_the_vertex_an_ulp_off_carries() {
        for (kind, curve) in carriers() {
            let kept = StatedCurve::new(curve);
            let near = (f64::next_up(0.4), 0.7);
            let got = carried_far(&kept, 0.4, false, &kept.clone(), near);
            assert_eq!(got, Some(0.7), "{kind}");
        }
    }

    /// A cubic that crosses itself at `t` and `1 − t`, and that `t`.
    fn crossing_itself() -> (Curve3<f64>, f64) {
        let kv = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        let kv = geom_core::spline::KnotVector::clamped(kv, 3).unwrap();
        let at = |x, y| Point3::new(x, y, 0.0);
        let net = vec![at(-1.0, 0.0), at(2.0, 2.0), at(-2.0, 2.0), at(1.0, 0.0)];
        let net = geom::NurbsCurve3::new(kv, net, vec![1.0; 4]).unwrap();
        // `x = (1 − 2t)(7t(1 − t) − 1)` and `y` is even about the middle.
        let t = 0.5 * (1.0 - (3.0_f64 / 7.0).sqrt());
        assert!(net.eval(t).distance(net.eval(1.0 - t)) < 1e-15);
        (Curve3::Nurbs(Arc::new(net)), t)
    }

    /// **A spline that passes the vertex twice is no run on across its
    /// loop**: both pieces end at the one point, and the arc between their
    /// parameters is the loop. A loop within the band is one place, and one
    /// in the band's gap is refused, not read either way.
    #[test]
    fn a_spline_that_passes_the_vertex_twice_carries_nothing_across_its_loop() {
        let (curve, t) = crossing_itself();
        let kept = StatedCurve::new(curve);
        let across = |gw| asked(&kept, t, false, &kept.clone(), (gw, 0.95));
        assert_eq!(across(1.0 - t), Ok(None), "the loop between");
        assert_eq!(across(t), Ok(Some(0.95)), "the same place");
        let speed = geom::carrier_speed::speed_sup_between(&kept, t, t).get();
        let apart = |bands: f64| t + bands * band().zero() / speed;
        assert_eq!(across(apart(0.1)), Ok(Some(0.95)), "within the band");
        assert!(across(apart(5.0)).is_err(), "in the band's gap");
    }

    /// **The loop is metered at the greatest speed on it, not at the vertex's
    /// own**: this cubic leaves its point at no speed and comes back to it, so
    /// read at that end alone its loop has no length.
    #[test]
    fn a_loop_that_leaves_its_point_at_no_speed_is_not_carried_across() {
        let kv = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        let kv = geom_core::spline::KnotVector::clamped(kv, 3).unwrap();
        let at = |x, y| Point3::new(x, y, 0.0);
        let net = vec![at(0.0, 0.0), at(0.0, 0.0), at(1.0, 1.0), at(0.0, 0.0)];
        let net = geom::NurbsCurve3::new(kv, net, vec![1.0; 4]).unwrap();
        let kept = StatedCurve::new(Curve3::Nurbs(Arc::new(net)));
        assert_eq!(kept.ders1(0.0).1.norm(), 0.0, "no speed at the vertex");
        assert!(kept.eval(1.0).equals_exactly(kept.eval(0.0)), "a loop back");
        assert!(kept.eval(0.66).distance(kept.eval(0.0)) > 0.6, "a loop");
        let gone = (1.0, 0.5);
        assert_eq!(asked(&kept, 0.0, false, &kept.clone(), gone), Ok(None));
    }

    /// **A loop's piece named a turn on carries, over a box as at `f64`**:
    /// the turn taken off rounds at `f64`, and cancels in a form that keeps
    /// it. Red where the two parameters are held to be one number.
    #[test]
    fn a_piece_of_a_periodic_cubic_named_a_turn_on_carries_at_every_scalar() {
        let at = |i: u32| {
            let (sin, cos) = (f64::from(i) * core::f64::consts::TAU / 8.0).sin_cos();
            Point3::new(cos, sin, 0.1 * cos)
        };
        let ring: Vec<_> = (0..8).map(at).collect();
        let ring = geom::PeriodicNurbs3::interpolate(&ring).unwrap();
        let curve = Curve3::Periodic(Arc::new(ring));
        let turn = curve.period().unwrap().length();
        fn asked_at<T: Decide>(curve: Curve3<T>, x: T, turn: T, on: T) -> Option<T> {
            let kept = StatedCurve::new(curve);
            let gone = (x + turn, x + turn + on);
            asked(&kept, x, false, &kept.clone(), gone).unwrap()
        }
        let on = 0.1 * turn;
        let mut rounded = Vec::new();
        for i in 0..40 {
            let x = turn * (f64::from(i) + 0.5) * 0.017;
            if (x + turn) - turn != x {
                rounded.push(x);
            }
            let far = asked_at(curve.clone(), x, turn, on).unwrap();
            assert!((far - x - on).abs() < 1e-12, "{x}: {far}");
        }
        assert!(rounded.len() > 10, "the turn taken off rounds: {rounded:?}");
        // One of them over a box.
        let (x, half) = (rounded[0], 1e-4 * band().zero());
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (carried, _) = geom_core::sym::with_session(budget, || {
            type S = geom_core::Sym<Interval>;
            let by = geom_core::ParamSymbol::new(1);
            let by = S::param_over(by, Interval::from_bounds(-half, half), -half, half);
            let to = S::from_f64;
            let curve = curve.fixture_at(geom_core::lift::Stated(to));
            asked_at(curve, to(x) + by, to(turn), to(on)).is_some()
        });
        assert!(carried, "{x} over a box");
    }

    /// **A statement read back carries at the negated parameters**, of
    /// every kind: two chords of one section that leave their sites
    /// opposite ways hold its curve and that curve run back, and a clamped
    /// net has no walk to fall back on, so the join refuses where this
    /// reads nothing. Red where a reversed reading drops its statement, and
    /// where the answer is in the reversed curve's own parameter.
    #[test]
    fn a_statement_beside_itself_run_back_carries_at_the_negated_parameters() {
        for (kind, curve) in carriers() {
            let kept = StatedCurve::new(curve.clone());
            let gone = kept.reversed();
            assert_eq!(
                carried_far(&kept, 0.4, false, &gone, (-0.4, -0.7)),
                Some(0.7),
                "{kind}: forward"
            );
            assert_eq!(
                carried_far(&kept, 0.4, true, &gone, (-0.4, -0.2)),
                Some(0.2),
                "{kind}: backward"
            );
            assert_eq!(
                carried_far(&gone, -0.4, true, &kept, (0.4, 0.7)),
                Some(-0.7),
                "{kind}: the kept one the one run back"
            );
            let apart = StatedCurve::new(curve.reversed());
            for (what, gone, at) in [
                ("a reversal stated apart", &apart, (-0.4, -0.7)),
                ("the kept one's side", &gone, (-0.4, -0.3)),
            ] {
                assert_eq!(
                    carried_far(&kept, 0.4, false, gone, at),
                    None,
                    "{kind}: {what}"
                );
            }
        }
    }

    /// **A far parameter is named as the kept edge names the vertex**: a
    /// piece whose parameters stand a turn on, and one that reads an ellipse
    /// from the other end of its seam, run back or not. The point is the
    /// piece's own far point.
    #[test]
    fn a_far_parameter_is_named_in_the_kept_edges_turn_and_from_its_seam() {
        use core::f64::consts::{PI, TAU};
        for (kind, curve) in carriers() {
            let kept = StatedCurve::new(curve);
            if kept.period().is_none() {
                continue;
            }
            let mut pieces = vec![
                (kept.clone(), (0.4 + TAU, 0.7 + TAU)),
                (kept.reversed(), (-0.4 - TAU, -0.7 - TAU)),
            ];
            if let Some(turned) = kept.half_turned() {
                pieces.push((turned.reversed(), (PI - 0.4, PI - 0.7)));
                pieces.push((turned, (0.4 - PI, 0.7 - PI)));
            }
            for (gone, at) in pieces {
                let far = carried_far(&kept, 0.4, false, &gone, at).unwrap();
                assert!((far - 0.7).abs() < 1e-14, "{kind}: {far}");
                assert!(
                    kept.eval(far).distance(gone.eval(at.1)) < 1e-14,
                    "{kind}: {far} is the piece's far point"
                );
            }
        }
    }

    /// **The carry and the reading off the carrier name one parameter**
    /// (ledger row F39, the premise `carried_far` is read unlogged on):
    /// where `gone` lies on `kept`'s very carrier, the parameter
    /// [`walk`] reads `gone`'s far point at is `gx` up to rounding,
    /// on either side, within the domain of a carrier that ends.
    #[test]
    fn the_carried_far_parameter_is_the_one_the_carrier_reads() {
        for (kind, curve) in carriers() {
            let kept = StatedCurve::new(curve);
            for (tw, (g0, g1)) in [(0.4, (0.4, 0.7)), (0.4, (0.4, 0.2)), (1.1, (1.1, 2.9))] {
                if kind == "nurbs" && g1 > 1.0 {
                    continue;
                }
                let backward = g1 < g0;
                let Some(gx) = carried_far(&kept, tw, backward, &kept, (g0, g1)) else {
                    panic!("{kind}: [{g0}, {g1}] on the kept carrier carries");
                };
                let far = kept.eval(gx);
                let feet = walk(
                    &kept,
                    tw,
                    &kept,
                    (g0, g1),
                    far,
                    geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
                );
                let read = feet.last().unwrap().place;
                assert!(
                    (read - gx).abs() <= 1e-12 * (1.0 + gx.abs()),
                    "{kind}: from {tw} to {gx}, the carrier reads {read}"
                );
            }
        }
    }

    /// **A station is past `at` only where every candidate it stands for
    /// is**: on each carrier with a turn, up it and down it, a searched
    /// station a millimetre of arc past is past with a reach short of that,
    /// and escalates with one beyond it, since some candidate stands short.
    /// As far short, it is short with the one and escalates with the other.
    /// One with no other candidate is read by its parameter alone. Red where
    /// the reach is not read, and where a straddle answers.
    #[test]
    fn a_station_is_past_a_parameter_at_every_candidate() {
        let zero = geom_core::MarginDiag::value(0.0);
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        for (kind, c) in carriers() {
            if c.period().is_none() {
                continue;
            }
            let step = 1e-3 / geom::carrier_speed::speed_at_any(&c, 0.4);
            for (up, beyond) in [(false, false), (false, true), (true, false), (true, true)] {
                let t = if up == beyond { 0.4 + step } else { 0.4 - step };
                let past = |reach: Option<f64>| {
                    let reach = reach.map(geom_core::solved::Reach::metres);
                    let station = super::StationOn { t, reach, zero };
                    super::past(&c, station, 0.4, up, band)
                };
                let label = format!("{kind}, up {up}, past {beyond}");
                assert_eq!(past(None), Ok(beyond), "{label}");
                assert_eq!(past(Some(0.7e-3)), Ok(beyond), "{label}");
                assert!(past(Some(1.1e-3)).is_err(), "{label}");
            }
        }
    }

    /// **A far parameter is short of a turn by its arc, at every candidate**:
    /// ten and a half zeros of arc short of a turn of an ellipse, from either
    /// side, one with no other candidate is short, and one whose foot could
    /// lie a zero on is not. The arc is metered where it lies: at an ellipse's
    /// major vertex a tenth of the minor axis is ten times the parameter for
    /// the same arc, and reads alike.
    /// One that came round to the kept edge's own far end is held to the turn.
    /// Red where the reach is not read, and where the parameter is read as
    /// metres: on the small ellipse the parameter alone is past the band.
    #[test]
    fn a_far_parameter_is_short_of_a_turn_at_every_candidate() {
        use core::f64::consts::TAU;
        const ZERO: f64 = 1e-9;
        let band = geom_core::Band::new(ZERO, 10.0 * ZERO).unwrap();
        for least in [1.0, 0.1] {
            let c = Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(2.0),
                geom_core::Size::fixture(least),
            ));
            // The kept edge starts, or ends, at the major vertex, where the
            // ellipse runs at its least speed.
            for (kept, backward) in [((0.0, 1.0), false), ((-1.0, 0.0), true)] {
                let far = |arc: f64| {
                    let short = TAU - arc / least;
                    if backward { -short } else { short }
                };
                let held = |arc: f64, reach: Option<f64>| {
                    let read = far(arc);
                    let reach = reach.map(geom_core::solved::Reach::metres);
                    super::short_of_a_turn(&c, kept, backward, (read, reach), c.eval(read), band)
                };
                let label = format!("least {least}, backward {backward}");
                assert_eq!(held(10.5 * ZERO, None), Some(far(10.5 * ZERO)), "{label}");
                assert_eq!(held(10.5 * ZERO, Some(ZERO)), None, "{label}");
                assert_eq!(held(5.0 * ZERO, None), None, "{label}: in the band");
                assert_eq!(
                    held(0.1 * ZERO, None),
                    Some(far(0.0)),
                    "{label}: come round"
                );
            }
        }
    }
}

#[cfg(test)]
mod join_door {
    //! **The join door and the doors that end with it**: a brick whose
    //! edge was split at its middle holds one joinable vertex; the join
    //! door takes it back to the brick, and the public merge door and
    //! an offset door, ending with the join, leave none either.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use geom_core::{Band, Tol};

    use super::joinable_vertices;
    use crate::body::Body;
    use crate::split::SplitEdgeCreated;
    use crate::test_support_fixtures::brick;

    /// A unit brick with one edge split at its middle, the split's
    /// record, and the brick's own arena counts.
    fn split_brick() -> (
        Body<f64>,
        SplitEdgeCreated,
        crate::test_support::ArenaCounts,
    ) {
        let tol = Tol::witness();
        let mut body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let whole = body.arena_counts();
        let (e, d) = body.edges().next().unwrap();
        let (t0, t1) = body
            .get_curve_geom(d.curve)
            .and_then(crate::CurveGeom::certified)
            .unwrap()
            .params();
        let made = body.split_edge(e, 0.5 * (t0 + t1), tol).unwrap();
        (body, made, whole)
    }

    #[test]
    fn the_join_door_takes_a_split_edge_back() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (mut body, made, whole) = split_brick();
        assert_eq!(joinable_vertices(&body, band).unwrap(), vec![made.vertex]);
        let joins = body.join_edges(band, tol).unwrap();
        assert_eq!(joins.len(), 1);
        assert_eq!(joins[0].vertex, made.vertex);
        assert_eq!(joins[0].conventional, None);
        assert_eq!(body.arena_counts(), whole, "the brick again");
        assert!(joinable_vertices(&body, band).unwrap().is_empty());
        crate::validate_geometric(&body, tol).unwrap();
        assert!(body.join_edges(band, tol).unwrap().is_empty(), "idempotent");
    }

    #[test]
    fn the_merge_door_ends_with_the_join_and_reports_it() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (mut body, made, whole) = split_brick();
        let outcome = body.merge_coplanar_faces(tol).unwrap();
        assert!(
            outcome.groups.is_empty(),
            "nothing to merge, and still joined"
        );
        assert_eq!(outcome.joins.len(), 1);
        assert_eq!(outcome.joins[0].vertex, made.vertex);
        assert_eq!(body.arena_counts(), whole);
        assert!(joinable_vertices(&body, band).unwrap().is_empty());
    }

    /// **An offset door joins only over what it writes.** The split
    /// vertex lies on no edge the offset of a face it does not bound
    /// rewrites, so the door's join (`replace_face::staged_join`) does
    /// not reach it: the door reports no join and the vertex stands, as
    /// the operand stated it.
    #[test]
    fn an_offset_door_joins_only_over_what_it_writes() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (mut body, made, whole) = split_brick();
        // A face the split edge does not bound.
        let far = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                body.proven_face(f)
                    .loops()
                    .all(|(_, l, _)| match l.boundary {
                        crate::LoopBoundary::Cycle { first } => body
                            .loop_cycle(first)
                            .unwrap()
                            .iter()
                            .all(|&h| body.get_half_edge(h).unwrap().start != made.vertex),
                        crate::LoopBoundary::Empty { .. } => true,
                    })
            })
            .unwrap();
        let out =
            crate::replace_face_offset(&mut body, far, 0.25, tol, geom_core::WorkAllowance::ONE)
                .unwrap();
        assert!(out.joins.is_empty(), "{:?}", out.joins);
        assert_eq!(joinable_vertices(&body, band).unwrap(), vec![made.vertex]);
        assert_ne!(body.arena_counts(), whole, "the split stands");
    }

    /// A unit brick with one edge cut into `k + 1` pieces, and the two
    /// faces that edge bounds.
    fn brick_with_splits(k: usize) -> (Body<f64>, [crate::FaceKey; 2]) {
        let tol = Tol::witness();
        let mut body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let faces_of = |body: &Body<f64>, e| {
            let d = body.get_edge(e).unwrap();
            [d.he_plus, d.he_minus].map(|h| body.face_of_half_edge(h).unwrap())
        };
        let still = faces_of(&body, body.edges().next().unwrap().0);
        for _ in 0..k {
            // The longest piece between the two faces, cut at its middle.
            let (e, (t0, t1)) = body
                .edges()
                .filter(|&(e, _)| faces_of(&body, e) == still)
                .map(|(e, d)| {
                    let span = body
                        .get_curve_geom(d.curve)
                        .and_then(crate::CurveGeom::certified)
                        .unwrap()
                        .params();
                    (e, span)
                })
                .max_by(|a, b| (a.1.1 - a.1.0).total_cmp(&(b.1.1 - b.1.0)))
                .unwrap();
            body.split_edge(e, 0.5 * (t0 + t1), tol).unwrap();
        }
        (body, still)
    }

    /// **A join derives tier 1 once, however many vertices it joins.**
    /// Each door ends with a join over the `k` vertices cutting one edge
    /// of a brick; the whole-body tier-1 derivations the call runs
    /// (`validate::TIER1_DERIVATIONS`) are the same at every `k`, where
    /// a kill outside the join's scope adds a walk per vertex.
    #[test]
    #[cfg_attr(
        feature = "per-op-postcondition",
        ignore = "pinned red: work/topo/two-topo-rows-assume-the-default-build-under-the-per-op-scalpel"
    )]
    fn a_join_sweeps_tier_1_once_however_many_it_joins() {
        type Door = fn(&mut Body<f64>, [crate::FaceKey; 2]) -> usize;
        // Every face of the solid, as the simultaneous doors require:
        // the cut edge's two faces held, every other face moved in.
        fn moved(body: &Body<f64>, still: [crate::FaceKey; 2]) -> Vec<crate::ChartMove<f64>> {
            body.faces()
                .map(|(f, _)| crate::ChartMove {
                    faces: vec![f],
                    distance: if still.contains(&f) { 0.0 } else { -0.1 },
                })
                .collect()
        }
        fn band() -> Band {
            Band::linear(Tol::witness()).unwrap()
        }
        let doors: [(&str, Door); 3] = [
            ("join_edges", |body, _| {
                body.join_edges(band(), Tol::witness()).unwrap().len()
            }),
            ("replace_face_offset", |body, still| {
                crate::replace_face_offset(
                    body,
                    still[0],
                    0.25,
                    Tol::witness(),
                    geom_core::WorkAllowance::ONE,
                )
                .unwrap()
                .joins
                .len()
            }),
            ("offset_planes_together", |body, still| {
                crate::offset_planes_together(body, &moved(body, still), band(), Tol::witness())
                    .unwrap()
                    .joins
                    .len()
            }),
        ];
        for (name, door) in doors {
            let derivations: Vec<usize> = [3, 5]
                .into_iter()
                .map(|k| {
                    let (mut body, still) = brick_with_splits(k);
                    let before = crate::validate::TIER1_DERIVATIONS.with(core::cell::Cell::get);
                    let joined = door(&mut body, still);
                    let after = crate::validate::TIER1_DERIVATIONS.with(core::cell::Cell::get);
                    assert_eq!(joined, k, "{name} joins every cut vertex at k = {k}");
                    after - before
                })
                .collect();
            assert_eq!(
                derivations[0], derivations[1],
                "{name}: tier-1 derivations at k = 3 and k = 5 ({derivations:?})"
            );
        }
    }
}

#[cfg(test)]
mod undecided_text {
    //! **The join door ends an undecided join with the reading's own
    //! lever in front of its own**: an enclosure the band leaves
    //! undecided offers subdivision first.
    #![allow(clippy::unwrap_used)]

    use geom_core::{Band, Indeterminate, MarginDiag};

    use super::{JOIN_LEVER, JOIN_SUBJECT, JoinReading, JoinRefusal, JoinUndecided};

    #[test]
    fn a_straddling_join_offers_subdivision_before_its_lever() {
        let diag = Indeterminate {
            margin: MarginDiag::enclosure(-2e-9, 5e-9),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: geom_brep::WedgeRead::Arm.erased(),
            terminal_sliver: false,
        };
        let refusal = JoinRefusal::Undecided(JoinUndecided {
            vertex: crate::VertexKey::default(),
            reading: JoinReading::Regularity(diag),
        });
        assert_eq!(
            refusal.render(geom_brep::recourse::Reading::Build),
            format!(
                "{JOIN_SUBJECT} is undecided ({}). Recourse: subdivide the parameter box for \
                 a tighter enclosure, or {JOIN_LEVER}",
                diag.payload()
            )
        );
    }

    /// **A chart image refused on incidence ends by its read at the join**
    /// (D3): a carrier decided off its chart is the door's defect, once; one
    /// read in band at a pose ends in its lever, at a build and at rest,
    /// with no defect appended.
    #[test]
    fn a_join_reading_an_incidence_refusal_ends_by_its_read() {
        use geom_brep::recourse::Reading;
        let refusal = |margin| {
            JoinRefusal::Undecided(JoinUndecided {
                vertex: crate::VertexKey::default(),
                reading: JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Image(
                    geom_brep::PcurveCertifyError::Incidence(
                        geom_brep::IncidenceRefusal::off_chart(
                            geom::SurfaceKind::Cone,
                            geom::CurveKind::Circle,
                            "WHY",
                            margin,
                        ),
                    ),
                )),
            })
        };
        let m = MarginDiag::value(4e-10);
        for at in [Reading::Build, Reading::AtRest] {
            let off = refusal(None).render(at);
            let defect = geom_brep::recourse::defect_ending(geom_brep::recourse::ReadAt::from(at));
            assert!(off.ends_with(defect), "{off}");
            assert_eq!(off.matches("defect").count(), 1, "{off}");
            let at_pose = refusal(Some(geom_brep::OffMargin::InBand(m))).render(at);
            assert!(
                at_pose.contains("Recourse: move the geometry so the edge sits clear")
                    && !at_pose.contains("defect"),
                "{at:?}: {at_pose}"
            );
        }
    }

    /// **The join's image arm ends a non-incidence refusal by its own
    /// ending, once** (D4 ¶1 (iv)): a lane gap or a class reading
    /// lever-only "not yet", never with a defect appended, and an
    /// escalation of a defect check in the door's defect, once (review B's
    /// probe on E1d).
    #[test]
    fn the_joins_image_arm_ends_a_refusal_by_its_own_ending() {
        use geom_brep::recourse::Reading;
        for (e, defect) in [
            (
                geom_brep::PcurveCertifyError::Escalated {
                    check: geom_brep::PcurveCheck::ChartClass,
                    sample: 0,
                    cause: diag(
                        geom_core::test_support::StandIn::Reading.erased(),
                        MarginDiag::value(3e-9),
                    ),
                },
                false,
            ),
            (
                geom_brep::PcurveCertifyError::NoGeneralLane {
                    chart: geom::SurfaceKind::Sphere,
                    carrier: geom::CurveKind::Ellipse,
                    gap: geom_brep::LaneGap::Unwritten,
                },
                false,
            ),
            (
                geom_brep::PcurveCertifyError::Escalated {
                    check: geom_brep::PcurveCheck::ChartWinding,
                    sample: 0,
                    cause: diag(
                        geom_core::test_support::StandIn::Reading.erased(),
                        MarginDiag::value(3e-9),
                    ),
                },
                true,
            ),
        ] {
            let r = JoinRefusal::Undecided(JoinUndecided {
                vertex: crate::VertexKey::default(),
                reading: JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Image(e.clone())),
            });
            for at in [Reading::Build, Reading::AtRest] {
                let text = r.render(at);
                let ending = e.ending(at);
                assert!(
                    !ending.is_empty() && text.ends_with(&ending),
                    "{e:?} at {at:?}: {text}"
                );
                // The winding escalation, read at rest, is reported as
                // undecided (ONEHOME fork 259): the last resort, no dead
                // end. The class escalation's ending is "not yet" at both.
                let undecided_at_rest = matches!(
                    (&e, at),
                    (
                        geom_brep::PcurveCertifyError::Escalated {
                            check: geom_brep::PcurveCheck::ChartWinding,
                            ..
                        },
                        Reading::AtRest
                    )
                );
                assert_eq!(
                    text.matches("There is no way through").count(),
                    usize::from(!undecided_at_rest),
                    "{text}"
                );
                assert_eq!(
                    text.contains("defect"),
                    defect && !undecided_at_rest,
                    "{e:?} at {at:?}: {text}"
                );
            }
        }
    }

    /// **A refusal whose payload already ends gets no second ending**
    /// (review on PR 5844, H5), and every refusal ends once, by its own
    /// decision: a stored piece outside one sector in the door's defect,
    /// an unsupported chart (a lane choice) "not yet", never a defect.
    #[test]
    fn the_joins_image_arm_ends_each_refusal_once_by_its_decision() {
        use geom_brep::recourse::Reading;
        let render = |e| {
            JoinRefusal::Undecided(JoinUndecided {
                vertex: crate::VertexKey::default(),
                reading: JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Image(e)),
            })
            .render(Reading::Build)
        };
        let sector = render(geom_brep::PcurveCertifyError::SectorRefused {
            piece: 1,
            channel: geom_brep::SectorChannel::Azimuth,
        });
        assert_eq!(sector.matches("Recourse").count(), 0, "{sector}");
        assert_eq!(
            sector.matches(geom_core::KERNEL_DEFECT_ENDING).count(),
            1,
            "{sector}"
        );
        assert!(
            sector.ends_with(geom_core::KERNEL_DEFECT_ENDING),
            "{sector}"
        );
        let unsupported = render(geom_brep::PcurveCertifyError::UnsupportedChart {
            chart: geom::SurfaceKind::Sphere,
        });
        assert_eq!(
            unsupported.matches(geom_core::NOT_YET_ENDING).count(),
            1,
            "{unsupported}"
        );
        assert!(
            unsupported.ends_with(geom_core::NOT_YET_ENDING) && !unsupported.contains("defect"),
            "{unsupported}"
        );
    }

    /// The undecided escalation at `margin`, read by `predicate`.
    fn diag(predicate: geom_core::Predicate, margin: MarginDiag) -> Indeterminate {
        Indeterminate {
            margin,
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate,
            terminal_sliver: false,
        }
    }

    /// The Boolean's render of an undecided join at `reading`.
    fn boolean_text(reading: JoinReading) -> String {
        JoinUndecided {
            vertex: crate::VertexKey::default(),
            reading,
        }
        .render(geom_brep::recourse::Reading::Build)
    }

    /// **The Boolean's join refusal asks the question its reading answers
    /// and ends once**: a regularity reading is sized (a value offers the
    /// tolerance, a straddle subdivision, an unreadable margin the
    /// inputs); a chart-class reading is a form selection and ends in the
    /// lever alone, with the unreadable note where its margin is poison.
    #[test]
    fn the_booleans_undecided_join_ends_once() {
        let regularity = |margin| {
            boolean_text(JoinReading::Regularity(diag(
                geom_brep::WedgeRead::Arm.erased(),
                margin,
            )))
        };
        let chart_class = |margin| {
            boolean_text(JoinReading::ChartClass(
                geom_brep::IsoFamilyRefusal::Undecided(diag(
                    geom_brep::ChartClass::RadialMoving.erased(),
                    margin,
                )),
            ))
        };
        let cases = [
            (
                "a chart-class value",
                chart_class(MarginDiag::value(5e-9)),
                "whether an edge meeting another at a vertex on one curve runs along a \
                 ruling of its chart or around it is undecided: margin 5e-9 lies inside the \
                 ambiguity band (1e-9, 1e-8). Recourse: move the geometry",
            ),
            (
                "a chart-class straddle",
                chart_class(MarginDiag::enclosure(-2e-9, 5e-9)),
                "whether an edge meeting another at a vertex on one curve runs along a \
                 ruling of its chart or around it is undecided: enclosure [-2e-9, 5e-9] cannot be \
                 classified against the ambiguity band (1e-9, 1e-8). Recourse: move the \
                 geometry",
            ),
            (
                "an unreadable chart-class margin",
                chart_class(MarginDiag::INVALID),
                "whether an edge meeting another at a vertex on one curve runs along a \
                 ruling of its chart or around it is undecided: margin is invalid (NaN or a \
                 refused enclosure) against the ambiguity band (1e-9, 1e-8). Recourse: move the \
                 geometry; an unreadable margin may indicate a kernel bug worth reporting",
            ),
            (
                "a regularity value",
                regularity(MarginDiag::value(5e-9)),
                "whether two edges meeting at a vertex on one curve are one edge is undecided: \
                 margin 5e-9 lies inside the ambiguity band (1e-9, 1e-8). Recourse: move the \
                 geometry, or, if this size is intended, tighten the tolerance below 5e-10 m",
            ),
            (
                "a regularity straddle",
                regularity(MarginDiag::enclosure(-2e-9, 5e-9)),
                "whether two edges meeting at a vertex on one curve are one edge is undecided: \
                 enclosure [-2e-9, 5e-9] cannot be classified against the ambiguity band (1e-9, \
                 1e-8). Recourse: subdivide the parameter box for a tighter enclosure, or move \
                 the geometry",
            ),
            (
                "an unreadable regularity margin",
                regularity(MarginDiag::INVALID),
                "whether two edges meeting at a vertex on one curve are one edge is undecided: \
                 margin is invalid (NaN or a refused enclosure) against the ambiguity band \
                 (1e-9, 1e-8). Recourse: check the operation's inputs upstream, then move the \
                 geometry; an unreadable margin may indicate a kernel bug worth reporting",
            ),
        ];
        for (what, got, want) in cases {
            assert_eq!(got, want, "{what}");
        }
    }

    /// A chart image that did not derive is no class reading: the
    /// Boolean names the image's refusal, which ends by its own decision,
    /// here a lane choice's "not yet" (an incidence read among them ends
    /// by its own ending, never as undecided).
    #[test]
    fn a_chart_image_that_did_not_derive_ends_by_its_own_decision() {
        let got = boolean_text(JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Image(
            geom_brep::PcurveCertifyError::UnsupportedChart {
                chart: geom::SurfaceKind::Sphere,
            },
        )));
        assert_eq!(
            got,
            "two edges meeting at a vertex on one surface read their family off a chart image \
                 that did not derive: pcurve certification: no sphere-chart lane covers this pcurve — every analytic \
             chart certifies its closed-form (Harmonic) classes, a NURBS chart routes through \
             its description-driven iso/fitted lanes instead of this door, and an image outside \
             the chart's harmonic family belongs to the fitted lane where one exists. \
             There is no way through yet"
        );
    }
}

#[cfg(test)]
mod kernel_text {
    //! **A refused kill or re-mint ends by its door**: at a build, the
    //! kernel-limit last resort, since user geometry reaches Euler
    //! certification's limit there; at rest, the kernel-or-file defect
    //! ending; at the import door, the file's.

    use geom_brep::recourse::Reading;
    use geom_core::FileCoincidence;

    use super::JoinRefusal;

    #[test]
    fn a_refused_join_ends_by_its_door() {
        let refusal = JoinRefusal::Kernel {
            kind: crate::BooleanErrorKind::Euler,
        };
        let lead = "the join of two edges meeting at a vertex on one curve refused (Euler). ";
        let rows = [
            (
                "a build",
                refusal.render(geom_brep::recourse::Reading::Build),
                "Recourse: loosen the tolerance, as a last resort; this refusal may indicate \
                 a kernel bug worth reporting",
            ),
            (
                "at rest",
                refusal.render(Reading::AtRest),
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            (
                "the import door",
                refusal.render(FileCoincidence::new(1e-6)),
                geom_core::DAMAGED_FILE_ENDING,
            ),
        ];
        for (door, got, ending) in rows {
            assert_eq!(got, format!("{lead}{ending}"), "{door}");
        }
    }
}

#[cfg(test)]
mod class_zero_rows {
    //! **The class Zero a join acts on** ([`ClassZero`]): a sphere cap
    //! whose rim is two arcs through one pair of points, the upper on
    //! the parallel at `z = ½`, the lower on a circle through the same
    //! two points tilted about `x` by `tilt` (at zero tilt the same
    //! parallel, written with another reference direction, so the two
    //! carriers are stated apart). Joined, the two arcs are one
    //! closed rim, and each was read on the chart's parallels: the join
    //! hands back the Zero that reading's class gates decided, never the
    //! incidence test's; definite, the tilt keeps the two
    //! arcs. A cylinder wall's ruling split and its upper piece restated
    //! on its own line (`ruled`) joins back on the same reading, its
    //! ruling gate's Zero covering how far the piece stands off the wall. A rim arc split
    //! (`rim_split`) joins back on its cross-section, handing back its
    //! axial gate's Zero. A ruling bent in
    //! band (`bent`: its corner moved round the wall, so each piece
    //! leaves the ruling within the band over its span) refuses typed,
    //! ending on its lever.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use geom_core::{Band, Decide, Point3, Tol, Vec3};

    use super::{BooleanError, JoinFault, JoinReading, join_all};
    use crate::body::Body;
    use crate::construction::{FaceSurface, MefSite, MevSite};

    const Z1: f64 = 0.5;

    /// The cap of the unit sphere above its rim (module docs), the lower
    /// arc on the circle tilted by `tilt` radians; `grow` grows the upper
    /// arc's radius and the lower's by its two values (off the sphere by
    /// about that, which only the incidence test reads: the tilt and
    /// centre gates read nothing).
    fn cap<T: Decide + crate::props::AtRestPolicy>(
        tilt: f64,
        (grow_upper, grow): (f64, f64),
        tol: Tol,
    ) -> Body<T> {
        let tau = core::f64::consts::TAU;
        let c = T::from_f64;
        let p3 = |[x, y, z]: [f64; 3]| Point3::new(c(x), c(y), c(z));
        let v3 = |[x, y, z]: [f64; 3]| Vec3::new(c(x), c(y), c(z));
        let r1 = (1.0 - Z1 * Z1).sqrt();
        let (east, west) = ([r1, 0.0, Z1], [-r1, 0.0, Z1]);
        // The tilted circle: the sphere's section by the plane through
        // the chord `east`–`west` with normal `n`, centred at the foot of
        // the sphere's centre on it, its reference direction off the
        // chord so the parallel's twin is another carrier.
        let n = [0.0, -tilt.sin(), tilt.cos()];
        let h = Z1 * tilt.cos();
        let centre = n.map(|k| k * h);
        let rho = (1.0 - h * h).sqrt();
        let cross = |a: [f64; 3], b: [f64; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        // In the plane, off the chord's direction by 0.3 rad.
        let beta = 0.3_f64;
        let u_ref: [f64; 3] = core::array::from_fn(|i| {
            beta.cos() * [1.0, 0.0, 0.0][i] + beta.sin() * cross(n, [1.0, 0.0, 0.0])[i]
        });
        // The lower arc runs west → east through `y < 0`, so the carrier's
        // axis is whichever of `±n` turns it that way.
        let arc = |axis: [f64; 3]| {
            let v = cross(axis, u_ref);
            let angle = |p: [f64; 3]| {
                let d: [f64; 3] = core::array::from_fn(|i| p[i] - centre[i]);
                dot(d, v).atan2(dot(d, u_ref)).rem_euclid(tau)
            };
            let t0 = angle(west);
            let t1 = angle(east) + if angle(east) < t0 { tau } else { 0.0 };
            let mid = 0.5 * (t0 + t1);
            let y = rho * (mid.cos() * u_ref[1] + mid.sin() * v[1]);
            (axis, t0, t1, y)
        };
        let (axis, t0, t1) = match arc(n) {
            (axis, t0, t1, y) if y < 0.0 => (axis, t0, t1),
            _ => {
                let (axis, t0, t1, _) = arc(n.map(|k| -k));
                (axis, t0, t1)
            }
        };
        let lower = geom::Curve3::circle(
            p3(centre),
            v3(axis),
            geom_core::Size::fixture(c(rho + grow)),
            v3(u_ref),
        );
        let upper = geom::Curve3::circle(
            p3([0.0, 0.0, Z1]),
            Vec3::unit_z(),
            geom_core::Size::fixture(c(r1 + grow_upper)),
            Vec3::unit_x(),
        );
        let mut body = Body::<T>::new();
        let seed = body.mvfs(p3(east), geom_brep::FaceSense::ALONG).unwrap();
        body.set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: geom::Surface::Sphere {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(c(1.0), geom_core::Tol::witness()),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let half = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p3(west),
                geom_brep::EdgeCurveSpec::arc_of_circle(
                    geom_brep::StatedCurve::new(upper),
                    c(0.0),
                    c(core::f64::consts::PI),
                )
                .unwrap(),
                tol,
            )
            .unwrap();
        let below = body
            .mef(
                MefSite::Chords {
                    he1: half.he_minus,
                    he2: half.he_plus,
                },
                geom_brep::EdgeCurveSpec::arc_of_circle(
                    geom_brep::StatedCurve::new(lower),
                    c(t0),
                    c(t1),
                )
                .unwrap(),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        for edge in [half.edge, below.edge] {
            body.describe_at_rest(edge, tol).unwrap();
        }
        crate::mint_pcurves(&mut body, tol).unwrap();
        body
    }

    fn joined<T: Decide + crate::props::AtRestPolicy>(
        tilt: f64,
        grow: (f64, f64),
    ) -> Result<(usize, Vec<super::ClassZero>, Band), JoinFault> {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = cap::<T>(tilt, grow, tol);
        let (joins, _, zeros) =
            join_all(&mut body, band, tol, &|_| true, &super::Freed::default())?;
        Ok((joins.len(), zeros, band))
    }

    fn the_parallels_join_and_hand_back_their_zero<T: Decide + crate::props::AtRestPolicy>(
        scalar: &str,
    ) {
        // One arc off the sphere by half the band's zero, the upper, then
        // the lower: only its incidence reads it, so the row carries the
        // class gates' Zero alone, whichever arc the join keeps.
        let off = 0.5 * Tol::witness().eps();
        for grow in [(off, 0.0), (0.0, off)] {
            let (joins, zeros, _) = joined::<T>(0.0, grow).unwrap();
            assert_eq!(
                joins, 1,
                "{scalar}, {grow:?}: the two arcs of one parallel are one rim"
            );
            let [zero] = zeros.as_slice() else {
                panic!("{scalar}, {grow:?}: one class Zero for the one join, got {zeros:?}");
            };
            assert_ne!(
                zero.gone, zero.kept,
                "{scalar}, {grow:?}: the Zero names both arcs"
            );
            let reading = zero.margin.diagnostic_f64_for_error_text();
            let reach = match reading {
                geom_core::ErrorTextReading::Value(v) => v.abs(),
                geom_core::ErrorTextReading::Enclosure { lo, hi } => lo.abs().max(hi.abs()),
                other => panic!("{scalar}, {grow:?}: the Zero reads a margin, got {other:?}"),
            };
            assert!(
                reach < 0.1 * off,
                "{scalar}, {grow:?}: the margin is the class gates' Zero, not the arc's \
                 incidence miss ({off:e}), got {reading:?}"
            );
        }
    }

    #[test]
    fn the_parallels_join_and_hand_back_their_zero_at_f64() {
        the_parallels_join_and_hand_back_their_zero::<f64>("f64");
    }

    #[test]
    fn the_parallels_join_and_hand_back_their_zero_at_interval() {
        the_parallels_join_and_hand_back_their_zero::<geom_core::Interval>("interval");
    }

    /// The lower arc tilted inside the band's zero (`0.5 ε`): both arcs
    /// still read the chart's parallels, and the tilted arc's axial gate
    /// decides Zero by about `ρ · tilt`, which the row carries; its
    /// incidence reads nothing (an exact section of the sphere), so only
    /// the gates' own reading can make the margin.
    fn a_parallel_tilted_inside_the_zero_carries_its_gates_zero<
        T: Decide + crate::props::AtRestPolicy,
    >(
        scalar: &str,
    ) {
        let eps = Tol::witness().eps();
        let tilt = 0.5 * eps;
        let (joins, zeros, band) = joined::<T>(tilt, (0.0, 0.0)).unwrap();
        assert_eq!(joins, 1, "{scalar}: a tilt inside the zero still joins");
        let [zero] = zeros.as_slice() else {
            panic!("{scalar}: one class Zero for the one join, got {zeros:?}");
        };
        let reach = match zero.margin.diagnostic_f64_for_error_text() {
            geom_core::ErrorTextReading::Value(v) => v.abs(),
            geom_core::ErrorTextReading::Enclosure { lo, hi } => lo.abs().max(hi.abs()),
            other => panic!("{scalar}: the Zero reads a margin, got {other:?}"),
        };
        let rho_tilt = (1.0 - Z1 * Z1).sqrt() * tilt;
        assert!(
            reach >= 0.5 * rho_tilt && reach <= band.zero(),
            "{scalar}: the row carries the axial gate's Zero (about {rho_tilt:e}), got {reach:e}"
        );
    }

    #[test]
    fn a_parallel_tilted_inside_the_zero_carries_its_gates_zero_at_f64() {
        a_parallel_tilted_inside_the_zero_carries_its_gates_zero::<f64>("f64");
    }

    #[test]
    fn a_parallel_tilted_inside_the_zero_carries_its_gates_zero_at_interval() {
        a_parallel_tilted_inside_the_zero_carries_its_gates_zero::<geom_core::Interval>("interval");
    }

    /// Where the wall starts, off the chart's seam.
    const U0: f64 = 0.3;

    /// An open wall of the unit cylinder about `z` over `u ∈ [U0, U0 + 1]`,
    /// `v ∈ [0, 0.4]`, its ruling at `u = U0` split at `v = 0.2` and the
    /// upper piece restated on its own line through the split point,
    /// parallel to the axis and `off` out from the wall, so the two
    /// carriers are stated apart.
    fn ruled<T: Decide + crate::props::AtRestPolicy>(off: f64, tol: Tol) -> Body<T> {
        let c = T::from_f64;
        let mut body = Body::<T>::new();
        let face = crate::test_support::cyl_wall_sheet(
            &mut body,
            crate::test_support::CylFrame {
                origin: geom_core::Point3::origin(),
                axis: Vec3::unit_z(),
                radius: 1.0,
                u_ref: Vec3::unit_x(),
            },
            (U0, U0 + 1.0),
            (0.0, 0.4),
            tol,
        );
        let surface = body.get_face(face).unwrap().surface;
        let on_ruling = |e: &crate::entity::Edge| {
            let curve = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
            let geom::Curve3::Line(line) = curve.carrier() else {
                return false;
            };
            let f = |x: T| x.plain_constant().unwrap_or(f64::NAN);
            (f(line.origin.x) - U0.cos()).abs() < 1e-12
                && (f(line.origin.y) - U0.sin()).abs() < 1e-12
        };
        let ruling = body
            .edges()
            .find(|(_, e)| on_ruling(e))
            .map(|(k, _)| k)
            .expect("the sheet has a ruling at u = 0");
        let (t0, t1) = body
            .get_curve_geom(body.get_edge(ruling).unwrap().curve)
            .unwrap()
            .certified()
            .unwrap()
            .params();
        let split = body.split_edge(ruling, (t0 + t1) * c(0.5), tol).unwrap();
        let end = |h: crate::entity::HalfEdgeKey| {
            let v = body.get_half_edge(h).unwrap().start;
            *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
        };
        let (from, to) = (end(split.he_plus), end(split.he_minus));
        let up = if (to.z - from.z).plain_constant().unwrap_or(f64::NAN) > 0.0 {
            1.0
        } else {
            -1.0
        };
        let (s0, c0) = U0.sin_cos();
        let dir = Vec3::new(c(0.0), c(0.0), c(up));
        let length = (to - from).norm();
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::chart(surface),
            carrier: geom_brep::StatedCurve::new(geom::Curve3::Line(geom::Line {
                origin: from + Vec3::new(c(c0 * off), c(s0 * off), c(0.0)),
                dir: geom_core::UnitVec3::along(dir),
            })),
            param_start: c(0.0),
            param_end: length,
        };
        body.set_edge_curve(split.new_edge, spec, tol).unwrap();
        body.describe_at_rest(ruling, tol).unwrap();
        crate::mint_pcurves(&mut body, tol).unwrap();
        body
    }

    /// The wall of [`ruled`], its top corner on the ruling at `u = U0`
    /// moved round the wall by `shift` (an arc length on the unit
    /// radius), and that ruling restated as the line from its foot to the
    /// moved corner, then split at its middle: two pieces of one line,
    /// each leaving the ruling by `shift / 2` over its span. Its ends stay
    /// on their vertices, so the edge certifies, and its class reading
    /// is metered over each piece (`geom_brep::ruling_miss`).
    fn bent<T: Decide + crate::props::AtRestPolicy>(shift: f64, tol: Tol) -> Body<T> {
        let c = T::from_f64;
        let f = |x: T| x.plain_constant().unwrap_or(f64::NAN);
        let mut body = Body::<T>::new();
        let face = crate::test_support::cyl_wall_sheet(
            &mut body,
            crate::test_support::CylFrame {
                origin: geom_core::Point3::origin(),
                axis: Vec3::unit_z(),
                radius: 1.0,
                u_ref: Vec3::unit_x(),
            },
            (U0, U0 + 1.0),
            (0.0, 0.4),
            tol,
        );
        let surface = body.get_face(face).unwrap().surface;
        let ruling = body
            .edges()
            .find(|(_, e)| {
                let curve = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
                matches!(curve.carrier(), geom::Curve3::Line(line)
                    if (f(line.origin.x) - U0.cos()).abs() < 1e-12
                        && (f(line.origin.y) - U0.sin()).abs() < 1e-12)
            })
            .map(|(k, _)| k)
            .expect("the sheet has a ruling at u = U0");
        let d = body.get_edge(ruling).unwrap().clone();
        let ends = [d.he_plus, d.he_minus].map(|h| {
            let v = body.get_half_edge(h).unwrap().start;
            body.get_vertex(v).unwrap().point
        });
        let z = |k: crate::geometry::PointKey| f(body.points[k].z);
        let (foot, top) = if z(ends[0]) < z(ends[1]) {
            (ends[0], ends[1])
        } else {
            (ends[1], ends[0])
        };
        let (s1, c1) = (U0 + shift).sin_cos();
        let moved = Point3::new(c(c1), c(s1), body.points[top].z);
        body.points[top] = moved;
        let from = body.points[foot];
        let length = (moved - from).norm();
        // The edge runs he_plus's start to its end: foot to top or back.
        let (origin, toward) = if ends[0] == foot {
            (from, moved)
        } else {
            (moved, from)
        };
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::chart(surface),
            carrier: geom_brep::StatedCurve::new(geom::Curve3::Line(geom::Line {
                origin,
                dir: geom_core::UnitVec3::chord(toward - origin).0,
            })),
            param_start: c(0.0),
            param_end: length,
        };
        body.set_edge_curve(ruling, spec, tol).unwrap();
        body.split_edge(ruling, length * c(0.5), tol).unwrap();
        crate::mint_pcurves(&mut body, tol).unwrap();
        body
    }

    fn joined_ruled<T: Decide + crate::props::AtRestPolicy>(
        off: f64,
    ) -> Result<(usize, Vec<super::ClassZero>), JoinFault> {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = ruled::<T>(off, tol);
        let (joins, _, zeros) =
            join_all(&mut body, band, tol, &|_| true, &super::Freed::default())?;
        Ok((joins.len(), zeros))
    }

    fn a_ruling_on_another_line_joins_and_hands_back_its_zero<
        T: Decide + crate::props::AtRestPolicy,
    >(
        scalar: &str,
    ) {
        // The restated piece stands off the wall by half the band's
        // zero, which the ruling gate meters (its standoff term) and the
        // row carries.
        let off = 0.5 * Tol::witness().eps();
        let (joins, zeros) = joined_ruled::<T>(off).unwrap();
        let [zero] = zeros.as_slice() else {
            panic!("{scalar}: one class Zero for the one join, got {zeros:?}");
        };
        assert_eq!(
            joins, 1,
            "{scalar}: the two pieces of the ruling are one edge"
        );
        let reach = match zero.margin.diagnostic_f64_for_error_text() {
            geom_core::ErrorTextReading::Value(v) => v.abs(),
            geom_core::ErrorTextReading::Enclosure { lo, hi } => lo.abs().max(hi.abs()),
            other => panic!("{scalar}: the Zero reads a margin, got {other:?}"),
        };
        assert!(
            reach >= 0.5 * off,
            "{scalar}: the row carries the ruling gate's Zero, which meters the piece's standoff \
             ({off:e} off the wall), got {reach:e}"
        );
    }

    #[test]
    fn a_ruling_on_another_line_joins_and_hands_back_its_zero_at_f64() {
        a_ruling_on_another_line_joins_and_hands_back_its_zero::<f64>("f64");
    }

    #[test]
    fn a_ruling_on_another_line_joins_and_hands_back_its_zero_at_interval() {
        a_ruling_on_another_line_joins_and_hands_back_its_zero::<geom_core::Interval>("interval");
    }

    /// The wall of [`ruled`] unbent, its lower rim arc split at its
    /// middle and each piece restated on the chart alone: two arcs of
    /// one cross-section, which the chart reads on its `v` family by the
    /// axial gate's Zero.
    fn rim_split<T: Decide + crate::props::AtRestPolicy>(tol: Tol) -> Body<T> {
        let mut body = Body::<T>::new();
        let face = crate::test_support::cyl_wall_sheet(
            &mut body,
            crate::test_support::CylFrame {
                origin: geom_core::Point3::origin(),
                axis: Vec3::unit_z(),
                radius: 1.0,
                u_ref: Vec3::unit_x(),
            },
            (U0, U0 + 1.0),
            (0.0, 0.4),
            tol,
        );
        let surface = body.get_face(face).unwrap().surface;
        let rim = body
            .edges()
            .find(|(_, e)| {
                let curve = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
                matches!(curve.carrier(), geom::Curve3::Circle(circle)
                    if circle.frame().origin().z.plain_constant().unwrap_or(f64::NAN).abs()
                        < 1e-12)
            })
            .map(|(k, _)| k)
            .expect("the sheet has a rim arc at v = 0");
        let split = {
            let curve = body.get_edge(rim).unwrap().curve;
            let (t0, t1) = body
                .get_curve_geom(curve)
                .unwrap()
                .certified()
                .unwrap()
                .params();
            body.split_edge(rim, (t0 + t1) * T::from_f64(0.5), tol)
                .unwrap()
        };
        // Each piece restated on the chart alone, so the join reads it on
        // the chart's families rather than on the sheet's surface pair.
        for edge in [rim, split.new_edge] {
            let certified = body
                .get_curve_geom(body.get_edge(edge).unwrap().curve)
                .unwrap()
                .certified()
                .unwrap()
                .clone();
            let (param_start, param_end) = certified.params();
            let spec = geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::chart(surface),
                carrier: geom_brep::StatedCurve::new(certified.carrier().clone()),
                param_start,
                param_end,
            };
            body.set_edge_curve(edge, spec, tol).unwrap();
        }
        crate::mint_pcurves(&mut body, tol).unwrap();
        body
    }

    fn a_cross_section_joins_and_hands_back_its_zero<T: Decide + crate::props::AtRestPolicy>(
        scalar: &str,
    ) {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = rim_split::<T>(tol);
        // The premise: both pieces are read on the chart's `v` family, so
        // the join takes the iso arm, not a pair's or a carrier's.
        let face = body.faces().next().map(|(f, _)| f).unwrap();
        let surface = body.get_face(face).unwrap().surface;
        let chart = body.get_surface(surface).unwrap().clone();
        let mut pieces = 0;
        for (_, e) in body.edges() {
            let curve = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
            if !matches!(curve.carrier(), geom::Curve3::Circle(..))
                || !matches!(curve.description(), geom_brep::EdgeDescription::Chart(_))
            {
                continue;
            }
            pieces += 1;
            let read = geom_brep::chart_iso_family(curve.carrier(), curve.params(), &chart, band);
            assert!(
                matches!(
                    read,
                    Ok(Some(geom_brep::IsoReading {
                        family: geom_brep::IsoFamily::V,
                        zero: Some(_)
                    }))
                ),
                "{scalar}: a rim piece reads the chart's v family on a Zero, got {read:?}"
            );
        }
        assert_eq!(pieces, 2, "{scalar}: both rim pieces are chart-described");
        let (joins, _, zeros) =
            join_all(&mut body, band, tol, &|_| true, &super::Freed::default()).unwrap();
        assert_eq!(joins.len(), 1, "{scalar}: the two rim arcs are one edge");
        let [zero] = zeros.as_slice() else {
            panic!("{scalar}: one class Zero for the one join, got {zeros:?}");
        };
        let reach = match zero.margin.diagnostic_f64_for_error_text() {
            geom_core::ErrorTextReading::Value(v) => v.abs(),
            geom_core::ErrorTextReading::Enclosure { lo, hi } => lo.abs().max(hi.abs()),
            other => panic!("{scalar}: the Zero reads a margin, got {other:?}"),
        };
        assert!(
            reach <= band.zero(),
            "{scalar}: the row carries the axial gate's Zero, got {reach:e}"
        );
    }

    #[test]
    fn a_cross_section_joins_and_hands_back_its_zero_at_f64() {
        a_cross_section_joins_and_hands_back_its_zero::<f64>("f64");
    }

    #[test]
    fn a_cross_section_joins_and_hands_back_its_zero_at_interval() {
        a_cross_section_joins_and_hands_back_its_zero::<geom_core::Interval>("interval");
    }

    fn a_tilt_in_band_refuses_on_its_lever<T: Decide + crate::props::AtRestPolicy>(scalar: &str) {
        let eps = Tol::witness().eps();
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = bent::<T>(6.0 * eps, tol);
        let Err(refusal) = join_all(&mut body, band, tol, &|_| true, &super::Freed::default())
        else {
            panic!("{scalar}: a ruling turned in band refuses the join");
        };
        let refusal = BooleanError::from(refusal);
        let BooleanError::JoinUndecided(undecided) = &refusal else {
            panic!("{scalar}: the join's own refusal, got {refusal:?}");
        };
        assert!(
            matches!(
                undecided.reading,
                JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Undecided(_))
            ),
            "{scalar}: the class reading is in band, got {undecided:?}"
        );
        let build = geom_brep::recourse::ReadAt::Run(geom_brep::recourse::Reading::Build);
        // Read at a build, each door ends on a lever, never on the
        // kernel's defect.
        for (door, text) in [
            ("the boolean", refusal.render(build)),
            (
                "the join door",
                super::JoinRefusal::of(&refusal).render(build),
            ),
        ] {
            assert!(
                text.contains("Recourse: move ") && !text.contains("kernel"),
                "{scalar}, {door}: the in-band reading ends on its lever: {text}"
            );
        }
    }

    #[test]
    fn a_tilt_in_band_refuses_on_its_lever_at_f64() {
        a_tilt_in_band_refuses_on_its_lever::<f64>("f64");
    }

    #[test]
    fn a_tilt_in_band_refuses_on_its_lever_at_interval() {
        a_tilt_in_band_refuses_on_its_lever::<geom_core::Interval>("interval");
    }

    fn a_definite_tilt_keeps_both_arcs<T: Decide + crate::props::AtRestPolicy>(scalar: &str) {
        let (joins, zeros, _) = joined::<T>(0.3, (0.0, 0.0)).unwrap();
        assert_eq!(
            (joins, zeros.len()),
            (0, 0),
            "{scalar}: a tilted arc is no parallel's"
        );
    }

    #[test]
    fn a_definite_tilt_keeps_both_arcs_at_f64() {
        a_definite_tilt_keeps_both_arcs::<f64>("f64");
    }

    #[test]
    fn a_definite_tilt_keeps_both_arcs_at_interval() {
        a_definite_tilt_keeps_both_arcs::<geom_core::Interval>("interval");
    }
}

#[cfg(test)]
mod corner_beside_a_spline {
    //! **What two edges of one chart, a spline among them, are at their
    //! vertex** ([`spline_corner`]): two stretches of one statement that meet
    //! end to end are one curve, and none that overlap or come back; two
    //! statements are a corner where they definitely turn, and one curve that
    //! nothing carries on where they do not; and a spline with no speed at the
    //! vertex says neither.
    #![allow(clippy::unwrap_used, clippy::panic)]

    use std::sync::Arc;

    use geom::Curve3;
    use geom_brep::StatedCurve;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{JoinReading, SplineCorner, Stretch, spline_corner};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The quadratic over `[0, 1]` with these poles, knotted at `0.5`.
    fn spline(poles: [[f64; 2]; 4]) -> StatedCurve<f64> {
        let knots = vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0];
        let knots = geom_core::spline::KnotVector::clamped(knots, 2).unwrap();
        let poles = poles.map(|[x, y]| Point3::new(x, y, 0.0)).to_vec();
        let net = geom::NurbsCurve3::new(knots, poles, vec![1.0; 4]).unwrap();
        StatedCurve::new(Curve3::Nurbs(Arc::new(net)))
    }

    fn arch() -> StatedCurve<f64> {
        spline([[0.0, 0.0], [1.0, 1.0], [2.0, 1.0], [3.0, 0.0]])
    }

    /// The line that leaves the arch's end at `x = 3` by `along`.
    fn line(along: [f64; 2]) -> StatedCurve<f64> {
        StatedCurve::new(Curve3::Line(geom::Line {
            origin: Point3::new(3.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(along[0], along[1], 0.0)),
        }))
    }

    fn stretch(stated: &StatedCurve<f64>, (at_w, at_far): (f64, f64)) -> Stretch<'_, f64> {
        Stretch {
            stated,
            carrier: stated,
            at_w,
            at_far,
            starts_at_w: at_w < at_far,
        }
    }

    /// Both ways round, by name.
    fn asked(a: &Stretch<'_, f64>, b: &Stretch<'_, f64>) -> &'static str {
        let named = |a, b| match spline_corner(a, b, band()) {
            Ok(SplineCorner::Same(_)) => "same",
            Ok(SplineCorner::Corner) => "corner",
            Ok(SplineCorner::Smooth) => "smooth",
            Err(JoinReading::Direction(_)) => "no direction",
            Err(JoinReading::Carrier(_)) => "undecided",
            Err(other) => panic!("{other:?}"),
        };
        let (one, other) = (named(a, b), named(b, a));
        assert_eq!(one, other, "the order they are asked in");
        one
    }

    #[test]
    fn two_stretches_of_one_statement_are_one_where_they_run_on() {
        let arch = arch();
        for w in [0.3, 0.5, 0.8] {
            let kept = stretch(&arch, (w, 0.1));
            assert_eq!(asked(&kept, &stretch(&arch, (w, 0.9))), "same", "{w}");
            // Both on one side of the vertex, one over the other.
            let over = stretch(&arch, (w, 0.2));
            assert_eq!(asked(&kept, &over), "corner", "{w}");
        }
        // The one's end inside the other: they overlap, and run on.
        let (long, late) = (stretch(&arch, (0.6, 0.1)), stretch(&arch, (0.4, 0.9)));
        assert_ne!(asked(&long, &late), "same");
        // Equal numbers stated apart carry nothing on.
        let twin = self::arch();
        let kept = stretch(&arch, (0.3, 0.1));
        assert_eq!(asked(&kept, &stretch(&twin, (0.3, 0.9))), "smooth");
    }

    #[test]
    fn a_spline_beside_a_line_turns_or_runs_on() {
        let arch = arch();
        let kept = stretch(&arch, (1.0, 0.2));
        // The arch comes down its end along (1, −1).
        for (along, want) in [
            ([1.0, 1.0], "corner"),
            ([-1.0, 1.0], "corner"),
            ([1.0, -1.001], "corner"),
            ([1.0, -1.0], "smooth"),
        ] {
            assert_eq!(
                asked(&kept, &stretch(&line(along), (0.0, 1.0))),
                want,
                "{along:?}"
            );
        }
        // The arm there is `|C′| Δt / 3p² = 4√2 · 0.5 / 12`, so a turn whose
        // chord is a few tolerances long over it is neither.
        let off = 3.0 * band().zero() * 2.0 / (2.0_f64.sqrt() / 6.0);
        let near = line([1.0, -1.0 - off]);
        assert_eq!(asked(&kept, &stretch(&near, (0.0, 1.0))), "undecided");
    }

    /// One span of `(t, t²)` over `[a, b]` with weights `(1, w, 1)`, moved
    /// off that curve by `off` of the span's second Chebyshev polynomial: as
    /// far as the certificate lets a fit stand, and at the ends as turned.
    fn fit((a, b): (f64, f64), w: f64, off: f64) -> StatedCurve<f64> {
        let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        let knots = geom_core::spline::KnotVector::clamped(knots, 2).unwrap();
        // Of the weights' ratio, `D / W` is within `off` for `D ≤ off min W`.
        let off = off * w.min(1.0);
        let pole = |x: f64, y: f64, k: f64, w: f64| Point3::new(x, y + off * k / w, 0.0);
        let poles = vec![
            pole(a, a * a, 1.0, 1.0),
            pole(f64::midpoint(a, b), a * b, -3.0, w),
            pole(b, b * b, 1.0, 1.0),
        ];
        let net = geom::NurbsCurve3::new(knots, poles, vec![1.0, w, 1.0]).unwrap();
        StatedCurve::new(Curve3::Nurbs(Arc::new(net)))
    }

    /// **Two fits of one curve are no corner**, however each is off it: cut at
    /// different spans on either side of the vertex, each a tolerance off and
    /// the two off opposite ways, where their directions there are furthest
    /// apart. The same two turned by a hundredth are one.
    ///
    /// Red at the weight of 100 where the arm forgets the weights' ratio, and
    /// at each where it is the span's own speed.
    #[test]
    fn two_fits_of_one_curve_are_no_corner() {
        let eps = band().zero();
        for (before, after) in [(1.0, 1.0), (1.0, 0.125), (0.0625, 0.75), (2.0, 0.03125)] {
            for w in [1.0, 0.5, 3.0, 100.0] {
                for (p, q) in [
                    (1.0, 1.0),
                    (1.0, -1.0),
                    (-1.0, 1.0),
                    (-1.0, -1.0),
                    (0.0, 0.0),
                ] {
                    let what = format!("{before} and {after}, weight {w}, off by {p} and {q}");
                    let into = fit((0.5 - before, 0.5), w, p * eps);
                    let out = fit((0.5, 0.5 + after), w, q * eps);
                    let read = asked(&stretch(&into, (1.0, 0.0)), &stretch(&out, (0.0, 1.0)));
                    assert_ne!(read, "corner", "{what}");
                    if (p, q) == (0.0, 0.0) {
                        assert_eq!(read, "smooth", "{what}");
                    }
                }
            }
        }
        let into = fit((0.0, 0.5), 1.0, eps);
        let turned = line([1.0, 1.01]);
        assert_eq!(
            asked(&stretch(&into, (1.0, 0.0)), &stretch(&turned, (0.0, 1.0))),
            "corner"
        );
    }

    #[test]
    fn a_spline_with_no_speed_at_the_vertex_has_no_direction() {
        let stopped = spline([[0.0, 0.0], [1.0, 1.0], [3.0, 0.0], [3.0, 0.0]]);
        let kept = stretch(&stopped, (1.0, 0.2));
        for along in [[1.0, 1.0], [1.0, -1.0]] {
            let line = line(along);
            assert_eq!(asked(&kept, &stretch(&line, (0.0, 1.0))), "no direction");
        }
        let line = line([1.0, 1.0]);
        let refusal = spline_corner(&kept, &stretch(&line, (0.0, 1.0)), band());
        let Err(reading) = refusal.map(|_| ()) else {
            panic!("no direction to read");
        };
        let vertex = crate::VertexKey::default();
        let undecided = super::JoinUndecided { vertex, reading };
        let build = geom_brep::recourse::Reading::Build;
        for text in [
            super::JoinRefusal::Undecided(undecided.clone()).render(build),
            undecided.render(build),
        ] {
            assert!(text.contains(super::DIRECTION_SUBJECT), "{text}");
            assert!(text.contains("Recourse: "), "{text}");
        }
    }
}

/// **An `OnPair` seam joins on its carrier** (module docs, the carrier
/// arm): two edges between faces on two records of one surface, which
/// share every curve on it, are one edge where they are one curve
/// through their vertex, whatever chart family that curve is on, at
/// every scalar the join reads.
///
/// - Two arcs of one tilted circle on two records of the unit sphere (on
///   no iso family of either chart) join into one closed seam, its
///   carrier stated once or twice; an arc of a parallel beside an arc of
///   the tilted circle is a corner at both ends and stays two.
/// - A chord across a brick's top between two records of its plane, cut
///   at its middle, joins back, its pieces stated on one line or on two
///   collinear ones.
/// - A chord bent at a vertex a hundredth of the way along it, by a third
///   of the band's zero, gives one answer whichever piece the arena lists
///   first: the short piece lies within the zero of the long one's line,
///   but the long one runs a hundred times that clear of the short one's,
///   so the two are not one carrier, and check 11 reads the vertex alike.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod pair_carrier {

    use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};

    use super::join_all;
    use crate::body::Body;
    use crate::construction::{FaceSurface, MefSite, MevSite};
    use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};

    const Z1: f64 = 0.5;
    const TAU: f64 = core::f64::consts::TAU;

    fn tol() -> Tol {
        Tol::witness()
    }

    fn band() -> Band {
        Band::linear(tol()).unwrap()
    }

    fn f<T: Decide>(x: T) -> f64 {
        x.plain_constant().unwrap_or(f64::NAN)
    }

    fn unit_sphere<T: Decide>() -> geom::Surface<T> {
        geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture_at(1.0, geom_core::Tol::witness()),
        }
    }

    fn description<T: Decide>(body: &Body<T>, e: EdgeKey) -> geom_brep::EdgeDescription<T> {
        let curve = body.get_edge(e).unwrap().curve;
        body.get_curve_geom(curve)
            .and_then(crate::CurveGeom::certified)
            .unwrap()
            .description()
            .clone()
    }

    fn on_pair<T: Decide>(body: &Body<T>, e: EdgeKey) -> bool {
        matches!(
            description(body, e),
            geom_brep::EdgeDescription::OnPair { .. }
        )
    }

    fn point<T: Decide>(body: &Body<T>, v: VertexKey) -> Point3<T> {
        *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
    }

    /// The unit sphere cut along a closed curve through `east` and
    /// `west` on the parallel `z = Z1` into two faces, the second on a
    /// record of its own. The lower arc runs `west → east` through
    /// `y < 0` on the circle the plane through that chord tilted by
    /// `tilt` cuts; the upper runs `east → west` through `y > 0`, on the
    /// parallel where `parallel`, else on the tilted circle again, its
    /// reference direction turned by `turn` about its axis (`0` states
    /// it on the lower arc's carrier verbatim).
    fn two_records<T: Decide + crate::props::AtRestPolicy>(
        tilt: f64,
        parallel: bool,
        turn: f64,
    ) -> Body<T> {
        let tol = tol();
        let c = T::from_f64;
        let p3 = |[x, y, z]: [f64; 3]| Point3::new(c(x), c(y), c(z));
        let v3 = |[x, y, z]: [f64; 3]| Vec3::new(c(x), c(y), c(z));
        let r1 = (1.0 - Z1 * Z1).sqrt();
        let (east, west) = ([r1, 0.0, Z1], [-r1, 0.0, Z1]);
        let n = [0.0, -tilt.sin(), tilt.cos()];
        let h = Z1 * tilt.cos();
        let centre = n.map(|k| k * h);
        let rho = (1.0 - h * h).sqrt();
        let cross = |a: [f64; 3], b: [f64; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        // The tilted circle's frame about `axis`, its reference direction
        // `beta` off the chord, and the angles of `west` and `east` on
        // it, `east` the later.
        let frame = |axis: [f64; 3], beta: f64| {
            let u: [f64; 3] = core::array::from_fn(|i| {
                beta.cos() * [1.0, 0.0, 0.0][i] + beta.sin() * cross(axis, [1.0, 0.0, 0.0])[i]
            });
            let v = cross(axis, u);
            let angle = |p: [f64; 3]| {
                let d: [f64; 3] = core::array::from_fn(|i| p[i] - centre[i]);
                dot(d, v).atan2(dot(d, u)).rem_euclid(TAU)
            };
            let t0 = angle(west);
            let t1 = angle(east) + if angle(east) < t0 { TAU } else { 0.0 };
            let mid = 0.5 * (t0 + t1);
            let y = rho * (mid.cos() * u[1] + mid.sin() * v[1]);
            (u, t0, t1, y)
        };
        let beta = 0.3;
        let axis = if frame(n, beta).3 < 0.0 {
            n
        } else {
            n.map(|k| -k)
        };
        let circle = |turn: f64| {
            let (u, t0, t1, _) = frame(axis, beta + turn);
            (
                geom::Curve3::circle(
                    p3(centre),
                    v3(axis),
                    geom_core::Size::fixture(c(rho)),
                    v3(u),
                ),
                t0,
                t1,
            )
        };
        let (lower, t0, t1) = circle(0.0);
        let upper = if parallel {
            let k = geom::Curve3::circle(
                p3([0.0, 0.0, Z1]),
                Vec3::unit_z(),
                geom_core::Size::fixture(c(r1)),
                Vec3::unit_x(),
            );
            geom_brep::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(k),
                c(0.0),
                c(core::f64::consts::PI),
            )
            .unwrap()
        } else {
            let (k, u0, u1) = circle(turn);
            geom_brep::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(k),
                c(u1),
                c(u0 + TAU),
            )
            .unwrap()
        };
        let mut body = Body::<T>::new();
        let seed = body.mvfs(p3(east), geom_brep::FaceSense::ALONG).unwrap();
        body.set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: unit_sphere(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let half = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p3(west),
                upper,
                tol,
            )
            .unwrap();
        let below = body
            .mef(
                MefSite::Chords {
                    he1: half.he_minus,
                    he2: half.he_plus,
                },
                geom_brep::EdgeCurveSpec::arc_of_circle(
                    geom_brep::StatedCurve::new(lower),
                    c(t0),
                    c(t1),
                )
                .unwrap(),
                FaceSurface::New {
                    surface: unit_sphere(),
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .unwrap();
        for edge in [half.edge, below.edge] {
            body.describe_at_rest(edge, tol).unwrap();
        }
        crate::mint_pcurves(&mut body, tol).unwrap();
        body
    }

    fn joined<T: Decide + crate::props::AtRestPolicy>(
        mut body: Body<T>,
    ) -> (Body<T>, usize, usize) {
        let (joins, _, zeros) = join_all(
            &mut body,
            band(),
            tol(),
            &|_| true,
            &super::Freed::default(),
        )
        .unwrap();
        (body, joins.len(), zeros.len())
    }

    fn two_arcs_of_one_tilted_circle_on_two_records_are_one_seam<
        T: Decide + crate::props::AtRestPolicy,
    >(
        scalar: &str,
    ) {
        for turn in [0.0, 0.2] {
            let label = format!("{scalar}, the upper arc's reference turned by {turn}");
            let body = two_records::<T>(0.3, false, turn);
            let edges: Vec<_> = body.edges().map(|(e, _)| e).collect();
            assert_eq!(edges.len(), 2, "{label}: two arcs");
            assert!(
                edges.iter().all(|&e| on_pair(&body, e)),
                "{label}: each arc is the pair the two records under-determine"
            );
            let (body, joins, _) = joined(body);
            assert_eq!(joins, 1, "{label}: the two arcs are one closed seam");
            let [seam] = body.edges().map(|(e, _)| e).collect::<Vec<_>>()[..] else {
                panic!("{label}: one edge left");
            };
            assert!(on_pair(&body, seam), "{label}: the joined seam is the pair");
            let (start, end) = body.edge_vertices(seam).unwrap();
            assert_eq!(start, end, "{label}: the joined seam is closed");
        }
    }

    #[test]
    fn two_arcs_of_one_tilted_circle_on_two_records_are_one_seam_at_f64() {
        two_arcs_of_one_tilted_circle_on_two_records_are_one_seam::<f64>("f64");
    }

    #[test]
    fn two_arcs_of_one_tilted_circle_on_two_records_are_one_seam_at_interval() {
        two_arcs_of_one_tilted_circle_on_two_records_are_one_seam::<Interval>("interval");
    }

    #[test]
    fn a_parallel_beside_a_tilted_circle_on_two_records_is_two_corners() {
        let (_, joins, zeros) = joined(two_records::<f64>(0.3, true, 0.0));
        assert_eq!((joins, zeros), (0, 0), "the two arcs meet at corners");
    }

    /// The unit cube with face geometry declined, its top face, and the
    /// top's half-edge leaving the corner at `(x, y, 1)`.
    fn cube_top<T: Decide + crate::props::AtRestPolicy>() -> (Body<T>, FaceKey) {
        let body = crate::test_support::declined_cube::<T>(tol()).body;
        let top = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| {
                let cycle = body.proven_face(k).edges();
                cycle
                    .iter()
                    .all(|e| f(point(&body, body.get_half_edge(e.half).unwrap().start).z) > 0.5)
            })
            .unwrap();
        (body, top)
    }

    fn leaving<T: Decide>(body: &Body<T>, face: FaceKey, at: [f64; 3]) -> HalfEdgeKey {
        body.proven_face(face)
            .edges()
            .into_iter()
            .map(|e| e.half)
            .find(|&h| {
                let p = point(body, body.get_half_edge(h).unwrap().start);
                (f(p.x) - at[0]).abs() + (f(p.y) - at[1]).abs() + (f(p.z) - at[2]).abs() < 1e-12
            })
            .unwrap()
    }

    /// The top's two records planed, its other edges described, and
    /// `chords` described at rest.
    fn plane_and_describe<T: Decide + crate::props::AtRestPolicy>(
        body: &mut Body<T>,
        chords: &[EdgeKey],
    ) {
        let tol = tol();
        crate::test_support::plane_every_face(body, tol);
        crate::test_support::describe_as_intersections(body, tol);
        for &chord in chords {
            body.describe_at_rest(chord, tol).unwrap();
        }
        crate::mint_pcurves(body, tol).unwrap();
    }

    /// The unit brick, its top divided by the chord from `(0, 0)` to
    /// `(1, 1)` into two faces on two records of `z = 1`, the chord cut
    /// at its middle by `split_edge`; with `restated`, its far piece is
    /// stated on a line of its own, collinear, through the cut. Returns
    /// the body and the two pieces.
    fn split_top<T: Decide + crate::props::AtRestPolicy>(
        restated: bool,
    ) -> (Body<T>, [EdgeKey; 2]) {
        let tol = tol();
        let (mut body, top) = cube_top::<T>();
        let (he1, he2) = (
            leaving(&body, top, [0.0, 0.0, 1.0]),
            leaving(&body, top, [1.0, 1.0, 1.0]),
        );
        let start = |body: &Body<T>, h| point(body, body.get_half_edge(h).unwrap().start);
        let (a, b) = (start(&body, he1), start(&body, he2));
        let chord = body
            .mef(
                MefSite::Chords { he1, he2 },
                crate::test_support::line(a, b),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        plane_and_describe(&mut body, &[chord.edge]);
        let (t0, t1) = body
            .get_curve_geom(body.get_edge(chord.edge).unwrap().curve)
            .and_then(crate::CurveGeom::certified)
            .unwrap()
            .params();
        let half = T::one() / (T::one() + T::one());
        let cut = body.split_edge(chord.edge, (t0 + t1) * half, tol).unwrap();
        if restated {
            let (s, e) = body.edge_vertices(cut.new_edge).unwrap();
            let spec = crate::test_support::line(point(&body, s), point(&body, e));
            let geom_brep::EdgeDescription::OnPair { pair } = description(&body, cut.new_edge)
            else {
                panic!("the far piece is the pair");
            };
            let spec = geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::OnPair {
                    pair,
                    declared: None,
                },
                ..spec
            };
            body.set_edge_curve(cut.new_edge, spec, tol).unwrap();
        }
        (body, [chord.edge, cut.new_edge])
    }

    fn on_the_chord<T: Decide>(body: &Body<T>) -> usize {
        body.edges()
            .map(|(e, _)| e)
            .filter(|&e| on_pair(body, e))
            .count()
    }

    /// Each of [`split_top`]'s two pieces' statements, joined.
    fn a_chord_between_two_records_of_one_plane_joins_back<
        T: Decide + crate::props::AtRestPolicy,
    >(
        scalar: &str,
        zeros_pinned: bool,
    ) -> Vec<(String, Body<T>)> {
        let mut out = Vec::new();
        for restated in [false, true] {
            let label = format!("{scalar}, the far piece restated: {restated}");
            let (body, _) = split_top::<T>(restated);
            assert_eq!(on_the_chord(&body), 2, "{label}: two pieces of the chord");
            let (body, joins, zeros) = joined(body);
            assert_eq!(joins, 1, "{label}: the pieces join");
            if zeros_pinned {
                assert_eq!(
                    zeros,
                    usize::from(restated),
                    "{label}: a join read on the carrier hands back its Zero"
                );
            }
            assert_eq!(on_the_chord(&body), 1, "{label}: one chord, the pair");
            out.push((label, body));
        }
        out
    }

    #[test]
    fn a_chord_between_two_records_of_one_plane_joins_back_at_f64() {
        for (label, body) in a_chord_between_two_records_of_one_plane_joins_back::<f64>("f64", true)
        {
            // The two records of one plane are the fixture's construction
            // state: one face the merge would make, check 12's one finding.
            let rest = crate::test_support::but_mergeable_at(
                crate::validate_geometric(&body, tol()),
                &crate::test_support::glued_edges(&body, geom_core::Tol::witness()),
            );
            assert!(
                rest.is_empty(),
                "{label}: the joined brick is valid at rest but for its split top: {rest:?}"
            );
        }
    }

    /// At `Interval` a stated value wider than a point carries nothing
    /// ([`super::carried_far`]), so a structural join may be read on the
    /// carrier and hand back a Zero: only the join is pinned.
    #[test]
    fn a_chord_between_two_records_of_one_plane_joins_back_at_interval() {
        a_chord_between_two_records_of_one_plane_joins_back::<Interval>("interval", false);
    }

    /// The top's chord from `(0, 0)` to `(1, 1)` bent at the point a
    /// hundredth of the way along it, moved off it by a third of the
    /// band's zero: a strut from the corner `from` to the bend, then the
    /// chord on to the other corner. `from` is the origin corner or the
    /// far one, which mints the two pieces' keys the other way round.
    fn bent_top(from_far: bool) -> Body<f64> {
        let tol = tol();
        let s = 0.01;
        let off = tol.eps() / 3.0 / core::f64::consts::SQRT_2;
        let bend = [s + off, s - off, 1.0];
        let (near, far) = ([0.0, 0.0, 1.0], [1.0, 1.0, 1.0]);
        let (first, last) = if from_far { (far, near) } else { (near, far) };
        let (mut body, top) = cube_top::<f64>();
        let p = |[x, y, z]: [f64; 3]| Point3::new(x, y, z);
        let he = leaving(&body, top, first);
        let strut = body
            .mev(
                MevSite::Fan { he1: he, he2: he },
                p(bend),
                crate::test_support::line(p(first), p(bend)),
                tol,
            )
            .unwrap();
        let chord = body
            .mef(
                MefSite::Chords {
                    he1: leaving(&body, top, bend),
                    he2: leaving(&body, top, last),
                },
                crate::test_support::line(p(bend), p(last)),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        plane_and_describe(&mut body, &[strut.edge, chord.edge]);
        body
    }

    /// The top's chord from the corner `(0, 0)` to `(1, 1)` through a point
    /// off it: an arc of the ellipse whose major axis leaves the first corner
    /// along the chord and stops `past` metres beyond the second, then a line
    /// from the arc's end to the second corner, both the pair two records of
    /// the top's plane under-determine. Returns the vertex between them, the
    /// arc's edge and the line's.
    fn arc_and_line(past: f64) -> (Body<f64>, VertexKey, EdgeKey, EdgeKey) {
        let tol = tol();
        let along = Vec3::new(1.0, 1.0, 0.0) * core::f64::consts::FRAC_1_SQRT_2;
        let half = 0.5 * (core::f64::consts::SQRT_2 + past);
        let (near, far) = ([0.0, 0.0, 1.0], [1.0, 1.0, 1.0]);
        let p = |[x, y, z]: [f64; 3]| Point3::new(x, y, z);
        let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(p(near) + along * half, Vec3::unit_z(), along),
            geom_core::Size::fixture(half),
            geom_core::Size::fixture(0.3),
        ));
        // From the first corner, at half a turn, on to the arc's end.
        let (t0, t1) = (core::f64::consts::PI, 4.2);
        let w = ellipse.eval(t1);
        let (mut body, top) = cube_top::<f64>();
        let he = leaving(&body, top, near);
        let strut = body
            .mev(
                MevSite::Fan { he1: he, he2: he },
                w,
                crate::test_support::line(p(near), w),
                tol,
            )
            .unwrap();
        let chord = body
            .mef(
                MefSite::Chords {
                    he1: leaving(&body, top, [w.x, w.y, w.z]),
                    he2: leaving(&body, top, far),
                },
                crate::test_support::line(w, p(far)),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        plane_and_describe(&mut body, &[strut.edge, chord.edge]);
        let geom_brep::EdgeDescription::OnPair { pair } = description(&body, strut.edge) else {
            panic!("the strut is the pair");
        };
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::OnPair {
                pair,
                declared: None,
            },
            carrier: geom_brep::StatedCurve::new(ellipse),
            param_start: t0,
            param_end: t1,
        };
        body.set_edge_curve(strut.edge, spec, tol).unwrap();
        (body, strut.vertex, strut.edge, chord.edge)
    }

    /// **The joined edge's far parameter is stored only where the kept
    /// carrier's reading certifies it** ([`super::joined_spec`], of a join
    /// that no reading of the carrier walked to). An ellipse's arc and a line
    /// to a corner the ellipse passes through, passes by within the band, or
    /// passes well clear of: the parameter is the corner's on the ellipse, the
    /// join refuses undecided on the carrier, and it refuses. Red where the
    /// last foot's place is stored unread.
    #[test]
    fn a_joined_edges_far_parameter_is_one_the_carrier_reads() {
        let spec = |past: f64| {
            let (body, w, kept, gone) = arc_and_line(past);
            let far = body.edge_vertices(gone).unwrap();
            let join = super::Join {
                he: body.get_edge(gone).unwrap().he_minus,
                gone,
                kept,
                far: if far.0 == w { far.1 } else { far.0 },
                closed: false,
                planar: false,
                class: None,
                run_on: None,
            };
            super::joined_spec(&body, w, &join, band())
        };
        let on = spec(0.0).unwrap();
        assert!((on.param_end - TAU).abs() < 1e-9, "{}", on.param_end);
        let zero = band().zero();
        let undecided = spec(5.0 * zero);
        assert!(
            matches!(
                undecided,
                Err(super::JoinFault::Undecided(super::JoinUndecided {
                    reading: super::JoinReading::Carrier(_),
                    ..
                }))
            ),
            "{:?}",
            undecided.map(|s| s.param_end)
        );
        let off = spec(1e-3);
        assert!(
            matches!(
                off,
                Err(super::JoinFault::CarrierUnsupported { closed: false, .. })
            ),
            "{:?}",
            off.map(|s| s.param_end)
        );
    }

    /// **A station the carrier's reading leaves undecided places nothing past
    /// the vertex** ([`super::one_carrier`]). A wire's two edges at `w`, the
    /// second running back over most of the first or on past it, its far end on
    /// the first's line or five zeros off it. On the line, back is off and on is
    /// one carrier; undecided, both refuse. Red where an undecided station's
    /// foot still says which side of `w` it stands: running back reads off.
    ///
    /// The two edges are near one length, or the first's far end would stand
    /// clear of the second's line and read off.
    #[test]
    fn an_undecided_station_does_not_place_the_far_end() {
        let zero = band().zero();
        let read = |x: f64, off: f64| {
            let (a, w) = (Point3::origin(), Point3::new(1.0, 0.0, 0.0));
            let far = Point3::new(x, off, 0.0);
            let mut body = Body::<f64>::new();
            let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
            let first = body
                .mev(
                    MevSite::Lone {
                        r#loop: seed.r#loop,
                    },
                    w,
                    crate::test_support::line(a, w),
                    tol(),
                )
                .unwrap();
            let he = first.he_minus;
            let second = body
                .mev(
                    MevSite::Fan { he1: he, he2: he },
                    far,
                    crate::test_support::line(w, far),
                    tol(),
                )
                .unwrap();
            let piece = |e| super::Piece::of(&body, e, first.vertex).unwrap();
            super::one_carrier(&piece(first.edge), &piece(second.edge), band())
        };
        use super::OneCarrier::{Off, On};
        assert!(matches!(read(0.01, 0.0), Ok(Off)), "{:?}", read(0.01, 0.0));
        assert!(
            matches!(read(1.99, 0.0), Ok(On { .. })),
            "{:?}",
            read(1.99, 0.0)
        );
        for x in [0.01, 1.99] {
            let got = read(x, 5.0 * zero);
            assert!(
                matches!(got, Err(geom::CarrierRefusal::Escalated(_))),
                "to {x}: {got:?}"
            );
        }
    }

    #[test]
    fn a_bent_chord_reads_alike_whichever_piece_the_arena_lists_first() {
        let read = |from_far: bool| {
            let body = bent_top(from_far);
            assert_eq!(on_the_chord(&body), 2, "from_far {from_far}: two pieces");
            let joinable = super::joinable_vertices(&body, band()).unwrap().len();
            let (_, joins, _) = joined(body);
            (joinable, joins)
        };
        assert_eq!(
            (read(false), read(true)),
            ((0, 0), (0, 0)),
            "the bend is a corner of the chord in both key orders, and check 11 reads it alike"
        );
    }
}

/// **A join undecided at rest stands as its words read, on every
/// reading** (`ValidationError::JoinUndecidedAtRest`): the agreement
/// row's rule (`finish::standing_tests::ending_disagrees`) over each arm
/// of [`JoinReading`]. Red
/// where an arm's standing parts from its ending: a margin in band, an
/// unwalked carrier, a face not read, a chart class undecided or a
/// chart image refused.
#[cfg(test)]
#[allow(clippy::expect_used)]
mod at_rest_standing {
    use super::{JoinReading, JoinUndecided, SplineFaceUnread};
    use crate::ValidationError;
    use geom_core::{Band, Indeterminate, MarginDiag};

    #[test]
    fn a_join_undecided_at_rest_stands_as_its_words_read() {
        let diag = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).expect("a well-formed band"),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let readings = [
            JoinReading::Regularity(diag),
            JoinReading::Crease(diag),
            JoinReading::Carrier(diag),
            JoinReading::CarrierUnwalked(geom::PieceWalkRefusal::Exhausted),
            JoinReading::CarrierUnwalked(geom::PieceWalkRefusal::Unbounded),
            JoinReading::SplineFace(SplineFaceUnread::NoNormal(Err(diag))),
            JoinReading::SplineFace(SplineFaceUnread::NoNormal(Ok(diag.margin))),
            JoinReading::SplineFace(SplineFaceUnread::Unplaced),
            JoinReading::SplineFace(SplineFaceUnread::SmoothAtAFit),
            JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Undecided(diag)),
            JoinReading::ChartClass(geom_brep::IsoFamilyRefusal::Image(
                geom_brep::PcurveCertifyError::IntervalNotForward,
            )),
        ];
        let wrong: Vec<String> = readings
            .into_iter()
            .filter_map(|reading| {
                let finding = ValidationError::JoinUndecidedAtRest {
                    undecided: JoinUndecided {
                        vertex: crate::entity::VertexKey::default(),
                        reading: reading.clone(),
                    },
                };
                crate::finish::standing_tests::ending_disagrees(&finding)
                    .map(|why| format!("{reading:?} {why}"))
            })
            .collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}

/// **The pair read beside a spline face** ([`class_beside_a_spline`]): the
/// unit cube, its front face's upper edge split at its middle, with the
/// front face's surface, and in one row the top's, replaced under its own
/// key by a net whose last row is that edge's line and whose slope there
/// each row draws. The corner the wall makes with the top is the row's one
/// variable, so each row reads the vertex alone.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_face {
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use geom::{NurbsSurface, Surface};
    use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Interval, Point3, Tol, Vec3};

    use super::{JoinReading, JoinUndecided, Pass, SplineFaceUnread, joinable, joinable_at_rest};
    use crate::body::Body;
    use crate::entity::VertexKey;
    use crate::props::AtRestPolicy;
    use crate::test_support_fixtures::{describe_as_intersections, geometric_cube};

    /// One knot at the vertex's parameter would be `[0, 0, 0, 1, 1, 1]`'s
    /// none, `SIMPLE`'s one and `CREASE`'s two.
    const PLAIN: &[f64] = &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    const SIMPLE: &[f64] = &[0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0];
    const CREASE: &[f64] = &[0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0];

    /// [`wall_from`] the unit segment of `x` at `y = 0`, `z = 1`.
    fn wall(knots: &[f64], down: &[Vec3<f64>], weights: &[f64]) -> Surface<f64> {
        // The Greville abscissas, so the row runs at unit speed in `u`.
        let row: Vec<_> = (0..down.len())
            .map(|i| Point3::new(0.5 * (knots[i + 1] + knots[i + 2]), 0.0, 1.0))
            .collect();
        wall_from(knots, &row, down, weights)
    }

    /// The chart `(u, v)`, degree 2 in `u` over `knots` and 1 in `v`, whose
    /// row `v = 1` is `row` and whose row `v = 0` lies `down` from it, one
    /// vector per control point.
    fn wall_from(
        knots: &[f64],
        row: &[Point3<f64>],
        down: &[Vec3<f64>],
        weights: &[f64],
    ) -> Surface<f64> {
        let ku = KnotVector::clamped(knots.to_vec(), 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let (mut control, mut w) = (Vec::new(), Vec::new());
        for ((&top, &d), &weight) in row.iter().zip(down).zip(weights) {
            control.extend([top + d, top]);
            w.extend([weight; 2]);
        }
        Surface::Nurbs(Arc::new(NurbsSurface::new(ku, kv, control, w).unwrap()))
    }

    /// Straight down: the wall square to the top.
    fn square() -> Vec3<f64> {
        Vec3::new(0.0, 0.0, -1.0)
    }

    /// The unit cube, each edge the intersection of its two planes.
    fn cube<T: AtRestPolicy>() -> Body<T> {
        let tol = Tol::witness();
        let mut body = geometric_cube::<T>(tol).body;
        describe_as_intersections(&mut body, tol);
        body
    }

    /// [`split_in`] the plain cube.
    fn split_beside(front: Surface<f64>, top: Option<Surface<f64>>) -> (Body<f64>, VertexKey) {
        split_in(cube(), Some(front), top)
    }

    /// `body`, a [`cube`], with its front face's upper edge split and the
    /// surfaces of that edge's two faces replaced, where given; and the
    /// split vertex.
    fn split_in<T: AtRestPolicy>(
        mut body: Body<T>,
        front: Option<Surface<f64>>,
        top: Option<Surface<f64>>,
    ) -> (Body<T>, VertexKey) {
        let tol = Tol::witness();
        let on_edge = |v| {
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            p.y.value_channel() == 0.0 && p.z.value_channel() == 1.0
        };
        let edge = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (a, b) = body.edge_vertices(e).unwrap();
                on_edge(a) && on_edge(b)
            })
            .unwrap();
        let (s1, s2) = crate::readback::edge_sides(&body, edge).unwrap().surfaces();
        let flat_z = |s: &Surface<T>| matches!(s, Surface::Plane { frame, .. } if frame.axis().z.value_channel().abs() > 0.5);
        let (front_key, top_key) = if flat_z(body.get_surface(s1).unwrap()) {
            (s2, s1)
        } else {
            (s1, s2)
        };
        let curve = body.get_curve_geom(body.get_edge(edge).unwrap().curve);
        let (t0, t1) = curve
            .and_then(crate::CurveGeom::certified)
            .unwrap()
            .params();
        let w = body
            .split_edge(edge, T::from_f64(0.5) * (t0 + t1), tol)
            .unwrap()
            .vertex;
        let p = body.get_point(body.get_vertex(w).unwrap().point).unwrap();
        assert_eq!([p.x, p.y, p.z].map(|c| c.value_channel()), [0.5, 0.0, 1.0]);
        for (key, surface) in [(front_key, front), (top_key, top)] {
            if let Some(surface) = surface {
                *body.surface_mut(key).unwrap() = surface.fixture_at(geom_core::lift::Embed);
            }
        }
        (body, w)
    }

    /// What the join says of the vertex.
    #[derive(Clone, Debug, PartialEq)]
    enum Says {
        Joins,
        Stays,
        Refuses(JoinReading),
    }

    /// The join's answer at the vertex, which check 11's reading agrees
    /// with.
    fn says<T: AtRestPolicy>((body, w): &(Body<T>, VertexKey)) -> Says {
        let band = Band::linear(Tol::witness()).unwrap();
        let none = super::Freed::default();
        let says = match joinable(body, *w, &Pass::of(body, &none), band) {
            Ok(Some(_)) => Says::Joins,
            Ok(None) => Says::Stays,
            Err(JoinUndecided { vertex, reading }) => {
                assert_eq!(vertex, *w);
                Says::Refuses(reading)
            }
        };
        let at_rest = joinable_at_rest(body, band)
            .into_iter()
            .find_map(|read| match read {
                Ok(v) => (v == *w).then_some(Says::Joins),
                Err(why) => (why.vertex == *w).then_some(Says::Refuses(why.reading)),
            })
            .unwrap_or(Says::Stays);
        assert_eq!(at_rest, says, "check 11 reads the vertex as the join does");
        says
    }

    #[test]
    fn a_vertex_beside_a_spline_wall_joins() {
        for (what, wall) in [
            ("a plain net", wall(PLAIN, &[square(); 3], &[1.0; 3])),
            ("a simple knot", wall(SIMPLE, &[square(); 4], &[1.0; 4])),
            (
                "a swaying net",
                wall(
                    PLAIN,
                    &[
                        square() + Vec3::new(0.0, -0.4, 0.0),
                        square() + Vec3::new(0.1, 0.6, 0.0),
                        square(),
                    ],
                    &[1.0; 3],
                ),
            ),
        ] {
            assert_eq!(says(&split_beside(wall, None)), Says::Joins, "{what}");
        }
    }

    /// The pair is read at `Interval` as at `f64`: the square corner joins
    /// and the crease's vertex stays.
    #[test]
    fn a_vertex_beside_a_spline_wall_reads_at_interval() {
        for (knots, want) in [(SIMPLE, Says::Joins), (CREASE, Says::Stays)] {
            let count = knots.len() - 3;
            let front = wall(knots, &vec![square(); count], &vec![1.0; count]);
            let split = split_in(cube::<Interval>(), Some(front), None);
            assert_eq!(says(&split), want);
        }
    }

    #[test]
    fn a_vertex_between_two_spline_faces_joins() {
        let top = wall(PLAIN, &[Vec3::new(0.0, 1.0, 0.0); 3], &[1.0; 3]);
        let front = wall(SIMPLE, &[square(); 4], &[1.0; 4]);
        assert_eq!(says(&split_beside(front, Some(top))), Says::Joins);
    }

    /// The wall leaves the top at a corner of slope `1 + slope` at the
    /// edge's ends and `slope` at the vertex, where a slope of zero is the
    /// wall tangent to the top. Up a ladder of slopes from far under the
    /// band to far over it the answer is that the vertex stays, then that
    /// the wedge is undecided, then the join, and never goes back.
    #[test]
    fn a_vertex_where_the_wall_turns_tangent_is_joined_only_past_the_band() {
        let band = Band::linear(Tol::witness()).unwrap();
        let mut seen = Vec::new();
        for k in (-8_i32..=25).step_by(3) {
            let slope = band.zero() * 10f64.powf(f64::from(k) / 4.0);
            let down = |h: f64| Vec3::new(0.0, 1.0, -h);
            let front = wall(
                PLAIN,
                &[down(slope + 1.0), down(slope - 1.0), down(slope + 1.0)],
                &[1.0; 3],
            );
            seen.push(match says(&split_beside(front, None)) {
                Says::Stays => 0,
                Says::Refuses(JoinReading::Regularity(diag)) => {
                    assert!(!diag.margin.is_invalid(), "{diag:?}");
                    1
                }
                Says::Joins => 2,
                other => panic!("slope {slope:e}: {other:?}"),
            });
        }
        assert!(seen.is_sorted(), "{seen:?}");
        for answer in 0..3 {
            assert!(seen.contains(&answer), "{answer} in {seen:?}");
        }
    }

    /// **The class at the vertex is the angle about the edge** (C7): the top
    /// is a plane that leans along the edge, off it by 0.9 of the band at
    /// its ends, and the wall leaves the edge flat, tangent to the top about
    /// it. So the vertex stays, as under a level top. Red (undecided) where
    /// the plane's own normal is read, whose lean along the edge is no angle
    /// between the faces.
    #[test]
    fn a_plane_that_leans_along_the_edge_turns_no_vertex() {
        let band = Band::linear(Tol::witness()).unwrap();
        let flat = || wall(PLAIN, &[Vec3::new(0.0, 1.0, 0.0); 3], &[1.0; 3]);
        for lean in [0.0, 1.8 * band.zero()] {
            let top = Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.5, 0.0, 1.0),
                    Vec3::new(-lean, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, lean),
                ),
            };
            let split = split_beside(flat(), Some(top));
            assert_eq!(says(&split), Says::Stays, "{lean:e}");
        }
    }

    /// The wall is folded by `angle` across a knot line, of multiplicity its
    /// degree, that ends at the vertex. The two edges are one line, so both
    /// sides' normals agree at the vertex itself and part below it: the
    /// vertex stays by the knot alone, whatever the angle, none included,
    /// as an edge's own crease keeps it. Read with the wall on either side
    /// of the edge.
    #[test]
    fn a_vertex_on_a_crease_of_the_wall_stays_at_every_angle() {
        let band = Band::linear(Tol::witness()).unwrap();
        let mut on_plus = BTreeSet::new();
        for angle in [
            0.0,
            0.3 * band.zero(),
            0.5 * (band.zero() + band.escalate()),
            30.0 * band.escalate(),
            0.2,
        ] {
            let (sin, cos) = angle.sin_cos();
            // `down` as it leaves the edge, the wall being the front face or
            // the top.
            let folded = |straight: Vec3<f64>, turned: Vec3<f64>| {
                let mid = (straight + turned) * 0.5;
                let down = [straight, straight, mid, turned, turned];
                wall(CREASE, &down, &[1.0; 5])
            };
            let front = folded(square(), Vec3::new(0.0, sin, -cos));
            let top = folded(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, cos, sin));
            for (front, top) in [(Some(front), None), (None, Some(top))] {
                let split = split_in(cube::<f64>(), front, top);
                let (body, w) = &split;
                let (e, d) = body
                    .edges()
                    .find(|&(e, _)| {
                        let (a, b) = body.edge_vertices(e).unwrap();
                        a == *w || b == *w
                    })
                    .unwrap();
                let plus = crate::readback::edge_sides_of(body, e, d).plus.face;
                on_plus.insert(
                    body.face(plus)
                        .unwrap()
                        .surface()
                        .unwrap()
                        .spline_chart()
                        .is_some(),
                );
                assert_eq!(says(&split), Says::Stays, "angle {angle:e}");
            }
        }
        assert_eq!(on_plus.len(), 2, "the wall on each side of the edge");
    }

    /// **A vertex on a closed wall's smooth seam joins**: the rim across the
    /// seam of a straight closed wall, split on the seam, reads the wall's
    /// one normal there from both its edges, square to the end it bounds.
    /// The joined rim runs past the seam as the one split did, and the body
    /// finishes.
    #[test]
    fn a_vertex_on_a_smooth_seam_of_the_wall_joins() {
        use crate::test_support_closed_wall::{barrel_solid, straight_barrel};
        let tol = Tol::witness();
        let mut body = barrel_solid(&straight_barrel(), (0.2, 0.7), tol);
        let rim = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (t0, t1) = body.edge(e).unwrap().certified().unwrap().params();
                t0 < 1.0 && 1.0 < t1
            })
            .expect("a rim across the seam");
        let edges = body.edges().count();
        // Stated as the booleans state it, its faces' intersection.
        let band = Band::linear(tol).unwrap();
        crate::describe::describe_edges(&mut body, [rim], &[], band, tol)
            .unwrap_or_else(|e| panic!("the rim is described: {e:?}"));
        let w = body.split_edge(rim, 1.0, tol).unwrap().vertex;
        let p = body.get_point(body.get_vertex(w).unwrap().point).unwrap();
        assert!((p.x - 1.0).abs() < 1e-15 && p.y.abs() < 1e-15, "{p:?}");
        let split = (body, w);
        assert_eq!(says(&split), Says::Joins);
        let mut body = split.0;
        let joined = body.join_edges(band, tol).expect("the join");
        assert_eq!(joined.len(), 1);
        let whole = crate::test_support::finished("the joined wall", body, tol);
        assert_eq!(whole.edges().count(), edges);
    }

    /// The wall holds one of the two edges and curls away under the other,
    /// which so has no place on its chart: the vertex refuses, whichever of
    /// the two the join reads first.
    #[test]
    fn a_wall_that_holds_one_edge_alone_refuses() {
        let row = |ys: [f64; 4]| {
            let at = |(x, y)| Point3::new(x, y, 1.0);
            [0.0, 0.25, 0.75, 1.0]
                .into_iter()
                .zip(ys)
                .map(at)
                .collect::<Vec<_>>()
        };
        for ys in [[0.0, 0.0, 0.0, 0.3], [0.3, 0.0, 0.0, 0.0]] {
            let front = wall_from(SIMPLE, &row(ys), &[square(); 4], &[1.0; 4]);
            assert_eq!(
                says(&split_beside(front, None)),
                Says::Refuses(JoinReading::SplineFace(SplineFaceUnread::Unplaced)),
                "{ys:?}"
            );
        }
    }

    /// A flat wall whose net holds a crease run beside the vertex, on either
    /// side: the wall's arm is bounded over its whole net, and no bound is
    /// read across a crease, so the vertex refuses though the wall is smooth
    /// at it. No finished body holds such a wall: check 1 refuses a face
    /// chart with an interior crease, wherever on the chart it runs.
    #[test]
    fn a_wall_creased_away_from_the_vertex_refuses_and_finishes_no_body() {
        for k in [0.3, 0.7] {
            let front = wall(
                &[0.0, 0.0, 0.0, k, k, 1.0, 1.0, 1.0],
                &[square(); 5],
                &[1.0; 5],
            );
            let split = split_beside(front, None);
            assert!(
                matches!(says(&split), Says::Refuses(JoinReading::Regularity(_))),
                "{k}: {:?}",
                says(&split)
            );
            let creased = split.0.faces().any(|(f, _)| {
                let chart = split.0.face(f).unwrap().surface().unwrap().spline_chart();
                chart.is_some_and(|net| !crate::validate::surface_crease_errors(f, net).is_empty())
            });
            assert!(creased, "{k}: check 1 names the crease");
        }
    }

    /// The two edges meet at the vertex a height `h` off the straight, so at
    /// an angle of about `4 h`, on a wall creased where they meet: they are
    /// two edges, and stay two below, in and above the band. On a wall with
    /// no crease there the bend is no curve of the pair: past the band the
    /// edges are not described on it, and below the two are one edge, which
    /// the join certifies whole.
    #[test]
    fn two_edges_at_an_angle_join_only_where_one_smooth_wall_holds_both() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let up = |x: f64, y: f64| Point3::new(x, y, 1.0);
        // The split cube bent to `h`, or `None` where an edge refuses.
        let bent = |h: f64, front: Surface<f64>| {
            let (mut body, w) = split_beside(front, None);
            let at = body.get_vertex(w).unwrap().point;
            *body.points.get_mut(at).unwrap() = up(0.5, -h);
            let halves: Vec<_> = body
                .edges()
                .map(|(e, _)| (e, body.edge_vertices(e).unwrap()))
                .filter(|&(_, (a, b))| a == w || b == w)
                .collect();
            assert_eq!(halves.len(), 2);
            for (e, (a, b)) in halves {
                let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                let (p, q) = (p(a), p(b));
                let (s1, s2) = crate::readback::edge_sides(&body, e).unwrap().surfaces();
                let mut spec = EdgeCurveSpec::line_between(p, q);
                spec.description = EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(s1, s2),
                    selector: CurveSelector::Witness(p.lerp(q, 0.5)),
                };
                body.set_edge_curve(e, spec, tol).ok()?;
            }
            Some((body, w))
        };
        let below = 0.3 * band.zero();
        let inside = 0.5 * (band.zero() + band.escalate());
        for h in [below, inside, 30.0 * band.escalate(), 0.05] {
            let row = [
                up(0.0, 0.0),
                up(0.25, -0.5 * h),
                up(0.5, -h),
                up(0.75, -0.5 * h),
                up(1.0, 0.0),
            ];
            let creased = bent(h, wall_from(CREASE, &row, &[square(); 5], &[1.0; 5]))
                .unwrap_or_else(|| panic!("{h:e}: each edge lies on its own piece"));
            assert_eq!(says(&creased), Says::Stays, "creased, {h:e}");

            let plain = bent(h, wall(PLAIN, &[square(); 3], &[1.0; 3]));
            assert_eq!(plain.is_some(), h == below, "plain, {h:e}");
            if let Some((mut body, w)) = plain {
                let joins = body.join_edges(band, tol).expect("the two are one edge");
                assert_eq!(joins.iter().map(|j| j.vertex).collect::<Vec<_>>(), [w]);
            }
        }
    }

    /// A crease in the band of the vertex refuses, on its own distance.
    #[test]
    fn a_vertex_in_the_band_of_a_crease_refuses() {
        let band = Band::linear(Tol::witness()).unwrap();
        let k = 0.5 + 0.5 * (band.zero() + band.escalate());
        let knots = [0.0, 0.0, 0.0, k, k, 1.0, 1.0, 1.0];
        let front = wall(&knots, &[square(); 5], &[1.0; 5]);
        match says(&split_beside(front, None)) {
            Says::Refuses(JoinReading::SplineFace(SplineFaceUnread::NoNormal(Err(diag)))) => {
                assert!(!diag.margin.is_invalid(), "{diag:?}");
            }
            other => panic!("{other:?}"),
        }
    }

    /// The wall pinches to nothing at the vertex, plain or weighted, so its
    /// chart has no normal there: the length off the pinch reads zero, or
    /// no length at all where nothing about it changes, and both refuse.
    #[test]
    fn a_vertex_where_the_walls_normal_vanishes_refuses() {
        for weights in [[1.0; 3], [1.0, 2.0, 1.0]] {
            // Zero at the middle: `d0 w0 + 2 d1 w1 + d2 w2 = 0`.
            let pinched = square() * (-1.0 / weights[1]);
            let front = wall(PLAIN, &[square(), pinched, square()], &weights);
            let says = says(&split_beside(front, None));
            assert!(
                matches!(
                    says,
                    Says::Refuses(JoinReading::SplineFace(SplineFaceUnread::NoNormal(_)))
                ),
                "{weights:?}: {says:?}"
            );
        }
    }

    /// A wall that does not hold the edge gives the vertex no place on its
    /// chart.
    #[test]
    fn a_vertex_with_no_place_on_the_wall_refuses() {
        let mut lifted = Vec::new();
        for x in [0.0, 0.5, 1.0] {
            lifted.extend([Point3::new(x, 0.3, 0.0), Point3::new(x, 0.3, 1.5)]);
        }
        let front = Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                KnotVector::clamped(PLAIN.to_vec(), 2).unwrap(),
                KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                lifted,
                vec![1.0; 6],
            )
            .unwrap(),
        ));
        assert_eq!(
            says(&split_beside(front, None)),
            Says::Refuses(JoinReading::SplineFace(SplineFaceUnread::Unplaced))
        );
    }

    /// **The join door refuses whole** (`Body::join_edges`): one of the
    /// cube's ordinary edges split at its middle, a joinable vertex and the
    /// first in arena order, then the wall's edge, whose vertex lies in the
    /// band of the wall's crease. The door refuses before any kill, so the
    /// ordinary vertex is not joined either and the body is exactly as it
    /// was.
    #[test]
    fn a_join_refused_in_the_band_leaves_the_body_as_found() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = cube::<f64>();
        let at_back = |body: &Body<f64>, v| {
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            p.y == 1.0
        };
        let line = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let (a, b) = body.edge_vertices(e).unwrap();
                at_back(&body, a) && at_back(&body, b)
            })
            .unwrap();
        let ordinary = body.split_edge(line, 0.5, tol).unwrap().vertex;
        let k = 0.5 + 0.5 * (band.zero() + band.escalate());
        let knots = [0.0, 0.0, 0.0, k, k, 1.0, 1.0, 1.0];
        let front = wall(&knots, &[square(); 5], &[1.0; 5]);
        let (mut body, w) = split_in(body, Some(front), None);
        let read = joinable_at_rest(&body, band);
        assert!(
            matches!(&read[..], [Ok(first), Err(why)] if *first == ordinary && why.vertex == w),
            "the ordinary vertex is read first: {read:?}"
        );
        let before = format!("{body:?}");
        let got = body.join_edges(band, tol);
        assert!(
            matches!(got, Err(crate::BooleanError::JoinUndecided(_))),
            "{got:?}"
        );
        assert_eq!(format!("{body:?}"), before, "refused, so untouched");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod far {
    //! **The joined edge's far parameter, where the join is not on the
    //! carrier arm** ([`joined_spec`]'s last rung): it is stored, so it is
    //! read on the carrier, and it is short of a whole turn by an arc in
    //! metres. A wire of two edges at `w`, each on a carrier of its own.

    use core::f64::consts::TAU;

    use geom::{Curve3, Surface};
    use geom_core::{Band, Point3, Size, Tol, UnitVec3, Vec3};

    use super::{Join, OneCarrier, Piece, joined_spec, one_carrier};
    use crate::body::Body;
    use crate::euler::MevSite;
    use crate::test_support_fixtures::fresh_keyed_body;

    /// One edge: the two surfaces it is the section of, its carrier, and
    /// its interval.
    type Leg = ([Surface<f64>; 2], Curve3<f64>, (f64, f64));

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The wire `a` then `b`, joined at the vertex between them: `a` kept,
    /// run on up its carrier, or with `back` `b` kept, run on down it.
    fn wire(a: &Leg, b: &Leg, back: bool) -> (Body<f64>, crate::VertexKey, Join<f64>) {
        wire_by(a, b, back, |_, _, carrier, (t0, t1)| {
            geom_brep::CurveSelector::Witness(carrier.eval(geom::mid_param(t0, t1)))
        })
    }

    /// [`wire`], each leg's locus selected by `by`.
    fn wire_by(
        a: &Leg,
        b: &Leg,
        back: bool,
        by: impl Fn(
            &Body<f64>,
            geom_brep::SurfacePair,
            &Curve3<f64>,
            (f64, f64),
        ) -> geom_brep::CurveSelector<f64>,
    ) -> (Body<f64>, crate::VertexKey, Join<f64>) {
        let tol = Tol::witness();
        let mut body = fresh_keyed_body::<f64>();
        let seed = body
            .mvfs(a.1.eval(a.2.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let leg = |body: &mut Body<f64>, site, (on, carrier, (t0, t1)): &Leg| {
            let [f, g] = on.clone().map(|s| body.add_surface(s));
            let pair = geom_brep::SurfacePair::new(f, g);
            let spec = geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::Intersection {
                    pair,
                    selector: by(body, pair, carrier, (*t0, *t1)),
                },
                carrier: geom_brep::StatedCurve::new(carrier.clone()),
                param_start: *t0,
                param_end: *t1,
            };
            body.mev(site, carrier.eval(*t1), spec, tol).unwrap()
        };
        let first = leg(
            &mut body,
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            a,
        );
        let at = first.he_minus;
        let second = leg(&mut body, MevSite::Fan { he1: at, he2: at }, b);
        let start = body.edge_vertices(first.edge).unwrap().0;
        let (he, gone, kept, far) = if back {
            (first.he_plus, first.edge, second.edge, start)
        } else {
            (second.he_minus, second.edge, first.edge, second.vertex)
        };
        let join = Join {
            he,
            gone,
            kept,
            far,
            closed: false,
            planar: false,
            class: None,
            run_on: None,
        };
        (body, first.vertex, join)
    }

    /// The circle about `z` of `radius`, tilted by `tilt` about its point at
    /// angle zero, as the section of its sphere and its plane.
    fn ring(radius: f64, tilt: f64) -> ([Surface<f64>; 2], Curve3<f64>) {
        let o = Point3::origin();
        let n = Vec3::new(0.0, -tilt.sin(), tilt.cos());
        let frame = geom::Frame::new(o, n, Vec3::unit_x());
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, Tol::witness()),
        };
        (
            [sphere, Surface::Plane { frame }],
            Curve3::Circle(geom::Circle::new(frame, Size::fixture(radius))),
        )
    }

    /// The ellipse of semi-axes `a > b`, as the section of a cylinder of
    /// radius `b` and a plane.
    fn oval(a: f64, b: f64) -> ([Surface<f64>; 2], Curve3<f64>) {
        let o = Point3::origin();
        let major = Vec3::new(b / a, 0.0, (1.0 - (b / a).powi(2)).sqrt());
        let frame = geom::Frame::new(o, major.cross(Vec3::unit_y()), major);
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(b, Tol::witness()),
        };
        (
            [cylinder, Surface::Plane { frame }],
            Curve3::Ellipse(geom::Ellipse::new(
                frame,
                Size::fixture(a),
                Size::fixture(b),
            )),
        )
    }

    /// The spiric oval a plane `offset` off a torus's axis cuts.
    fn spiric(offset: f64) -> ([Surface<f64>; 2], Curve3<f64>) {
        let o = Point3::origin();
        let frame = geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x());
        let ring = geom::RingTorus::fixture(2.0, 0.5, Tol::witness());
        let carrier = Curve3::Spiric {
            frame,
            ring,
            offset,
        };
        let (p, d) = carrier.ders1(0.3);
        let normal = d.cross(carrier.eval(1.7) - p).normalize();
        (
            [
                Surface::Torus { frame, ring },
                Surface::Plane {
                    frame: geom::Frame::new(p, normal, UnitVec3::along(d).get()),
                },
            ],
            carrier,
        )
    }

    /// `leg`'s carrier with one stated value one ulp off, so nothing carries.
    fn twin((on, carrier): &([Surface<f64>; 2], Curve3<f64>)) -> ([Surface<f64>; 2], Curve3<f64>) {
        let up = |s: f64| Size::fixture(s.next_up());
        let twin = match carrier {
            Curve3::Circle(c) => Curve3::Circle(geom::Circle::new(c.frame(), up(c.radius()))),
            Curve3::Ellipse(e) => Curve3::Ellipse(geom::Ellipse::new(
                e.frame(),
                Size::fixture(geom::Conic::semi_axes(e).0),
                up(geom::Conic::semi_axes(e).1),
            )),
            Curve3::Spiric {
                frame,
                ring,
                offset,
            } => Curve3::Spiric {
                frame: *frame,
                ring: *ring,
                offset: offset.next_up(),
            },
            other => panic!("{:?}", other.kind()),
        };
        (on.clone(), twin)
    }

    fn leg((on, carrier): &([Surface<f64>; 2], Curve3<f64>), span: (f64, f64)) -> Leg {
        (on.clone(), carrier.clone(), span)
    }

    /// **The far parameter is the far point's own on the kept carrier**, up
    /// it and down it, over a short run and one most of a turn long, on a
    /// circle, an ellipse whose foot is searched and a spiric.
    #[test]
    fn the_far_parameter_is_read_on_every_kind_of_loop() {
        for (kind, on) in [
            ("circle", ring(1.5, 0.0)),
            ("ellipse", oval(3.0, 1.0)),
            ("spiric", spiric(0.75)),
        ] {
            let other = twin(&on);
            for (t0, tw, t1) in [(0.2, 0.9, 1.6), (0.2, 1.0, 5.9), (0.2, 5.0, 6.1)] {
                for back in [false, true] {
                    let (a, b) = if back { (&other, &on) } else { (&on, &other) };
                    let (body, w, join) = wire(&leg(a, (t0, tw)), &leg(b, (tw, t1)), back);
                    let spec = joined_spec(&body, w, &join, band())
                        .unwrap_or_else(|e| panic!("{kind} [{t0}, {tw}, {t1}] {back}: {e:?}"));
                    let off = (spec.param_start - t0).abs() + (spec.param_end - t1).abs();
                    assert!(off < 1e-9, "{kind} [{t0}, {tw}, {t1}] {back}: {off}");
                }
            }
        }
    }

    /// **A kept piece's shared row is placed over the joined span**: the
    /// circle a cylinder and a ball meet in, a row of both walls, cut where
    /// a piece stands a turn away in the walls' charts from the whole. Red
    /// where the kept piece's own row is stated.
    #[test]
    fn a_kept_pieces_row_is_placed_over_the_joined_span() {
        let tol = Tol::witness();
        let o = Point3::origin();
        let z = geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x());
        let walls = [
            Surface::Cylinder {
                frame: z,
                radius: geom::Radius::fixture(1.0, tol),
            },
            Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.75),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(1.25, tol),
            },
        ];
        let circle = Curve3::Circle(geom::Circle::new(z, Size::fixture(1.0)));
        let row = |body: &Body<f64>, pair: geom_brep::SurfacePair, span| {
            let [a, b] = pair.keys().map(|key| {
                let wall = body.get_surface(key).unwrap();
                let image = geom_brep::Pcurve::iso_column(0.0, (0.0, 1.0), (0.0, 1.0))
                    .placed_again(&circle, span, wall, band())
                    .unwrap();
                (key, image)
            });
            let row = geom_brep::SharedRow::new(pair, a, b).unwrap();
            geom_brep::CurveSelector::Structural(geom_brep::Structural::SharedRow(row))
        };
        for (t0, tw, t1, back) in [(1.2, 5.5, 6.5, true), (3.2, 4.4, 8.2, false)] {
            let leg = |span| (walls.clone(), circle.clone(), span);
            let (body, w, join) = wire_by(
                &leg((t0, tw)),
                &leg((tw, t1)),
                back,
                |body, pair, _, span| row(body, pair, span),
            );
            let kept = body.proven_edge(join.kept).certified().unwrap();
            let geom_brep::EdgeDescription::Intersection { pair, selector } = kept.description()
            else {
                panic!("a leg is an intersection")
            };
            let want = format!("{:?}", row(&body, *pair, (t0, t1)));
            assert_ne!(format!("{selector:?}"), want, "the piece is a turn away");
            let spec = joined_spec(&body, w, &join, band()).unwrap();
            let geom_brep::EdgeDescriptionSpec::Intersection { selector, .. } = spec.description
            else {
                panic!("a joined row stays one")
            };
            assert_eq!(format!("{selector:?}"), want, "[{t0}, {tw}, {t1}]");
        }
    }

    /// The unit circle of `ring(1.0, 0.0)` as one clamped span of degree 6
    /// over `[0, 1]`, opened at angle zero and closing there.
    fn clamped_ring() -> ([Surface<f64>; 2], Curve3<f64>) {
        let at = |x: f64, y: f64| Point3::new(-x, -y, 0.0);
        let knots = [vec![0.0; 7], vec![1.0; 7]].concat();
        let net = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 6).unwrap(),
            vec![
                at(-1.0, 0.0),
                at(-1.0, -2.0),
                at(1.0, -1.5),
                at(21.0 / 11.0, 0.0),
                at(1.0, 1.5),
                at(-1.0, 2.0),
                at(-1.0, 0.0),
            ],
            vec![
                1.0,
                2.0 / 3.0,
                16.0 / 15.0,
                1.1,
                16.0 / 15.0,
                2.0 / 3.0,
                1.0,
            ],
        )
        .unwrap();
        (ring(1.0, 0.0).0, Curve3::Nurbs(std::sync::Arc::new(net)))
    }

    /// **A clamped spline that closes has an end to run past all the same**:
    /// an edge on it beside an arc that runs on over its opening refuses
    /// typed, up it and down it, though every station of the arc lies on the
    /// spline; beside an arc that stops short of the opening it joins at the
    /// arc's own far point. Red where a station footed past the spline's
    /// other end is taken as run on to.
    #[test]
    fn a_clamped_loop_is_not_run_on_over_its_opening() {
        let (net, circle) = (clamped_ring(), ring(1.0, 0.0));
        let angle = |s: f64| {
            let p = net.1.eval(s);
            p.y.atan2(p.x).rem_euclid(TAU)
        };
        for over in [false, true] {
            // Kept over `[0.4, 0.8]`, and run on up or down it.
            let (up, down) = if over {
                (TAU + 0.4, -0.4)
            } else {
                (angle(0.95), angle(0.05))
            };
            for back in [false, true] {
                let kept = leg(&net, (0.4, 0.8));
                let (body, w, join) = if back {
                    wire(&leg(&circle, (down, angle(0.4))), &kept, true)
                } else {
                    wire(&kept, &leg(&circle, (angle(0.8), up)), false)
                };
                let got = joined_spec(&body, w, &join, band());
                if over {
                    assert!(
                        matches!(
                            got,
                            Err(super::JoinFault::CarrierUnsupported {
                                carrier: geom::CurveKind::Nurbs,
                                closed: false,
                                ..
                            })
                        ),
                        "{back}: {got:?}"
                    );
                    continue;
                }
                let spec = got.unwrap_or_else(|e| panic!("{back}: {e:?}"));
                let want = if back { (0.05, 0.8) } else { (0.4, 0.95) };
                let off = (spec.param_start - want.0).abs() + (spec.param_end - want.1).abs();
                assert!(off < 1e-9, "{back}: {off}");
            }
        }
    }

    /// Two edges one carrier through `w` are read so, the far parameter the
    /// far point's, and two that overlap are not.
    #[test]
    fn one_carrier_reads_past_the_vertex_on_every_kind_of_loop() {
        for (kind, on) in [
            ("circle", ring(1.5, 0.0)),
            ("ellipse", oval(3.0, 1.0)),
            ("spiric", spiric(0.75)),
        ] {
            let other = twin(&on);
            for back in [false, true] {
                let (a, b) = if back { (&other, &on) } else { (&on, &other) };
                let (body, w, join) = wire(&leg(a, (0.2, 0.9)), &leg(b, (0.9, 1.6)), back);
                let piece = |e| Piece::of(&body, e, w).unwrap();
                let read = one_carrier(&piece(join.kept), &piece(join.gone), band());
                let want = if back { 0.2 } else { 1.6 };
                assert!(
                    matches!(read, Ok(OneCarrier::On { far, .. }) if (far - want).abs() < 1e-9),
                    "{kind}, {back}: {read:?}"
                );
            }
        }
    }

    /// **Short of a turn by an arc in metres**: on a circle a kilometre
    /// in radius the same angle is a long arc and on a small one a point.
    #[test]
    fn short_of_a_turn_is_an_arc_in_metres() {
        let far = |radius: f64, arc: f64| {
            let on = ring(radius, 0.0);
            let t1 = TAU - arc / radius;
            let (body, w, join) = wire(&leg(&on, (0.0, 3.0)), &leg(&twin(&on), (3.0, t1)), false);
            joined_spec(&body, w, &join, band()).map(|spec| spec.param_end - t1)
        };
        let zero = band().zero();
        // Five thousand zeros of arc short, five of a radian.
        let long = far(1000.0, 5e3 * zero);
        assert!(matches!(long, Ok(off) if off.abs() < 1e-10), "{long:?}");
        // Five zeros short of a millimetre's loop is in the band.
        let short = far(1e-3, 5.0 * zero);
        assert!(short.is_err(), "{short:?}");
    }

    /// **An arc the certificate reads forward and short of a turn is short of
    /// one here**: a thin ellipse run on to a hundred zeros short of
    /// a turn at its minor vertex, where it runs at its greatest speed. One
    /// edge over the whole interval certifies, so the joined one would. Red
    /// where the arc left is metered at the least speed of the whole ellipse.
    #[test]
    fn a_far_parameter_short_at_the_fast_vertex_is_short() {
        let on = oval(1.0, 0.01);
        let t0 = core::f64::consts::FRAC_PI_2;
        let t1 = t0 + TAU - 100.0 * band().zero();
        // Certified as one edge, which `wire` unwraps.
        let _whole = wire(&leg(&on, (t0, t1)), &leg(&on, (t1, t1 + 1.0)), false);
        let (body, w, join) = wire(&leg(&on, (t0, 4.0)), &leg(&twin(&on), (4.0, t1)), false);
        let got = joined_spec(&body, w, &join, band()).map(|spec| spec.param_end - t1);
        assert!(matches!(got, Ok(off) if off.abs() < 1e-12), "{got:?}");
    }
}
