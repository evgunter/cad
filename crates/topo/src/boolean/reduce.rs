//! The reduction sweep (ch. 15 §15.5, Programs 15.2–15.4 re-derived):
//! all-pairs edge×face in BOTH directions, realizing the eight-step
//! specification in one sweep with `contfp`/`contfv` typed case codes.
//!
//! - **Candidate generation through the `bvh` tree** (M5 PR 8, C10 —
//!   the documented quadratic of M3, retired): each edge fragment
//!   queries the per-direction face tree ([`crate::boxes`], padded
//!   vertex-extent boxes) instead of scanning every face. THE TREE
//!   PRUNES, PREDICATES DECIDE: candidates arrive in ascending face
//!   arena order (a subsequence of the brute-force scan), the exact
//!   per-pair classification below is untouched, and the conservative
//!   pad guarantees every pair the exact predicates would accept
//!   survives — so results are bit-identical to the brute-force sweep
//!   by construction, and the idealized/realized differential suite
//!   (PERF-PLAN §4.4; `tests/m5_pr8_bvh_diff.rs`, the corpus suite in
//!   editor-core) pins it: realized candidates ⊇ idealized accepted
//!   pairs, final results bit-equal, planted degradation caught. The
//!   brute-force scan survives as [`SweepStrategy::Idealized`] — the
//!   ten-line definition of the candidate set. One documented
//!   divergence, error channel only: a pair whose boxes are disjoint
//!   can still ESCALATE the brute path's `VertexFaceRead::Plane` when
//!   an edge grazes a face's *infinite* plane far from the face
//!   itself; the realized path never examines it. Pruning can drop
//!   only such spurious escalations, never an accepted event — the
//!   value channel is pinned bit-equal. In the full boolean the
//!   disjoint-operands containment witness passes over a point that
//!   reads in-band against the same plane (`super::shell_witness`), so
//!   the realized path answers wherever another witness of the shell
//!   decides, and refuses where none does; the suite's grazing fixture
//!   pins one that answers.
//! - **Worklist, not recursion** (Problem 15.3 / F12): a proper
//!   crossing splits the edge through the certified `split_edge` lane
//!   and pushes BOTH children back with the *next* face index (a line
//!   crosses a plane at most once, so the split face is done with both
//!   children); each split strictly shortens spans — termination is
//!   structural.
//! - **A coplanar edge-face pair is read at the edge's ends** (a line
//!   with both endpoints ON the face plane, or a conic or a spline
//!   lying in it):
//!   every relevant crossing inside the face is caught when the edge is
//!   swept against the face's noncoplanar NEIGHBOR faces, where the
//!   crossing point lands ON the shared boundary edge (the `OnEdge`
//!   case — tested by the coplanar-overlap acceptance fixture). Each
//!   piece of such a line the face holds is recorded once both
//!   directions have split it ([`settle_in_face`]); a conic or a
//!   spline is not.
//! - **Edge-on-edge crossings** are discovered as edge-face events
//!   landing ON an edge of the face: BOTH edges are split at the
//!   (bitwise-shared) intersection point — the minted vertices are a
//!   v-v contact record by construction.
//! - Sweep order (D9): direction A→B fully, then B→A; edges in arena
//!   order, faces in arena snapshot order, worklist FIFO. Then the
//!   settle stage ([`settle_deferred`]): the covered touches a direction
//!   deferred are read again on the fragments both directions left,
//!   in deferral order; then the pieces of every line lying in a face
//!   are recorded ([`settle_in_face`]). [`sweep_and_settle`] runs
//!   all four.
//!
//! The module also hosts the two **pre-sweep gates**, which refuse an
//! operand pair before any edge is split: the operand gate
//! ([`gate_operand_pairs`]: a kind with no wired arm may not enter an
//! undeclared pair), and the
//! maximal-faces gate ([`gate_maximal_faces`]: no operand carries a
//! pair the merge would glue; the raw-body instruments' gate, since
//! the public doors take finished operands).

use geom_core::decision::Escalation;
use geom_core::k_stats::{
    Answered, AttemptEnd, CandidateRead, Ended, SearchSite, mark_search, screen_candidate,
    try_candidate,
};
use geom_core::{Band, Bounds, Decide, Margin, MarginDiag, Point3, Sign, Vec3};

use super::refusal_routes::AskedReading;
use super::{BooleanDecision, Coincide, DeclarationRead};
use super::{BooleanError, EfContact, Operand, ReductionContacts, VfContact, VvContact};
use crate::body::Body;
use crate::boxes;
use crate::coincidence::{Cited, Cites, index};
use crate::contain::{ContainError, CurvedPlacement, FaceContainment, contfp_decided};
use crate::entity::{EdgeKey, FaceKey, VertexKey};
use crate::offset_nappe::NappeRefusal;
use crate::pieced_arc::OnEdgeAt;
use crate::sector_shape::SlitTips;
use crate::separating::{Item, PairHolds};
use crate::spline_region::ChartSide;
use crate::sweep_trace::SweepPairs;
use crate::tangent_line::{LocusMeetings, LocusPoints, span_on_locus, window};
use crate::validate::decide;
use crate::vertex_section::{Offset, SectionPlane, VertexRefusal};
use geom_brep::PlaneDesc;
use geom_brep::sector_shape::{SectorShape, sector_shape};
use geom_core::Tol;

geom_core::decisions! {
    /// Whether a face holds a piece of an edge lying in it, the one
    /// question that [`piece_held`] asks. No map to a question: where
    /// neither reading answers, the midpoint's own refusal is raised.
    pub enum PieceHeldRead {
        /// The face holds the piece, asked of the corners the piece leaves
        /// and then of its midpoint.
        Held,
    }
}

geom_core::decisions! {
    /// How two sheets that touch along an edge part.
    pub enum TouchSheetsRead {
        /// Two touching sheets part.
        Part,
        /// That parting's two readings disagree.
        Straddle,
    }
}

impl super::refusal_routes::CoincidenceQuestion for TouchSheetsRead {
    fn coincidence(self) -> Coincide {
        match self {
            Self::Part | Self::Straddle => Coincide::Sectors,
        }
    }
}

geom_core::decisions! {
    /// Where an edge leaving a declared junction's rim stands against it.
    pub enum JunctionRead {
        /// Which side of the junction an edge leaves to.
        Side,
    }
}

/// Where on the rim the touch runs: the same question as whether the end is
/// on the rim at all.
impl super::refusal_routes::OneQuestion for crate::rim_wedge::TouchExtentRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::AtStop | Self::InExtent => BooleanDecision::JunctionEndOnRim,
        }
    }
}

impl super::refusal_routes::OneQuestion for JunctionRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::Side => BooleanDecision::JunctionEndSide,
        }
    }
}

geom_core::decisions! {
    /// Where a crossing of a double cone stands against the face's own
    /// nappe. No map to a question: an undecided one is the pair's root
    /// decision, which rests on whether the crossing edge is curved
    /// ([`span_verdict`]).
    pub enum ConeNappeRead {
        /// A crossing is on the cone's own nappe.
        Own,
    }
}

geom_core::decisions! {
    /// Readings of the vertex and edge sweep that no refusal is raised
    /// on: an undecided one refuses as a gap of its own, or claims less.
    /// No map to a question.
    pub enum ReduceUnraisedRead {
        /// A germ in a face's plane is inside the corner.
        InPlaneCornerSide,
        /// A spline sheet's point is off the carrier.
        SplineSheetOffCarrier,
        /// A short piece's midpoint is at its end: undecided, the piece
        /// is read where it leaves a corner.
        PieceMidpointAtEnd,
        /// A boundary edge meets the junction at its end.
        JunctionBoundaryAtEnd,
        /// A boundary edge is split by the junction.
        JunctionBoundarySplit,
        /// A boundary edge is clear of the junction.
        JunctionBoundaryClear,
        /// A face's corner is at the junction.
        JunctionCornerVertex,
        /// A direction is inside the corner at the junction.
        JunctionCorner,
        /// The corner at the junction is straight.
        JunctionCornerStraight,
        /// An edge reaches past the junction.
        JunctionReach,
        /// A rim reaches past the junction.
        JunctionRimReach,
        /// Two windows at the junction stand apart.
        JunctionWindowsApart,
        /// A touch lies in a stretch of an edge near a face.
        TouchInStretch,
        /// A stretch of an edge near a face holds an end of the edge.
        StretchToEnd,
        /// An edge on a torus runs round its tube, across the circle about
        /// its axis that the face is touched along.
        RoundTheTube,
    }
}

geom_core::decisions! {
    /// Which side of a face's carrier a vertex is on, of the other solid
    /// or, at a pierce, of the face's own:
    /// one margin under three readings, since what the site does with a
    /// verdict, and so what an undecided one asks, differs between them.
    pub enum VertexFaceRead {
        /// A vertex is on a planar face's plane.
        Plane,
        /// A vertex is on a curved face's carrier.
        Curved,
        /// An end of an arc or a spline span that a declared contact
        /// covers is on a curved face's carrier. A covered line's ends
        /// read as `Curved`, ahead of the rungs a declaration reaches.
        Covered,
    }
}

impl VertexFaceRead {
    /// The coincidence an undecided reading is raised under.
    #[must_use]
    pub const fn question(self) -> Coincide {
        match self {
            Self::Plane => Coincide::VertexOnFace,
            Self::Curved => Coincide::VertexOnCurvedFace,
            Self::Covered => Coincide::VertexOnCoveredFace,
        }
    }
}

impl super::refusal_routes::CoincidenceQuestion for VertexFaceRead {
    fn coincidence(self) -> Coincide {
        self.question()
    }
}

/// Which candidate-generation path the reduction sweep runs — the
/// idealized/realized pair of PERF-PLAN §4.4 (the pattern is only
/// permitted WITH its differential suite; see the module docs).
/// Production entries always run [`SweepStrategy::Realized`]; the
/// idealized path is the executable definition of the candidate set,
/// kept alive for the suite's pins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SweepStrategy {
    /// BVH-pruned candidate generation (the production path).
    Realized,
    /// Brute-force all-pairs (the reference definition).
    ///
    /// `sweep-testing` feature only. The idealized half of a §4.4 pair
    /// is reference surface, exactly like [`PlantedDegradation`] and
    /// [`super::sweep_traces`] — it exists so the differential suite
    /// can execute the definition, not so a production caller can
    /// choose O(n²) candidate generation. Gating the variant is what
    /// makes "production entries always run [`SweepStrategy::Realized`]"
    /// a fact the compiler enforces rather than a convention; with the
    /// feature off the brute-force scan is not merely unreachable, it
    /// is not built (see `sweep_direction`).
    #[cfg(feature = "sweep-testing")]
    Idealized,
}

/// The suite's failure-injection seam (pin iii — "the suite must be
/// able to fail"): shrink ONE face's box to the poison-free EMPTY box
/// before building the tree, so candidate generation loses whatever
/// events that face carries and the superset pin must catch it.
/// `sweep-testing` feature only — no production consumer can name a
/// failure injector (M5 PR 8 fix pass, item 2).
#[cfg(feature = "sweep-testing")]
#[derive(Debug, Clone, Copy)]
pub struct PlantedDegradation {
    /// The face whose box is planted empty.
    pub face: FaceKey,
}

/// How one direction of the sweep generates its candidates: the face
/// boxes it starts at, and the suite's two failure injectors. Production
/// passes [`SweepKnobs::over`], which sets the boxes alone; the public
/// doors that can set the injectors are `sweep-testing`-gated.
#[derive(Debug, Default, Clone, Copy)]
pub(super) struct SweepKnobs<'b> {
    /// Pin (iii): plant this face's box empty.
    pub(super) plant: Option<FaceKey>,
    /// Pin 1(b): override [`boxes::sweep_pad`] (a DELIBERATELY
    /// breakable knob — the suite proves a too-small pad is caught).
    pub(super) pad_override: Option<f64>,
    /// The boxes of the direction's face operand, read on the operand at
    /// rest ([`crate::face_boxes::Indexed::boxes`]); `None` boxes the
    /// faces here. The reduction splits edges before and during the
    /// sweep, and a split puts its vertex on the edge to within the
    /// band's zero, so each face stays in its box, whose pad is wider.
    pub(super) boxes: Option<&'b crate::face_boxes::FaceBoxes>,
}

impl<'b> SweepKnobs<'b> {
    /// The production knobs of a direction over `operand`'s faces, which
    /// reads the operand's own boxes; the idealized scan reads none.
    pub(super) fn over<T: geom_brep::ScalarLanes>(
        operand: &'b crate::face_boxes::Indexed<'_, T>,
        strategy: SweepStrategy,
    ) -> Self {
        Self {
            boxes: match strategy {
                SweepStrategy::Realized => Some(operand.boxes().faces()),
                #[cfg(feature = "sweep-testing")]
                SweepStrategy::Idealized => None,
            },
            ..Self::default()
        }
    }
}

/// The (deduplicating, order-preserving) contact accumulator.
#[derive(Default)]
pub(super) struct ContactAcc {
    records: ReductionContacts,
    /// Every edge split the sweep made, in split order.
    pub(super) splits: super::Mints,
    /// Every decision a push made, in decision order: the rows the
    /// records cite ([`Backing::Decided`](crate::Backing::Decided) names an index here until
    /// the result's carry renumbers it).
    pending: Vec<PendingRow>,
    /// Each row the sweep recorded, by its pair, with its index in
    /// `records`.
    seen: std::collections::BTreeMap<[(Operand, super::Cell); 2], usize>,
    /// Every line edge the sweep read by its ends on a face's carrier,
    /// whose pieces the face holds are recorded once both directions
    /// have split it ([`settle_in_face`]).
    in_face: Vec<InFace>,
    /// The bisector plane each vertex the sweep placed on an equal
    /// cylinder pair's partner wall lies on ([`factored_crossing`]), by
    /// its operand and its index in `node::bisectors`' order: the pierce
    /// reads that wall through it.
    pub(super) planes: std::collections::BTreeMap<(Operand, VertexKey), usize>,
    /// What the planar lane decided of each line edge against a planar
    /// face it ends on, crosses or lies in ([`LineSides`]).
    line_sides: LineSides,
    /// The chart point each vertex the sweep placed inside a spline face
    /// was placed at, on the face's own sheet, by the vertex's operand and
    /// the face: the pierce reads the face's normal there
    /// ([`crate::face_normal::spline_outward_normal_at`]). The first
    /// placement of a pair is kept.
    pub(super) charts: std::collections::BTreeMap<(Operand, VertexKey, FaceKey), (f64, f64)>,
    /// The node of an equal cylinder pair's section each vertex the sweep
    /// recorded at one stands at ([`super::node::NodeTag`]): the node
    /// pass claims those vertices.
    nodes: NodeTags,
}

/// A crossing's node, as the sweep tags it: on the wall face of the edge
/// it read first, and on the edge's other face where that is a face of
/// the same wall.
pub(super) type NodeTagged = (super::node::NodeTag, Option<super::node::NodeTag>);

/// Each vertex the sweep recorded at a node, with its nodes
/// ([`ContactAcc::tag`]).
pub(super) type NodeTags = std::collections::BTreeMap<
    (Operand, VertexKey),
    std::collections::BTreeSet<super::node::NodeTag>,
>;

/// **What the planar lane decided of a line edge against a planar
/// face**, from the line's ends' sides ([`vertex_face_side`]), by the
/// line's operand and the edge it read: the side of the face's plane the
/// line leaves a vertex on the plane toward, by the vertex and whether it
/// leaves along its carrier's parameter (its `he_plus`'s way), the plane's
/// outward side `Positive`; and the lines lying in the plane. A piece a
/// later split cuts from an edge lies where the edge does, and leaves a
/// vertex of the edge's the way the edge does, so it is read through its
/// parent ([`Self::of`]). The node pass reads a seam's side of the
/// partner's cap here ([`super::vtxfac::mint_node`]).
///
/// **It holds a line only of a face that holds a vertex of it**, one the
/// sweep recorded there. A pair that is clear leaves nothing here, so no
/// reader takes what its decisions, off the record, had said.
#[derive(Default)]
pub(super) struct LineSides {
    leaving: std::collections::BTreeMap<(Operand, EdgeKey, VertexKey, FaceKey, bool), Sign>,
    lying: std::collections::BTreeSet<(Operand, EdgeKey, FaceKey)>,
}

impl LineSides {
    /// The side of `face`'s plane the line edge `edge` of `operand` leaves
    /// `vertex` toward, along its carrier (`forward`) or against it, read
    /// on it or the edge it was split from: `Zero` where it lies in the
    /// plane, `None` where the sweep read none.
    pub(super) fn of(
        &self,
        mints: &super::Mints,
        (operand, edge): (Operand, EdgeKey),
        (vertex, forward): (VertexKey, bool),
        face: FaceKey,
    ) -> Option<Sign> {
        let mut at = Some(edge);
        while let Some(e) = at {
            if self.lying.contains(&(operand, e, face)) {
                return Some(Sign::Zero);
            }
            if let Some(&side) = self.leaving.get(&(operand, e, vertex, face, forward)) {
                return Some(side);
            }
            at = mints.parent(operand, e);
        }
        None
    }
}

/// **A vertex identity the reduction decided**: one with a margin is a
/// coincidence, whether or not a surviving record cites it, published
/// as a row ([`super::ops::carry`]); a landing
/// no margin decided only placed topology (D1). The result's carry
/// emits each coincidence as a [`crate::Coincidence`]
/// ([`super::ops::carry`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::boolean) struct PendingRow {
    /// The two cells, each in its operand clone's keys: a vertex the
    /// reduction minted is still a vertex here, and the carry reads it
    /// back to the input cell it was minted in ([`super::Mints`]). A
    /// ring tie's pierced face, which its row also names, is kept beside
    /// the row (`ops::Ledger`).
    pub(in crate::boolean) cells: [(Operand, super::Cell); 2],
    /// What was decided between them.
    pub(in crate::boolean) relation: crate::Relation,
    /// The margin decided Zero, or `None` for a landing no margin put
    /// on the other cell, which backs no touch: a transverse pierce
    /// strictly inside a face. A corner that the glue's record puts on the
    /// other cell quotes its own offset there ([`OnFace::Glue`]).
    pub(in crate::boolean) margin: Option<MarginDiag>,
    /// What put the first cell's vertex, minted by a split, strictly
    /// inside the second cell, a face; `None` for every other row.
    pub(in crate::boolean) minted: Option<MintedBy>,
    /// Where it was decided.
    pub(in crate::boolean) site: crate::DecisionSite,
}

/// **How an edge meets a face strictly inside it**, where the sweep splits
/// the edge: what the split's vertex is minted by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::boolean) enum MintedBy {
    /// The edge passes through the face. The crossing puts the new vertex on
    /// the face, so no margin decides it there, then or later ([`pend`]).
    Crossing,
    /// The edge touches the face and leaves on the side it came from: a
    /// coincidence. The split has no margin for it. The edge's pieces do,
    /// each reading its end against the face, and [`ContactAcc::finish`]
    /// asks that one did.
    Touch,
}

impl PendingRow {
    /// The first cell on the second, decided by `margin`.
    pub(in crate::boolean) fn on(
        first: (Operand, super::Cell),
        second: (Operand, super::Cell),
        margin: Option<MarginDiag>,
    ) -> Self {
        Self {
            cells: [first, second],
            relation: crate::Relation::OnCarrier,
            margin,
            minted: None,
            site: crate::DecisionSite::VertexFusion,
        }
    }

    /// Face `a` of A tangent to face `b` of B, decided by `margin`
    /// (the glue door's tangency, [`super::tangent_row`]'s decision).
    pub(in crate::boolean) fn tangent(a: FaceKey, b: FaceKey, margin: MarginDiag) -> Self {
        Self {
            cells: [
                (Operand::A, super::Cell::Face(a)),
                (Operand::B, super::Cell::Face(b)),
            ],
            relation: crate::Relation::SurfaceTangent,
            margin: Some(margin),
            minted: None,
            site: crate::DecisionSite::VertexFusion,
        }
    }
}

impl ContactAcc {
    /// The citation of `row`: the row already pending for the same
    /// question, or `row` as the next.
    fn decide(&mut self, row: PendingRow) -> Cites {
        Cites::decided(index(pend(&mut self.pending, row)))
    }
    pub(super) fn vv(&mut self, c: VvContact, row: PendingRow) {
        let cites = self.decide(row);
        self.record(c.cells(), cites);
    }
    pub(super) fn vf(&mut self, piercing: Operand, c: VfContact, row: PendingRow) {
        let cites = self.decide(row);
        self.record(c.cells(piercing), cites);
    }
    /// Records `c`, a piece of an edge of `x_is` lying in a face of the
    /// other operand, citing `cites`.
    fn ef(&mut self, x_is: Operand, c: EfContact, cites: Cites) {
        self.record(c.cells(x_is), cites);
    }
    /// Records `pair`, citing `cites`: or, where it is recorded already,
    /// adds `cites` to the record there.
    fn record(&mut self, pair: [(Operand, super::Cell); 2], cites: Cites) {
        match self.seen.get(&pair) {
            Some(&i) => {
                let at = self.records.cites_at_mut(i);
                *at = at.union(&cites);
            }
            None => {
                self.seen.insert(pair, self.records.len());
                self.records.push(Cited::new(pair, cites));
            }
        }
    }
    /// Whether `vertex` of `x_is` is recorded strictly inside `face` of
    /// the other operand.
    fn rests_in(&self, x_is: Operand, vertex: VertexKey, face: FaceKey) -> bool {
        self.seen
            .contains_key(&VfContact { vertex, face }.cells(x_is))
    }
    /// The citations of the record placing `vertex` of `x_is` on `face`
    /// of the other operand: strictly inside it, or a tie with one of
    /// `bounding`, the vertices bounding `face` ([`face_vertices`]).
    /// `None` where neither record exists. Two ties with vertices of
    /// `bounding` would put two of the face's own vertices at one point,
    /// which no valid face has, so a second fails loud rather than
    /// letting either citation stand for the placement.
    fn placed_on(
        &self,
        x_is: Operand,
        vertex: VertexKey,
        face: FaceKey,
        bounding: &std::collections::BTreeSet<VertexKey>,
    ) -> Result<Option<&Cites>, BooleanError> {
        if let Some(&i) = self.seen.get(&VfContact { vertex, face }.cells(x_is)) {
            return Ok(Some(self.records.cites_at(i)));
        }
        let mut ties = self.ties(x_is, vertex, bounding);
        let tie = ties.next();
        if ties.next().is_some() {
            return Err(BooleanError::ClassificationInvariant {
                what: "a vertex is tied to two vertices bounding one face",
            });
        }
        Ok(tie.map(|c| c.cites))
    }
    /// The vertex-vertex records tying `vertex` of `x_is` to one of
    /// `bounding`, a face's vertices.
    fn ties<'s, 'b>(
        &'s self,
        x_is: Operand,
        vertex: VertexKey,
        bounding: &'b std::collections::BTreeSet<VertexKey>,
    ) -> impl Iterator<Item = super::KindRow<'s, VvContact>> + use<'s, 'b> {
        self.records.vv().filter(move |c| match x_is {
            Operand::A => c.a == vertex && bounding.contains(&c.b),
            Operand::B => c.b == vertex && bounding.contains(&c.a),
        })
    }
    /// Records the chart point `uv` of `face` that `vertex` of `x_is`
    /// was placed inside the face at ([`Self::charts`]).
    pub(super) fn chart_point(
        &mut self,
        x_is: Operand,
        vertex: VertexKey,
        face: FaceKey,
        uv: (f64, f64),
    ) {
        self.charts.entry((x_is, vertex, face)).or_insert(uv);
    }

    /// The chart points the sweep recorded ([`Self::charts`]), taken out.
    pub(super) fn take_charts(
        &mut self,
    ) -> std::collections::BTreeMap<(Operand, VertexKey, FaceKey), (f64, f64)> {
        core::mem::take(&mut self.charts)
    }

    /// Tags `vertex` of `operand`, and the other operand's `partner` a
    /// contact the sweep recorded pairs it with, at the node `tags` name:
    /// one tag for each wall face of the edge the sweep read there.
    pub(super) fn tag(
        &mut self,
        operand: Operand,
        vertex: VertexKey,
        partner: Option<VertexKey>,
        (tag, other): NodeTagged,
    ) {
        let sites = [
            Some((operand, vertex)),
            partner.map(|p| (operand.other(), p)),
        ];
        for site in sites.into_iter().flatten() {
            let at = self.nodes.entry(site).or_default();
            at.insert(tag);
            at.extend(other);
        }
    }

    /// The node tags the sweep recorded ([`Self::tag`]), taken out.
    pub(super) fn take_nodes(&mut self) -> NodeTags {
        core::mem::take(&mut self.nodes)
    }

    /// Records that the line edge `edge` of `x_is`, leaving `vertex`
    /// along its carrier (`forward`) or against it, lies on `side` of
    /// `face`'s plane ([`LineSides`]); `Zero` records nothing.
    fn line_side(
        &mut self,
        (x_is, edge): (Operand, EdgeKey),
        (vertex, forward): (VertexKey, bool),
        face: FaceKey,
        side: Sign,
    ) {
        if side != Sign::Zero {
            self.line_sides
                .leaving
                .insert((x_is, edge, vertex, face, forward), side);
        }
    }

    /// Records that the line edge `edge` of `x_is` lies in `face`'s plane
    /// ([`LineSides`]).
    fn line_lying(&mut self, (x_is, edge): (Operand, EdgeKey), face: FaceKey) {
        self.line_sides.lying.insert((x_is, edge, face));
    }

    /// The lines' sides the sweep recorded ([`Self::line_side`]), taken
    /// out.
    pub(super) fn take_line_sides(&mut self) -> LineSides {
        core::mem::take(&mut self.line_sides)
    }

    /// The bisector planes the sweep recorded ([`Self::planes`]), taken out.
    pub(super) fn take_planes(
        &mut self,
    ) -> std::collections::BTreeMap<(Operand, VertexKey), usize> {
        core::mem::take(&mut self.planes)
    }

    /// The records, each citing rows of the decisions alongside them.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] where no piece of an edge
    /// read a touch the edge was split at ([`MintedBy::Touch`]): its row
    /// would have no margin, and the coincidence would go unsaid.
    pub(super) fn finish(self) -> Result<(ReductionContacts, Vec<PendingRow>), BooleanError> {
        let unread = |row: &PendingRow| row.minted == Some(MintedBy::Touch) && row.margin.is_none();
        if self.pending.iter().any(unread) {
            return Err(BooleanError::ClassificationInvariant {
                what: "an edge was split where it touches a face, and no piece of it was read \
                       against that face",
            });
        }
        Ok((self.records, self.pending))
    }
}

/// The index of `row` in `pending`: the row already there that asks the
/// same question of the same two cells (the sweep reaches one vertex
/// from every edge and face it bounds, and each reach decides the same
/// margin), else `row`, pushed. A row with a margin replaces one
/// without, so a question one reach decided and another only placed is
/// the decided one. **But a vertex the face's own crossing minted takes no
/// margin there** ([`MintedBy::Crossing`]): the pieces of an edge that can
/// meet the face twice are read against it again, and what that reading of
/// their shared end measures is the split's rounding, which is no
/// coincidence. Every lane that reads a vertex against a face records it
/// here, so none has to know which of its ends a crossing minted.
pub(super) fn pend(pending: &mut Vec<PendingRow>, row: PendingRow) -> usize {
    let same = |p: &PendingRow| {
        p.relation == row.relation
            && (p.cells == row.cells || p.cells == [row.cells[1], row.cells[0]])
    };
    match pending.iter().position(same) {
        Some(k) => {
            let kept = &mut pending[k];
            if kept.margin.is_none() && kept.minted != Some(MintedBy::Crossing) {
                kept.margin = row.margin;
            }
            k
        }
        None => {
            pending.push(row);
            pending.len() - 1
        }
    }
}

/// **The face kinds with at least one wired boolean arm** — `Plane`,
/// `Cylinder` (the PR 5 conic arms), `Sphere` (the PR 7
/// cylinder×sphere SSI arm, structurally routed), `Torus` (the
/// crossing layer's torus arms: the circle rung's enclosure and its
/// carrier-identity rung, the certified line×torus quartic, the chart
/// containment, and the sector and pierce normals) and `Nurbs` (the
/// plane×NURBS arm, routed structurally so PR 7b's flag flip alone
/// makes it live) and `Cone` (the certified line × cone quadratic and
/// circle × cone roots, the apex-closed containment, the section
/// certificate's cone rows, the sector and pierce normals, and the
/// plane × cone section value the join carries) and `Spheroid` (the
/// plane × spheroid section, the certified line × spheroid roots, the
/// containment and the ray, and the sector normal). Pair-level refusals fire at the
/// sites that EXERCISE an arm (the sweep's crossing lanes, the join's
/// section table), citing the C5 routing: a cone against a conic the
/// inventory excludes, or a partner with no frame, refuses there.
///
/// **ONE roster for every op.** A kind is on it when every door its
/// faces can reach under every op is certified or typed; the doors are
/// op-dependent, but the kind's arms are not. ∖ and ∩ classify the
/// operands as given: the op enters through the op tables (an
/// on-sector's Eq. 15.3 lump, [`super::tables::eq15_3_lump`]; the
/// surviving copy of a coincident pair, [`super::tables::surviving_copy`]).
/// ∖ reverts the kept subtrahend pieces only after classification
/// (`finish`'s Eq. 15.1 `(B in A)⁻¹`, the operand-B fallback, the void
/// door's cavity), so a reverted face reaches only what runs after
/// classification: the graft, the result's seam readings (sign-free)
/// and the at-rest gate. What reads a reverted spline face's signed
/// normal (the pierce and sector normals, the slit pass's floor) does
/// so through its `sense` bit, the next time the result is an operand.
/// So a placement can stop
/// at another door under ∖ or ∩ than under ∪, and every op ends in a
/// typed refusal or a certified body; a second list for ∖ and ∩ would
/// gate nothing a door does not.
///
/// **An `Approx` face is admitted by the pair, not by its kind.** It is
/// met through its fit, as every reader meets it (C5), and what the
/// Boolean's arms read of a fit is its own certificate's to bound. A
/// screw's wall is the one that has arms, and they serve the partners that
/// its turns do not matter to ([`geom_brep::screw_stand`]): the gate asks
/// that of each pair ([`first_unsupported_pair`]). Any other
/// approximating surface (an offset's wall) has none, and the refusal that
/// it earns is pair-scoped like every other kind's.
///
/// **An elliptic cylinder is armed against a plane, a cylinder of either
/// kind, a cone, a sphere and a torus.** Those sections are section values, and a straight edge
/// meets the wall by certified roots. Its section with any other
/// curved surface
/// (`work/lathe/an-elliptic-cylinder-has-no-section-with-a-curved-surface.md`)
/// is not built, so that pair refuses here and no later door is asked of
/// it.
///
/// The answer is the pair's, whichever kind is named first. Which of the two
/// wants the arm, and is named by the refusal, is [`wants_an_arm`]'s.
pub(super) fn boolean_arm_exists(a: geom::SurfaceKind, b: geom::SurfaceKind) -> bool {
    !wants_an_arm(a, b) && !wants_an_arm(b, a)
}

/// **Whether `kind` is what leaves its pair with `other` without an arm**: the
/// operand gate's scan reads both operands' faces and refuses from this one.
pub(super) fn wants_an_arm(kind: geom::SurfaceKind, other: geom::SurfaceKind) -> bool {
    use geom::SurfaceKind as K;
    match kind {
        K::Plane | K::Cylinder | K::Sphere | K::Spheroid | K::Torus | K::Cone | K::Nurbs => false,
        K::EllipticCylinder => !matches!(
            other,
            K::Plane | K::Cylinder | K::EllipticCylinder | K::Cone | K::Sphere | K::Torus
        ),
        K::Spindle | K::Approx => true,
    }
}

/// One unsupported-kind face and the face of the other operand whose
/// box it may meet — [`first_unsupported_pair`]'s finding, and the
/// payload of the refusals built from it.
pub(super) struct UnsupportedPair {
    /// The operand carrying the unsupported-kind face.
    pub operand: Operand,
    /// That face.
    pub face: FaceKey,
    /// Its kind — the half of the germ pair with no arm.
    pub kind: geom::SurfaceKind,
    /// The other operand's face whose box overlaps it.
    pub other_face: FaceKey,
    /// That face's kind — the other half of the germ pair.
    pub other_kind: geom::SurfaceKind,
    /// What the gate has against them.
    pub why: PairGap,
}

/// What the operand gate has against a pair of faces.
pub(super) enum PairGap {
    /// No arm reads the first face's kind.
    Kind,
    /// The first is a screw's wall, and the second meets it in a way that
    /// no arm reads, or is not told to keep off it
    /// ([`geom_brep::screw_stand::ScrewStand`]).
    Screw(super::ScrewMeets),
    /// Whether it does is in band.
    ScrewUndecided(geom_core::Indeterminate),
}

/// **The pair-scoped operand scan: the first face whose KIND has no
/// wired arm AND whose box may meet the other operand.**
///
/// A face kind is a property of a face, but an OPERATION is a
/// property of a pair, so a kind can only disqualify an operation
/// through a pair it could enter. Boxes decide that, at box-level
/// conservatism:
///
/// - **Non-overlap is a certificate.** Every box here is a superset
///   of its face's locus (`boxes` module contract), so two boxes that
///   do not overlap bound two loci that do not meet, and a face that
///   meets nothing of the other operand cannot enter any crossing,
///   any section, or any germ pair. Its kind is then irrelevant to
///   the operation and the gate has nothing to say about it.
/// - **The boxes separate along the world's axes only**, so an
///   overlap is followed by the narrow phase
///   ([`crate::census::faces_apart`]), which reads both faces along
///   directions that turn with the operands and with the pair, as the
///   census reads a pair at rest. A pair it parts is certified apart as
///   a box non-overlap is, and the verdict is the pair's rather than
///   the pose's.
/// - **Overlap is a MAY, not a DOES.** Boxes over-approximate, so
///   this scan still finds pairs that exact geometry would separate.
///   That is conservative in the correct direction — it never admits
///   a pair the crossing pipeline cannot handle — and the refusals
///   built from it say the faces "may meet" rather than claiming a
///   meeting the kernel has not computed.
///
/// The pad is the sweep's own ([`crate::boxes::sweep_pad`]), and the
/// sweep's curved arm reads this narrow phase's first read
/// ([`crate::separating::apart`]) behind its tree, for an edge and for
/// either face it lies on: a face pair that read parts, the sweep parts
/// too, for every edge of that face. A pair the gate parts only along
/// the pair's own directions is not parted there: an edge of it reaches
/// the curve × face table's door for the face, which reads a NURBS or an
/// `Approx` face through its boundary pass ([`spline_face`]) and refuses
/// a spindle face, a curved edge against a spheroid's, and a spiric or a spline
/// against an elliptic cylinder's, typed (no lane yet). The
/// converse does not hold
/// either. The sweep also skips an edge whose own reach is apart from
/// the face though its faces' reaches are not, so a pair the gate
/// refuses may be one no edge of the sweep ever examines.
///
/// **A COVERED pair is not an offending pair.** `covered` names the
/// cross-operand pairs the caller's declarations speak for. The gate
/// refuses a kind because no arm can say what the two loci do; a
/// declaration is the author saying it, verified at the front door
/// before this gate runs, and consumed by the declared descent instead
/// of by a germ arm. So a pair the declarations cover is one the
/// pipeline HAS a verdict for, and the kind roster has nothing left to
/// object to there.
///
/// The rung is kind-generic and it is not kind-blind: what a
/// declaration may name is bounded by what the face-pair door reads
/// (`validate_declarations`' `inventory_face`:
/// [`mod@geom_brep::carrier_eq`]'s rung list, and two splines glued one
/// surface on their nets). A pair the door does not read cannot survive
/// into a declaration, so it can never be covered here: widening this
/// gate is exactly and only widening that door.
///
/// Coverage is per PAIR, never per face: an offending face still
/// disqualifies the operation through any OTHER face of the far
/// operand whose box it may meet and whose contact nobody declared.
///
/// **Only cross-operand pairs are examined**, and that is the whole
/// inventory rather than an omission: the boolean pipeline crosses
/// A's edges against B's faces and B's against A's, never a body
/// against itself — a self-intersecting operand is outside the
/// supported envelope on every kind, planar included, and is a
/// precondition rather than something this gate could decide. So a
/// cone and a torus on the SAME body do not gate each other here.
///
/// **A screw's wall is asked of each partner how it stands to it**
/// ([`geom_brep::screw_stand::screw_stand`]): a pair that keeps apart, or
/// that meets in rows or columns of the wall's chart, is served, and any other is
/// refused here, before an edge is read, since no arm past the gate
/// follows a wall's turns.
///
/// A face whose surface key does not RESOLVE is neither a pair
/// question nor a kind question: there is no description to bound and
/// no kind to name, so it is reported as the arena corruption it is
/// rather than labelled with a kind it was never shown to have.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for a cylinder face whose
/// axis is no direction (`boxes::face_box`).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: one of the sweep's own doors
pub(super) fn first_unsupported_pair<T: geom_brep::ScalarLanes + Bounds>(
    a: &Body<T>,
    b: &Body<T>,
    band: Band,
    wants: impl Fn(geom::SurfaceKind, geom::SurfaceKind) -> bool,
    covered: impl Fn(Operand, FaceKey, FaceKey) -> bool,
) -> Result<Option<UnsupportedPair>, BooleanError> {
    let pad = crate::boxes::sweep_pad(band);
    let axes = crate::separating::OperandAxes::new();
    for (operand, body, other) in [(Operand::A, a, b), (Operand::B, b, a)] {
        // Arena order both ways, and no box is built for an operand
        // with no kind unsupported against one the other carries — the
        // common case pays nothing for this gate.
        let mut kinds: Vec<geom::SurfaceKind> = Vec::new();
        for f in other.face_views() {
            let kind = f.expect_described().kind();
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        let mut offenders: Vec<(FaceKey, geom::SurfaceKind)> = Vec::new();
        for f in body.face_views() {
            let key = f.key();
            let kind = f.expect_described().kind();
            if kinds.iter().any(|&other| wants(kind, other)) {
                offenders.push((key, kind));
            }
        }
        if offenders.is_empty() {
            continue;
        }
        // The other side's boxes are built ONCE, and only now that an
        // offender exists: the scan is `offenders × other faces`, so
        // re-boxing per offender would re-walk a whole body per cone.
        let others: Vec<(FaceKey, geom::SurfaceKind, bvh::Aabb)> = other
            .face_views()
            .map(|f| {
                let (key, kind) = (f.key(), f.expect_described().kind());
                // cover-reader: refuses — the operand gate grants on non-overlap of an unsupported face's box: a bigger box refuses an operation unless the narrow phase parts the pair
                Ok((key, kind, crate::boxes::face_box(other, key, pad, band)))
            })
            .collect::<Result<_, BooleanError>>()?;
        for (offender, (face, kind)) in offenders.into_iter().enumerate() {
            // cover-reader: refuses — the operand gate grants on non-overlap of an unsupported face's box: a bigger box refuses an operation unless the narrow phase parts the pair
            let boxed = crate::boxes::face_box(body, face, pad, band);
            mark_search(UNSUPPORTED_PAIRS);
            for (at, &(other_face, other_kind, ref other_box)) in others.iter().enumerate() {
                if !wants(kind, other_kind)
                    || !boxed.overlaps(other_box)
                    || covered(operand, face, other_face)
                {
                    continue;
                }
                let why = {
                    use geom_brep::screw_stand::{Heights, ScrewStand, screw_stand};
                    let wall = body.proven_face(face).expect_described();
                    match screw_stand(wall, other.proven_face(other_face).expect_described(), band)
                    {
                        Some(Ok(ScrewStand::Clear | ScrewStand::Row { .. })) => continue,
                        Some(Ok(stand @ ScrewStand::Columns(_))) if !stand.at_a_corner() => {
                            continue;
                        }
                        Some(Ok(stand)) => {
                            use super::screw_parts::{Part, screw_heights};
                            let part = (other, Part::Face(other_face));
                            match screw_heights((body, face), part, band) {
                                Ok(Heights::Apart) => continue,
                                // A wall that runs along a cylinder meets it
                                // at an end in a whole stretch of its rim,
                                // smoothly, which no arm reads.
                                Ok(Heights::Touch) if !matches!(stand, ScrewStand::Along) => {
                                    continue;
                                }
                                Ok(Heights::Touch | Heights::Shared) => {
                                    PairGap::Screw(match stand {
                                        ScrewStand::Along => super::ScrewMeets::Along,
                                        ScrewStand::Columns(_) => super::ScrewMeets::Corner,
                                        ScrewStand::Untold => super::ScrewMeets::Unread,
                                        ScrewStand::Crosses
                                        | ScrewStand::Clear
                                        | ScrewStand::Row { .. } => super::ScrewMeets::Crosses,
                                    })
                                }
                                Err(diag) => PairGap::ScrewUndecided(diag),
                            }
                        }
                        Some(Err(diag)) => PairGap::ScrewUndecided(diag),
                        None => PairGap::Kind,
                    }
                };
                let may_meet = screen_candidate(UNSUPPORTED_PAIRS, [offender, at], || {
                    let apart = crate::census::faces_parted(
                        (body, face),
                        (other, other_face),
                        axes.of(a, b, band),
                        pad,
                        band,
                    );
                    (apart, apart != Some(true))
                });
                if may_meet {
                    return Ok(Some(UnsupportedPair {
                        operand,
                        face,
                        kind,
                        other_face,
                        other_kind,
                        why,
                    }));
                }
            }
        }
    }
    Ok(None)
}

/// **The operand gate, pair-scoped** (M5 PR 9, C12.1 — the F5
/// planar-only gate retires PER C5 TABLE ARM, never wholesale): a face
/// kind that `wants` an arm against another ([`wants_an_arm`]) disqualifies
/// the operation only through a PAIR it could enter
/// ([`first_unsupported_pair`]) and that the caller's declarations do
/// not cover. A torus wall whose box clears the other operand does not
/// gate anything, and neither does one whose contact with the face it
/// may meet the author has DECLARED.
///
/// Nothing about the operands' own validity is read here: each is a
/// finished body ([`crate::finish`](fn@crate::finish)), or, on the sphere cut-in's
/// re-entry, one cut from a finished body
/// by operators that keep tier 2. Edge carriers are not gated either: a
/// lane that reads one refuses a kind it has no row for at its own
/// site, naming the edge and the face
/// ([`BooleanError::EdgeCarrierUnsupported`]).
///
/// # Errors
///
/// [`BooleanError::CurvedPairUnsupported`] for a germ pair with no arm;
/// [`BooleanError::Escalated`] where how a screw's wall stands to its
/// partner is in band; [`first_unsupported_pair`]'s.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: one of the sweep's own doors
pub(super) fn gate_operand_pairs<T: crate::props::AtRestPolicy + Bounds>(
    a: &Body<T>,
    b: &Body<T>,
    declared: &super::GluedPairs<T>,
    band: Band,
    wants: impl Fn(geom::SurfaceKind, geom::SurfaceKind) -> bool,
) -> Result<(), BooleanError> {
    // A pair is covered by the certificate its consumer reads: the
    // declared descent through the carrier ladder, which runs on a pair
    // the door verified ONE carrier. A `Tangent` claim covers nothing
    // here: its arms are the witness lane's, whose kinds are all on the
    // roster.
    if let Some(p) = first_unsupported_pair(a, b, band, wants, |operand, f, other| {
        declared.verified_one_carrier(operand, f, operand.other(), other)
    })? {
        let site = match p.why {
            PairGap::Kind => super::PairRefusalSite::OperandGate,
            PairGap::Screw(meets) => super::PairRefusalSite::ScrewStand(meets),
            PairGap::ScrewUndecided(diag) => {
                return Err(BooleanError::Escalated(AskedReading::of_screw_stand(diag)));
            }
        };
        return Err(BooleanError::CurvedPairUnsupported {
            op: None,
            site,
            operand: p.operand,
            face: p.face,
            kind: p.kind,
            other_face: p.other_face,
            other_kind: p.other_kind,
        });
    }
    Ok(())
}

/// An operand edge's certified carrier. An operand holds no null edge
/// (it is finished, [`gate_operand_pairs`]), and the sweep's only
/// surgery (`split_edge`) mints certified pieces, so a miss is a kernel
/// invariant, not the operand's fault.
pub(super) fn certified<T: geom_core::Real>(
    edge: crate::live::EdgeView<'_, T>,
) -> Result<&geom_brep::EdgeCurve<T>, BooleanError> {
    edge.certified()
        .ok_or(BooleanError::ClassificationInvariant {
            what: "an operand edge of a finished body has no certified carrier",
        })
}

/// A vertex of the swept solid `x`, whose slit tips at rest are `tips`,
/// against the planar `face` of the other, `y`, at its offset from the
/// face's plane through `origin` along the stored `normal` the door
/// reads its side by: the split's rule
/// ([`crate::vertex_section::decide_vertex_on_plane`]). The face's
/// outward normal is read into the section table as a unit direction
/// over the face's extent ([`crate::separating::planar_axis`]), and a
/// far vertex of `x` takes its side from its own offset, under this
/// door's name.
fn vertex_face_side<T: geom_brep::ScalarLanes>(
    (x, tips): (&Body<T>, &SlitTips),
    (vertex, at): (VertexKey, Point3<T>),
    (y, face, plane): (&Body<T>, FaceKey, &PlaneDesc<T>),
    (origin, normal): (Point3<T>, Vec3<T>),
    band: Band,
) -> Result<geom_core::Decided, VertexRefusal<VertexFaceRead>> {
    let section_plane = || {
        let outward = crate::face_normal::face_outward_normal(y, face).ok_or(
            VertexRefusal::Plane("the face's plane has no outward normal (not a plane)"),
        )?;
        // The normal is levered by the face's extent from below, its
        // certified boundary edges': a face with none has no extent to
        // read it over, which is what failed, not the normal.
        // cover-reader: refuses — the face's extent from below is read only to name a face with no certified boundary edge before its normal is read over that extent (planar_axis): a face with none refuses, and the extent's size decides nothing here
        crate::cover::face_extent_below(y, face).ok_or(VertexRefusal::Plane(
            "the face has no certified boundary edge to read its normal over",
        ))?;
        let normal = crate::separating::planar_axis(y, face, band).ok_or(VertexRefusal::Plane(
            "the face's outward normal does not read as a unit direction over its extent",
        ))?;
        Ok(SectionPlane {
            origin: plane.origin,
            normal,
            reference: geom_brep::ReferenceNormal::of_face_outward(outward),
        })
    };
    // A far vertex's side is read in the frame the section reads the
    // bounds' sides in, the face's outward one, by the door's one
    // evaluation of an offset.
    let far = |far: VertexKey| {
        let q = x.resolve_vertex_point(far, crate::live::Proven);
        Offset::of(plane.origin, plane.normal, q).side_as(VertexFaceRead::Plane, band)
    };
    let offset = Offset::of(origin, normal, at);
    crate::vertex_section::decide_vertex_on_plane(
        VertexFaceRead::Plane,
        (x, tips),
        (vertex, at),
        section_plane,
        (offset, far),
        band,
    )
}

/// Whether a vertex on a face's plane is on the sections the plane cuts
/// there is one coincidence, tangency included.
impl super::refusal_routes::CoincidenceQuestion for crate::vertex_section::VertexSectionRead {
    fn coincidence(self) -> Coincide {
        match self {
            Self::Side | Self::Sine | Self::SineStraddle => Coincide::VertexOnSection,
        }
    }
}

/// **Where vertex `w` of the swept solid `x`, at `p`, lies against the
/// plane of `face` of the other, `y`**, along the normal of `through`:
/// its sign, and what put it there.
///
/// A corner of a face glued one carrier with `face` lies in the plane by
/// the glue's record (C4): it is `Zero`, whatever its offset reads
/// ([`OnFace::Glue`]). Any other vertex is read by [`vertex_face_side`],
/// whose refusal reads the pair's declaration `read` ahead of the
/// question that refused.
///
/// # Errors
///
/// [`vertex_refusal`]'s.
fn vertex_on_plane<T: Decide + crate::props::AtRestPolicy>(
    (x, x_is, tips): (&Body<T>, Operand, &SlitTips),
    (w, p): End<T>,
    (y, face, plane): (&Body<T>, FaceKey, &PlaneDesc<T>),
    through: (Point3<T>, Vec3<T>),
    declared: &super::GluedPairs<T>,
    read: &dyn Fn(Coincide) -> DeclarationRead,
    band: Band,
) -> Result<(Sign, OnFace), BooleanError> {
    if vertex_on_shared_carrier(x, x_is, w, face, declared) {
        let offset = geom::plane_offset(through.0, through.1, p);
        let quoted = quoted(VertexFaceRead::Plane, offset, band);
        return Ok((Sign::Zero, OnFace::Glue(quoted)));
    }
    vertex_face_side((x, tips), (w, p), (y, face, plane), through, band)
        .map(|side| (side.sign, OnFace::Read(side.margin)))
        .map_err(|refusal| vertex_refusal(refusal, (x_is, w), read, band))
}

/// The Boolean's refusal of a vertex of operand `x_is` the rule could
/// not place on a planar face, `read` reading the pair's declaration
/// ahead of a question: the refusal of the decision that refused it.
fn vertex_refusal(
    refusal: VertexRefusal<VertexFaceRead>,
    (x_is, vertex): (Operand, VertexKey),
    read: &dyn Fn(Coincide) -> DeclarationRead,
    band: Band,
) -> BooleanError {
    match refusal {
        VertexRefusal::Offset(undecided) => BooleanError::reading(undecided, read),
        VertexRefusal::Section(undecided) | VertexRefusal::TangencyUndecided(undecided) => {
            BooleanError::reading(undecided, read)
        }
        VertexRefusal::Tangent { face, kind } => BooleanError::CurvedBooleanUnsupported {
            operand: x_is,
            face,
            kind,
        },
        VertexRefusal::Star(fault) => super::sectors::star_fault(fault, x_is, vertex, band),
        why @ VertexRefusal::Side { .. } => {
            AskedReading::held(AskedReading::of_section_bound(&why))
        }
        VertexRefusal::Walk(_) => BooleanError::ClassificationInvariant {
            what: "the vertex section asked the split's record for a far vertex's side, which \
                   the Boolean's reading does not keep",
        },
        VertexRefusal::Plane(what) => BooleanError::ClassificationInvariant { what },
        VertexRefusal::Reach { .. } => BooleanError::ClassificationInvariant {
            what: "a face of a finished operand has no cover to read its reach off",
        },
    }
}

/// F7: the maximal-faces precondition — tier 3's check 12
/// ([`crate::merge_faces::unmerged_pairs`]) as a [`BooleanError`]: a
/// pair the merge would glue is [`BooleanError::NonMaximalFaces`], and
/// one the merge cannot read surfaces as that reading's typed refusal.
///
/// No public boolean door asks it: they take finished operands, which
/// check 12 has already read. The pipeline's re-entry over cut operands
/// must not ask it either: a cut-in divides a curved face along a
/// meridian on purpose, leaving a pair the merge would glue, which the
/// output stage's own merge glues back. It is the raw-body instruments'
/// gate (`sweep-testing`'s sweep doors) and the test vocabulary's
/// (`test_support::maximal_faces_gate`), so a body built by hand below
/// tier 3 still meets the reading.
#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
pub(super) fn gate_maximal_faces<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    operand: Operand,
    band: Band,
    tol: geom_core::Tol,
) -> Result<(), BooleanError> {
    use crate::merge_faces::{ContinuationUnread, UnmergedReading};
    let Some(pair) = crate::merge_faces::unmerged_pairs(body, band, tol)
        .into_iter()
        .next()
    else {
        return Ok(());
    };
    let [f1, f2] = pair.faces;
    let sides = [(operand, f1), (operand, f2)];
    Err(match pair.reading {
        UnmergedReading::Glued => BooleanError::NonMaximalFaces {
            operand,
            edge: pair.edge,
        },
        UnmergedReading::Unread(ContinuationUnread::Carrier(
            geom_brep::CarrierEqError::Undecided { coincidence, .. },
        )) => BooleanError::CoplanarNeighbours {
            operand,
            faces: pair.faces,
            offset: super::readable_coincidence(coincidence, sides)?,
        },
        // A margin the plane ladder cannot read is a normal that is not
        // finite: the operand's datum, poisoned at rest.
        UnmergedReading::Unread(ContinuationUnread::Carrier(
            geom_brep::CarrierEqError::Escalated { diag, .. },
        )) if diag.margin.is_invalid() => BooleanError::PoisonedCarrierDatum {
            pair: sides,
            datum: super::PoisonedDatum::Normal,
            diag,
        },
        UnmergedReading::Unread(ContinuationUnread::Carrier(
            why @ geom_brep::CarrierEqError::Escalated { .. },
        )) => AskedReading::held(AskedReading::of_carrier_eq(&why)),
        UnmergedReading::Unread(ContinuationUnread::Extent(_)) => BooleanError::InvalidInput {
            operand,
            what: concat!(
                crate::merge_faces::extent_unread!("a face's"),
                ", so whether it continues its neighbour's carrier is unread"
            ),
        },
        UnmergedReading::Unread(unread @ ContinuationUnread::Nets(..)) => {
            unread.merge_refusal().into()
        }
        UnmergedReading::Refused(error) => error.into(),
    })
}

/// One sweep direction: every edge (fragment) of `x` against the faces
/// of `y` its box can touch (module docs: the tree prunes, predicates
/// decide). `x_is` names which operand `x` is (contact orientation).
///
/// `T: Decide + Bounds` is the ratified compound-bound seam
/// (2026-07-29 — geom-core `real.rs`, Bounds scope rule): the C10
/// tree is the subdivision driver, and box construction reads
/// coordinate brackets — never a value comparison in classification.
/// The realized candidate generator's per-direction face tree, built
/// ONCE over the face snapshot (arena order = input order). Mid-sweep
/// splits of `y`'s edges only mint vertices ON existing boundary
/// (within the pad), so the snapshot boxes stay conservative for the
/// whole direction.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: one of the sweep's own doors
fn face_tree<T: geom_brep::ScalarLanes + Bounds>(
    y: &Body<T>,
    faces: &[FaceKey],
    knobs: &SweepKnobs<'_>,
    pad: f64,
    band: Band,
) -> Result<bvh::Bvh, BooleanError> {
    let mut face_boxes = Vec::with_capacity(faces.len());
    for &f in faces {
        let planted = knobs.plant == Some(f);
        face_boxes.push(if planted {
            // Pin (iii)'s planted degradation: the inverted box
            // overlaps nothing — this face's events get lost and the
            // suite's superset pin must catch it.
            bvh::Aabb {
                min_x: f64::INFINITY,
                min_y: f64::INFINITY,
                min_z: f64::INFINITY,
                max_x: f64::NEG_INFINITY,
                max_y: f64::NEG_INFINITY,
                max_z: f64::NEG_INFINITY,
            }
        } else {
            // cover-reader: prunes — the C10 candidate tree over face boxes: loose is slower work, never a different answer
            boxes::face_box(y, f, pad, band)
        });
    }
    Ok(bvh::Bvh::build(&face_boxes))
}

/// What the sweep's door read of the declaration ahead of `question`,
/// asked of `edge` of `x` against `face` of the other operand: each of
/// the edge's parent faces paired with `face`, looked up in turn
/// ([`super::GluedPairs::read`]). No question the sweep asks of an
/// edge is one a declaration settles (the declared cover spends the
/// declaration, and an undeclared pair's refusal is the same pose's),
/// so the door admits no class that would.
fn edge_face_read<T: crate::props::AtRestPolicy>(
    x: &Body<T>,
    x_is: Operand,
    edge: &crate::entity::Edge,
    face: FaceKey,
    declared: &super::GluedPairs<T>,
    question: Coincide,
) -> DeclarationRead {
    let pairs: Vec<_> = [
        x.face_of_half_edge(edge.he_plus),
        x.face_of_half_edge(edge.he_minus),
    ]
    .into_iter()
    .flatten()
    .map(|f| (x_is, f, x_is.other(), face))
    .collect();
    declared.read(&pairs, question, &[])
}

/// [`first_unsupported_pair`]'s search.
const UNSUPPORTED_PAIRS: SearchSite = SearchSite::new(
    "bool_unsupported_pairs",
    "the faces whose boxes meet that of a face with no arm",
);

/// [`sweep_direction`]'s query.
///
/// **A pair is clear where it leaves nothing the operation builds from**:
/// no contact, no split, and nothing deferred. A contact at an end that
/// another face of the body holds is that face's, whose pair writes it too
/// ([`Placement::FaceFree`]), and the pair is clear where the rest of the edge
/// is read clear of the face, and unread elsewhere. An edge's side of a plane
/// it ends on ([`LineSides`]) is no such thing on a face that does not
/// hold the end: the node pass, its one reader, asks it of a cap that
/// holds the vertex. Nor is an edge read lying on the carrier of a face
/// that holds neither end: what of it the face holds is asked later, each
/// time through [`try_candidate`], where a split mints a vertex on it
/// ([`REDUCE_LYING_IN`]) and once every split is made
/// ([`SETTLE_IN_FACE`]), and a face the boxes passed by would there be
/// clear.
///
/// A pair's place is the edge's in the order the sweep reads its
/// fragments, which the splits alone decide, and the face's in its body.
const REDUCE_EDGE_FACES: SearchSite = SearchSite::new(
    "bool_reduce_edge_faces",
    "the faces whose boxes meet an edge's, read for the sweep direction",
);

/// [`read_lying_in`]'s search.
const REDUCE_LYING_IN: SearchSite = SearchSite::new(
    "bool_reduce_lying_in",
    "the faces an edge lies on the carrier of, read for a vertex split on it",
);

/// [`settle_in_face`]'s search.
const SETTLE_IN_FACE: SearchSite = SearchSite::new(
    "bool_settle_in_face",
    "the faces an edge lies on the carrier of, read for the pieces they hold",
);

/// What the sweep made of one edge against one face.
enum Examined {
    /// Nothing ([`REDUCE_EDGE_FACES`]).
    Clear,
    /// Something, and the edge is read on against the next face.
    Stands,
    /// A touch the pair's own reading leaves open, deferred until both
    /// directions have split the edge ([`settle_deferred`]).
    Deferred,
    /// Not read clear, and nothing reads it again.
    Unread,
    /// The edge was split and its pieces queued.
    Split,
}

impl Examined {
    /// An edge read by its ends: whether either was recorded.
    const fn of(hit: bool) -> Self {
        if hit { Self::Stands } else { Self::Clear }
    }

    /// **An edge read against a curved face, by what the pair holds**
    /// ([`CurvedEvent::holds`]).
    ///
    /// A pair with no answer is not clear, and its name says so on the record.
    /// An edge read lying on the face with nothing recorded is the one
    /// exception: what of it the face holds is asked again, each time under a
    /// name of its own ([`REDUCE_EDGE_FACES`]).
    fn of_event<T: geom_core::Real>(event: &CurvedEvent<T>) -> Self {
        match (event.holds(), event) {
            (PairHolds::Clear, _) => Self::Clear,
            (PairHolds::SharesAPoint, _) => Self::Stands,
            (PairHolds::Unanswered, CurvedEvent::Lies { .. } | CurvedEvent::Along { .. }) => {
                Self::Clear
            }
            (PairHolds::Unanswered, CurvedEvent::Deferred) => Self::Deferred,
            (PairHolds::Unanswered, _) => Self::Unread,
        }
    }

    /// What the search makes of it.
    const fn read(&self) -> CandidateRead {
        match self {
            Self::Clear => CandidateRead::Clear,
            Self::Stands | Self::Split => CandidateRead::Stands,
            Self::Deferred | Self::Unread => CandidateRead::Unread,
        }
    }
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: one of the sweep's own doors
#[allow(clippy::too_many_arguments)] // one parameter per named duty (bodies, orientation, declarations, sinks, band, strategy, plant, trace)
pub(super) fn sweep_direction<T: Decide + Bounds + crate::props::AtRestPolicy>(
    (x, tips): (&mut Body<T>, &SlitTips),
    y: &mut Body<T>,
    x_is: Operand,
    declared: &super::GluedPairs<T>,
    contacts: &mut ContactAcc,
    band: Band,
    strategy: SweepStrategy,
    knobs: &SweepKnobs<'_>,
    mut trace: Option<&mut SweepPairs<(EdgeKey, FaceKey)>>,
    deferred: &mut Vec<DeferredTouch>,
    axes: &crate::separating::OperandAxes<T>,
    tol: Tol,
) -> Result<(), BooleanError> {
    let faces: Vec<FaceKey> = y.faces().map(|(k, _)| k).collect();
    let pad = knobs.pad_override.unwrap_or_else(|| boxes::sweep_pad(band));
    // With `sweep-testing`, the tree is optional so the idealized
    // reference can decline it. Without the feature there is no
    // `Idealized` variant to decline it with, so the tree is
    // unconditional and the brute-force arm below does not exist.
    let boxed = || -> Result<std::borrow::Cow<'_, bvh::Bvh>, BooleanError> {
        let Some(at_rest) = knobs.boxes else {
            return face_tree(y, &faces, knobs, pad, band).map(std::borrow::Cow::Owned);
        };
        // A candidate is an index into `faces`, so the two lists are one.
        if at_rest.faces() != faces {
            return Err(BooleanError::ClassificationInvariant {
                what: "the sweep's faces are not the operand's its boxes were read on",
            });
        }
        Ok(std::borrow::Cow::Borrowed(at_rest.tree()))
    };
    #[cfg(feature = "sweep-testing")]
    let tree: Option<std::borrow::Cow<'_, bvh::Bvh>> = match strategy {
        SweepStrategy::Realized => Some(boxed()?),
        SweepStrategy::Idealized => None,
    };
    #[cfg(not(feature = "sweep-testing"))]
    let tree: std::borrow::Cow<'_, bvh::Bvh> = {
        let SweepStrategy::Realized = strategy;
        boxed()?
    };
    let mut worklist: std::collections::VecDeque<Pending> = x
        .edges()
        .map(|(edge, _)| Pending {
            edge,
            start: 0,
            lying_in: Vec::new(),
        })
        .collect();

    let mut fragment = 0;
    while let Some(Pending {
        edge: edge_key,
        start,
        mut lying_in,
    }) = worklist.pop_front()
    {
        // The fragment's candidate face indices, ascending — the
        // realized set is a subsequence of the idealized scan, so the
        // examination order (and with it every split/requeue) is
        // preserved pair-for-pair.
        #[cfg(feature = "sweep-testing")]
        let candidates: Vec<usize> = match &tree {
            // cover-reader: prunes — edge boxes in the C10 tree's edge pass: loose is slower work, never a different answer
            Some(t) => t.searched(REDUCE_EDGE_FACES, &boxes::edge_box(x, edge_key, pad)),
            // The idealized reference's candidate set: every face, in
            // arena order. Reachable only through the gated
            // `SweepStrategy::Idealized`, and compiled out with it.
            None => {
                mark_search(REDUCE_EDGE_FACES);
                (0..faces.len()).collect()
            }
        };
        #[cfg(not(feature = "sweep-testing"))]
        // cover-reader: prunes — edge boxes in the C10 tree's edge pass: loose is slower work, never a different answer
        let candidates: Vec<usize> =
            tree.searched(REDUCE_EDGE_FACES, &boxes::edge_box(x, edge_key, pad));
        let mut ci = 0;
        while let Some(&j) = candidates.get(ci) {
            ci += 1;
            if j < start {
                continue;
            }
            let Some(&face) = faces.get(j) else {
                // Unreachable: candidate indices come from the face
                // snapshot itself.
                break;
            };
            if let Some(tr) = trace.as_deref_mut() {
                tr.examine((edge_key, face));
            }
            let place = [fragment, j];
            let examined = try_candidate(REDUCE_EDGE_FACES, place, || {
                let pair = EdgeFace {
                    x: &mut *x,
                    tips,
                    y: &mut *y,
                    x_is,
                    edge_key,
                    face,
                    place,
                    declared,
                    contacts: &mut *contacts,
                    trace: trace.as_deref_mut(),
                    deferred: &mut *deferred,
                    worklist: &mut worklist,
                    lying_in: &mut lying_in,
                    axes,
                    pad,
                    band,
                    tol,
                };
                let examined = examine_pair(pair)?;
                Ok::<_, BooleanError>((examined.read(), examined))
            })?;
            if matches!(examined, Examined::Split) {
                break;
            }
        }
        fragment += 1;
    }
    Ok(())
}

/// One edge of `x` against one face of `y`, with what [`examine_pair`]
/// reads and writes.
struct EdgeFace<'r, T: crate::props::AtRestPolicy> {
    x: &'r mut Body<T>,
    tips: &'r SlitTips,
    y: &'r mut Body<T>,
    /// Which operand `x` is.
    x_is: Operand,
    edge_key: EdgeKey,
    face: FaceKey,
    /// The pair's place in the search ([`REDUCE_EDGE_FACES`]), the face's
    /// index among `y`'s second.
    place: [usize; 2],
    declared: &'r super::GluedPairs<T>,
    contacts: &'r mut ContactAcc,
    trace: Option<&'r mut SweepPairs<(EdgeKey, FaceKey)>>,
    deferred: &'r mut Vec<DeferredTouch>,
    /// The fragments still to read, which a split's pieces join.
    worklist: &'r mut std::collections::VecDeque<Pending>,
    /// The faces read before this one that the edge lies in.
    lying_in: &'r mut Vec<Lying>,
    axes: &'r crate::separating::OperandAxes<T>,
    pad: f64,
    band: Band,
    tol: Tol,
}

/// **Reads one edge against one face**: the pair's contacts are recorded,
/// and the edge is split where the two cross ([`sweep_direction`]).
///
/// # Errors
///
/// As [`sweep_direction`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: one of the sweep's own doors, the
// body of its loop
fn examine_pair<T: Decide + Bounds + crate::props::AtRestPolicy>(
    pair: EdgeFace<'_, T>,
) -> Result<Examined, BooleanError> {
    let EdgeFace {
        x,
        tips,
        y,
        x_is,
        edge_key,
        face,
        place,
        declared,
        contacts,
        mut trace,
        deferred,
        worklist,
        lying_in,
        axes,
        pad,
        band,
        tol,
    } = pair;
    let j = place[1];
    let edge = x
        .get_edge(edge_key)
        .cloned()
        .ok_or(BooleanError::ClassificationInvariant {
            what: "worklist edge vanished mid-sweep",
        })?;
    let ((u, pu), (v, pv)) = edge_ends(x, edge_key)?;
    // Per-kind face dispatch (M5 PR 9, C12.1): planar faces run
    // the M3 lane below (bit-identically for line edges, plus
    // the conic ROOT lane); curved faces get the clearance /
    // typed-frontier arm.
    let Some(plane) = crate::face_normal::face_plane(y, face) else {
        // The tree's overlap is a world-axis one: a curved face
        // the edge, or either face the edge lies on, is apart
        // from along a direction that turns with the operands
        // meets the edge nowhere, whichever arm its kind has.
        // The parents' reading is the operand gate's first read
        // (`separating::apart`, [`first_unsupported_pair`]).
        let apart_from_face = |axes: &[_], item| {
            crate::separating::apart((x, item), (y, Item::Face(face)), axes, pad, band)
        };
        let pair = crate::separating::unparted(axes, (&*x, &*y), band, |axes| {
            apart_from_face(axes, Item::Edge(edge_key))
                || [edge.he_plus, edge.he_minus]
                    .into_iter()
                    .any(|he| apart_from_face(axes, Item::Face(x.face_of_linked(he))))
        });
        let Some(pair) = pair else {
            return Ok(Examined::Clear);
        };
        let arm = || {
            let event = curved_face_arm(
                x,
                y,
                x_is,
                x.proven_edge(edge_key),
                face,
                declared,
                contacts,
                band,
                tol,
            )?;
            settled_on_locus(event, (x, x_is, edge_key), (y, face), declared, band)
        };
        let event = pair.read(arm, |event| {
            (event.as_ref()).map_or(PairHolds::Unanswered, CurvedEvent::holds)
        })?;
        let read_on = Examined::of_event(&event);
        if matches!(read_on, Examined::Stands)
            && let Some(tr) = trace.as_deref_mut()
        {
            tr.accept_last();
        }
        // A wall crossing is split and recorded HERE, with the
        // same triple the conic × plane root above uses: the
        // event splits `x`'s edge, the contact is minted
        // against the piercing side, and the remainder fragment
        // is re-queued so the second root of the same span is
        // found on the next pass.
        let (t, p, at, plane, chart, on_edge, node) = match event {
            CurvedEvent::Pierce {
                t,
                p,
                at,
                plane,
                chart,
                on_edge,
                node,
            } => (t, p, at, plane, chart, on_edge, node),
            CurvedEvent::Deferred => {
                deferred.push(DeferredTouch {
                    x_is,
                    edge: edge_key,
                    end: v,
                    face,
                    refusal: BooleanError::CurvedPierceUnsupported {
                        operand: x_is,
                        face,
                        edge: edge_key,
                        band,
                        trim: None,
                    },
                });
                return Ok(read_on);
            }
            CurvedEvent::None | CurvedEvent::FaceFree { .. } | CurvedEvent::Recorded => {
                return Ok(read_on);
            }
            // An edge the arm read lying on the face, ends only:
            // a later split's vertex is read against it too. A
            // pierce requeues the pieces at this face, which
            // reads them itself.
            CurvedEvent::Lies { on, .. } => {
                lying_in.push((place, LyingIn::Curved(face, on)));
                // As on a planar face (below): the pieces the face
                // holds are recorded once both directions have
                // split the edge ([`settle_in_face`]).
                if crate::census::edge_is_line(x, edge_key)
                    && !on_declared_shared_carrier(x, x_is, &edge, face, declared)
                {
                    contacts.in_face.push(InFace {
                        place,
                        x_is,
                        fragment: edge_key,
                        mark: contacts.splits.mark(x_is),
                        face,
                    });
                }
                return Ok(read_on);
            }
            CurvedEvent::Along { .. } => {
                lying_in.push((place, LyingIn::Along(face)));
                return Ok(read_on);
            }
        };
        match at {
            StandsOn::In(by) => {
                let w = split_logged(
                    x,
                    x_is,
                    edge_key,
                    t,
                    node.map(|_| p),
                    super::Cell::Face(face),
                    tol,
                    contacts,
                )?;
                push_minted_in(contacts, x_is, w, face, by);
                if let Some(tags) = node {
                    contacts.tag(x_is, w, None, tags);
                }
                if let Some(plane) = plane {
                    contacts.planes.insert((x_is, w), plane);
                }
                if let Some(uv) = chart {
                    contacts.chart_point(x_is, w, face, uv);
                }
                read_then_requeue(
                    worklist,
                    (x, tips, x_is, edge_key, &edge),
                    y,
                    w,
                    j,
                    lying_in,
                    declared,
                    contacts,
                    band,
                    tol,
                )?;
            }
            StandsOn::OnEdge(ey, on) => {
                let w = split_logged(
                    x,
                    x_is,
                    edge_key,
                    t,
                    node.map(|_| p),
                    super::Cell::Edge(ey),
                    tol,
                    contacts,
                )?;
                let wy = split_other_at_point(
                    y,
                    x_is.other(),
                    ey,
                    (p, on_edge, on.and_then(|on| on.near)),
                    super::Cell::Edge(edge_key),
                    band,
                    tol,
                    contacts,
                )?;
                push_vv(contacts, x_is, w, wy, on);
                if let Some(tags) = node {
                    contacts.tag(x_is, w, Some(wy), tags);
                }
                read_then_requeue(
                    worklist,
                    (x, tips, x_is, edge_key, &edge),
                    y,
                    w,
                    j,
                    lying_in,
                    declared,
                    contacts,
                    band,
                    tol,
                )?;
            }
            StandsOn::OnVertex(vy, on) => {
                let w = split_logged(
                    x,
                    x_is,
                    edge_key,
                    t,
                    Some(y.resolve_vertex_point(vy, crate::live::Proven)),
                    super::Cell::Vertex(vy),
                    tol,
                    contacts,
                )?;
                push_vv(contacts, x_is, w, vy, on);
                if let Some(tags) = node {
                    contacts.tag(x_is, w, Some(vy), tags);
                }
                read_then_requeue(
                    worklist,
                    (x, tips, x_is, edge_key, &edge),
                    y,
                    w,
                    j,
                    lying_in,
                    declared,
                    contacts,
                    band,
                    tol,
                )?;
            }
        }
        return Ok(Examined::Split);
    };
    // **The planar lane** (C5's curve × face clause, GERM U4 §2.3):
    // a line's and a conic's crossings of the face's plane are
    // `cross`'s answer read through the face's trim
    // ([`span_verdict`], the one event reading both lanes take).
    // What differs from the curved lane is the vertex rows (the
    // plane's vertex-section rule, [`vertex_face_side`]) and the
    // touch treatment (a touch the face holds is split at its
    // point, the graze net). A spline's pierce is a proposal,
    // admitted where it is stored ([`spline_verdict`]); a spiric
    // has no arm.
    let curve = certified(x.proven_edge(edge_key))?.clone();
    let (t0, t1) = curve.params();
    let carrier = curve.carrier();
    let surface = y.proven_face(face).expect_described().clone();
    let read = |which| edge_face_read(x, x_is, &edge, face, declared, which);
    // A window the face may hold, on a plane: the coincidence of
    // the span with the plane where a pose rung reads in band, a
    // root's place or order where the placement does, and the
    // typed frontier for what the band cannot part
    // ([`plane_refused`]).
    let frontier = |trim| BooleanError::CurvedPierceUnsupported {
        operand: x_is,
        face,
        edge: edge_key,
        band,
        trim,
    };
    let named = EdgeEnds::of(x_is, (face, VertexFaceRead::Plane), [u, v]);
    let refused = |why| {
        plane_refused(
            why,
            named,
            |margin| AskedReading::of_plane_pose(margin, read(Coincide::EdgeOnPlane)),
            || frontier(None),
        )
    };
    // A crossing whose side of the face's trim is not read.
    let beside = |why| {
        Err(AskedReading::of_trim(why, named)
            .map_or_else(|trim| frontier(Some(trim)), AskedReading::raise))
    };
    let unstored = |why| crossing_unstored(why, (x_is.other(), face), &door_escalates);
    // What an end owns is `cross`'s answer, and whether its vertex
    // lies off the face's plane is its raw offset's verdict, the
    // vertex rows' first reading: a meeting at an end stands on a
    // vertex not decided off, or the face refuses
    // ([`geom_brep::curve_face::ends_agree`]). The offset and not
    // the record-aware side ([`vertex_face_side`]): that side reads
    // a vertex on the plane by its sections, `Positive` or
    // `Negative` as its sectors leave, which is no distance from
    // the plane. An offset in band is not decided off, for the rows
    // to refuse on.
    let ends_off = [pu, pv].map(|p| {
        Offset::of(plane.origin, plane.normal, p)
            .side_as(VertexFaceRead::Plane, band)
            .is_ok_and(|side| side.strict().is_some())
    });
    let agree = |span: &geom_brep::curve_pair::Span<'_, T>,
                 answer: &Result<
        geom_brep::curve_face::Crossings<T>,
        geom_brep::curve_face::CrossRefusal<T>,
    >| {
        match geom_brep::curve_face::ends_agree(span, &surface, answer, (ends_off, u == v), band) {
            Ok(()) => Ok(()),
            Err(why) => refused(why).map(|_| ()),
        }
    };
    // An edge bounding a face glued one carrier with this one lies in
    // its plane by the glue's record (C4), whatever carries it: no
    // crossing is searched for.
    let rides = on_declared_shared_carrier(x, x_is, &edge, face, declared);
    if let geom::Curve3::Line(_) = carrier {
        // **A line**: `cross`'s answer read through the face's trim,
        // as a conic's is, and checked against its ends' offsets
        // (`agree`). Its ends' sides, read record-aware
        // ([`vertex_face_side`]: a tip or a vertex the record puts
        // on the face reads `Zero`), say whether its ends straddle
        // the plane and which side each piece leaves on.
        let side = |end: End<T>| {
            vertex_on_plane(
                (x, x_is, tips),
                end,
                (y, face, &plane),
                (plane.origin, plane.normal),
                declared,
                &read,
                band,
            )
        };
        let ((s1, on1), (s2, on2)) = (side((u, pu))?, side((v, pv))?);
        let span = geom_brep::curve_pair::Span::new(carrier, (t0, t1));
        // A line's offset is affine: both ends decided past the band
        // on opposite sides put a crossing strictly inside the span.
        let straddle = matches!(
            (s1, s2),
            (Sign::Positive, Sign::Negative) | (Sign::Negative, Sign::Positive)
        );
        let mut hit = false;
        let (verdict, crossed) = if rides {
            (SpanVerdict::LiesOn, 0)
        } else {
            let answer = geom_brep::curve_face::cross(&span, &surface, band);
            agree(&span, &answer)?;
            let (crossed, _) = inside_crossings(&answer);
            let verdict = span_verdict(
                (y, x_is.other(), face),
                &surface,
                &span,
                answer,
                band,
                (&no_nappe, &refused, &unstored, &beside),
            )?;
            (verdict, crossed)
        };
        match verdict {
            SpanVerdict::Pierce { t, p, at } if straddle && crossed != 0 => {
                if let Some(tr) = trace.as_deref_mut() {
                    tr.accept_last();
                }
                // A line meets a plane once off `Lies`, so neither
                // piece meets this face again: the pieces requeue
                // from the next face, each leaving the crossing
                // toward its own end, on that end's side (the edge
                // keeps the first, the child the second).
                let (w, child) = split_at_crossing(
                    worklist,
                    (x, tips, x_is, edge_key, &edge),
                    (y, face),
                    (t, p, at),
                    j + 1,
                    (lying_in, declared),
                    contacts,
                    band,
                    tol,
                )?;
                contacts.line_side((x_is, edge_key), (w, false), face, s1);
                contacts.line_side((x_is, child), (w, true), face, s2);
                return Ok(Examined::Split);
            }
            // **The face's boundary on the run to an end on the plane**
            // (`face_reading::on_the_run`), with no crossing strictly
            // inside the span, whatever the ends read: the end's root is
            // one of the two pieces' again, and either may meet more of the
            // boundary, so both are read against this face again.
            SpanVerdict::Pierce { t, p, at } if crossed == 0 => {
                if let Some(tr) = trace.as_deref_mut() {
                    tr.accept_last();
                }
                split_at_crossing(
                    worklist,
                    (x, tips, x_is, edge_key, &edge),
                    (y, face),
                    (t, p, at),
                    j,
                    (lying_in, declared),
                    contacts,
                    band,
                    tol,
                )?;
                return Ok(Examined::Split);
            }
            // **A crossing strictly inside a line whose ends do not
            // straddle the plane contradicts its ends' sides**: an
            // end on the plane owns its root by the end rule, and
            // two ends on one side leave an affine offset no zero.
            SpanVerdict::Pierce { .. } => {
                refused(geom_brep::curve_face::CrossWhy::Method {
                    door: geom_brep::curve_face::route(carrier.kind(), surface.kind()).door,
                    fault: geom_brep::curve_pair::MeetFault::Contradiction {
                        readings: LINE_PIERCE_UNSTRADDLED,
                    },
                })?;
            }
            // The crossing lies on the plane outside the trim, or in
            // a window read off the face.
            SpanVerdict::Elsewhere | SpanVerdict::OffFace if straddle => {}
            // **A straddle `cross` answers with no crossing fails
            // loud** (U4 §2.3, "The ends"): both ends decided past
            // the band on opposite sides, so the line's affine
            // offset has a zero strictly inside the span. Two
            // certified readings of one fact disagree, and neither
            // is picked.
            _ if straddle => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a line whose ends straddle a plane face's plane was \
                                   answered with no crossing strictly inside it and no \
                                   window",
                });
            }
            // No crossing inside the span lands in the face: the
            // ends' rows.
            _ => {
                // Endpoint(s) on the face plane: `dovertexonface`
                // (steps 2–4, 7–8). An edge lying in the plane
                // (Zero, Zero) is read at its ends here, its
                // interior events surfacing via the face's
                // neighbour faces (module docs); a vertex a later
                // split mints on it is read against the face as the
                // ends are (`lying_in`), and the pieces the face
                // holds are recorded once both directions have split
                // it ([`settle_in_face`]).
                let (za, zb) = (s1, s2);
                if (za, zb) == (Sign::Zero, Sign::Zero) {
                    lying_in.push((place, LyingIn::Plane(face)));
                    // An edge that rides the face lies in it as part of the
                    // two faces' overlap, which the glue records.
                    if !rides {
                        contacts.in_face.push(InFace {
                            place,
                            x_is,
                            fragment: edge_key,
                            mark: contacts.splits.mark(x_is),
                            face,
                        });
                    }
                }
                // An end on the plane: the line leaves it toward
                // the other end, on that end's side.
                if za == Sign::Zero {
                    let on =
                        vertex_on_face(x_is, y, u, held_by(pu, on1), face, contacts, band, tol)?;
                    if on {
                        contacts.line_side((x_is, edge_key), (u, true), face, zb);
                    }
                    hit |= on;
                }
                if zb == Sign::Zero {
                    let on =
                        vertex_on_face(x_is, y, v, held_by(pv, on2), face, contacts, band, tol)?;
                    if on {
                        contacts.line_side((x_is, edge_key), (v, false), face, za);
                    }
                    hit |= on;
                }
                if hit && (za, zb) == (Sign::Zero, Sign::Zero) {
                    contacts.line_lying((x_is, edge_key), face);
                }
                if hit && let Some(tr) = trace.as_deref_mut() {
                    tr.accept_last();
                }
            }
        }
        return Ok(Examined::of(hit));
    }
    // **A curved carrier.** Only the line lane's coplanar arm records
    // a plane, and a conic's or a spline's pieces are not lines, so
    // none carries one (`LyingIn`).
    debug_assert!(
        !lying_in.iter().any(|(_, l)| matches!(l, LyingIn::Plane(_))),
        "a curved edge carries a plane it lies in"
    );
    // **The one-sided cover** (C4, as on the curved arm): when an
    // edge's parent carrier is certified to lie in one closed side
    // of this face's plane, a conic on it never crosses the plane,
    // and its residual along the carrier circle is a sinusoid of
    // one sign, zero at most once. An endpoint ON the plane is then
    // the edge's one incidence, a touch, and it takes the endpoint
    // rows; the crossing reading, which cannot separate the double
    // root there from a crossing, is not asked. With no endpoint on
    // the plane the reading still decides, so a touch in the middle
    // of the edge keeps its window.
    let covers = edge_covers(x, x_is, &edge, face, declared);
    let touch_at_end = if covers.is_empty() {
        None
    } else {
        // One decision per end, in the carrier's own residual: the
        // sign the cover's side is stated in. It differs from the
        // offset along the OUTWARD normal only by the face's sense
        // bit, so whether an end is ON the plane reads the same
        // either way.
        let &geom::Surface::Plane { frame, .. } = &surface else {
            return Err(BooleanError::ClassificationInvariant {
                what: "planar lane: the face's plane resolved above",
            });
        };
        let (chart_origin, chart_normal) = (frame.origin(), frame.axis());
        let side = |end: End<T>| {
            vertex_on_plane(
                (x, x_is, tips),
                end,
                (y, face, &plane),
                (chart_origin, chart_normal),
                declared,
                &read,
                band,
            )
        };
        let ((s1, on1), (s2, on2)) = (side((u, pu))?, side((v, pv))?);
        // The off end must lie where a parent's cover puts it.
        let off_end_admitted = || {
            let off = if s1 == Sign::Zero { s2 } else { s1 };
            covers.iter().any(|c| c.admits(off))
        };
        ((s1 == Sign::Zero) != (s2 == Sign::Zero) && off_end_admitted()).then_some(
            if s1 == Sign::Zero {
                (u, pu, on1)
            } else {
                (v, pv, on2)
            },
        )
    };
    let span = geom_brep::curve_pair::Span::new(carrier, (t0, t1));
    // The edge lies in the face's plane (the pose's `Lies`): the
    // line lane's `(Zero, Zero)` posture, both endpoints through
    // `vertex_on_face`, the interior left to the neighbour faces.
    let mut in_plane = |y: &mut Body<T>, contacts: &mut ContactAcc| {
        let [(u, pu), (v, pv)] = ends_of_a_lying_curve([(u, pu), (v, pv)]);
        let mut hit = vertex_on_face(x_is, y, u, pu, face, contacts, band, tol)?;
        if v != u {
            hit |= vertex_on_face(x_is, y, v, pv, face, contacts, band, tol)?;
        }
        if hit && let Some(tr) = trace.as_deref_mut() {
            tr.accept_last();
        }
        Ok::<_, BooleanError>(Examined::of(hit))
    };
    if rides {
        return in_plane(y, contacts);
    }
    let verdict = if carrier.conic().is_some() {
        use geom_brep::curve_face::{Crossings, Pose};
        let answer = geom_brep::curve_face::cross(&span, &surface, band);
        agree(&span, &answer)?;
        match answer {
            Ok(Crossings {
                pose: Pose::Apart, ..
            }) => return Ok(Examined::Clear),
            Ok(Crossings {
                pose: Pose::Lies(_),
                ..
            }) => {
                return in_plane(y, contacts);
            }
            answer if touch_at_end.is_none() => Some(span_verdict(
                (y, x_is.other(), face),
                &surface,
                &span,
                answer,
                band,
                (&no_nappe, &refused, &unstored, &beside),
            )?),
            _ => None,
        }
    } else {
        // A spline or a spiric: its endpoints' sides neither find
        // its crossings nor place them. A spline span is the curve ×
        // face table's ring-composite arm, read through the trim as
        // a line's and a conic's answers are. Under the one-sided
        // touch at an end the found crossings are the cover's to
        // contradict and are not placed; a window the face may
        // hold still refuses.
        let answer = spline_cross(
            (x, x_is, edge_key),
            (face, &surface),
            (
                carrier,
                match carrier {
                    geom::Curve3::Nurbs(net)
                        if {
                            let arm = geom_brep::curve_face::route(carrier.kind(), surface.kind());
                            arm.door == geom_brep::curve_face::Door::SplineComposite
                                && arm.implemented
                        } =>
                    {
                        Some(&**net)
                    }
                    _ => None,
                },
                (t0, t1),
            ),
            super::EdgeCarrierSite::PlanarCrossing,
            band,
        )?;
        agree(&span, &answer)?;
        if let Ok(geom_brep::curve_face::Crossings {
            pose: geom_brep::curve_face::Pose::Lies(_),
            ..
        }) = answer
        {
            return in_plane(y, contacts);
        }
        let answer = if touch_at_end.is_some() {
            answer.map_err(|refusal| geom_brep::curve_face::CrossRefusal {
                found: Vec::new(),
                ..refusal
            })
        } else {
            answer
        };
        let SplineRead { verdict, refusal } = if touch_at_end.is_some() && answer.is_ok() {
            SplineRead {
                verdict: SpanVerdict::NoInterior,
                refusal: None,
            }
        } else {
            spline_verdict(
                (x, x_is, edge_key),
                (y, face, &surface),
                (carrier, (t0, t1), named),
                answer,
                band,
                &AskedReading::raise,
            )?
        };
        if let Some(refusal) = refusal {
            return Err(refusal);
        }
        touch_at_end.is_none().then_some(verdict)
    };
    match verdict {
        // The one-sided cover's touch at an end: that end's row.
        None => {
            let Some((w, pw, on)) = touch_at_end else {
                return Err(BooleanError::ClassificationInvariant {
                    what: "planar lane: the one-sided touch lost its sides",
                });
            };
            let held = held_by(pw, on);
            let hit = vertex_on_face(x_is, y, w, held, face, contacts, band, tol)?;
            if hit && let Some(tr) = trace.as_deref_mut() {
                tr.accept_last();
            }
            Ok(Examined::of(hit))
        }
        Some(SpanVerdict::Pierce { t, p, at }) => {
            if let Some(tr) = trace.as_deref_mut() {
                tr.accept_last();
            }
            // Both pieces re-examine the SAME face: a conic meets a
            // plane twice, and the other crossing is found again
            // on its piece.
            split_at_crossing(
                worklist,
                (x, tips, x_is, edge_key, &edge),
                (y, face),
                (t, p, at),
                j,
                (lying_in, declared),
                contacts,
                band,
                tol,
            )?;
            Ok(Examined::Split)
        }
        // No crossing inside the span lands in the face: endpoint
        // processing only.
        Some(SpanVerdict::NoInterior | SpanVerdict::Elsewhere | SpanVerdict::OffFace) => {
            let mut hit = false;
            for end in [(u, pu), (v, pv)] {
                hit |= read_on_plane(
                    (x, x_is, tips),
                    y,
                    end,
                    (face, &plane),
                    declared,
                    &read,
                    contacts,
                    band,
                    tol,
                )?;
            }
            if hit && let Some(tr) = trace {
                tr.accept_last();
            }
            Ok(Examined::of(hit))
        }
        // `Lies` was read off the answer above, and a line's or a conic's
        // `Apart`. No other curve's comes: a spline has none against a plane
        // but its pieces' meetings, and a spiric, which may be shown clear of
        // one, is refused before it is read ([`spline_cross`]). The plane's
        // reading answers neither an apex nor a frontier (`plane_refused`
        // refuses where the face may hold a window).
        Some(
            SpanVerdict::Miss
            | SpanVerdict::LiesOn
            | SpanVerdict::Unsettled
            | SpanVerdict::BesideTrim(_)
            | SpanVerdict::AtApex,
        ) => Err(BooleanError::ClassificationInvariant {
            what: "the planar lane read a class its answer was checked against",
        }),
    }
}

/// **Splits `edge` of `x` at a crossing of `face` placed in its trim**
/// (the planar lane's [`SpanVerdict::Pierce`]): at `t` and its point `p`,
/// standing on the face as `at` says. The new vertex is recorded against
/// the face, the edge or the vertex it stands on, and the two pieces are
/// read and requeued from face index `next_face`. Returns the new vertex
/// and the piece split off past it (the edge keeps the piece before it).
///
/// # Errors
///
/// The split's, the partner split's, and the requeue's.
#[allow(clippy::too_many_arguments)] // one parameter per named duty (worklist, edge, partner, crossing, requeue, sinks, band, tol)
fn split_at_crossing<T: Decide + crate::props::AtRestPolicy>(
    worklist: &mut std::collections::VecDeque<Pending>,
    (x, tips, x_is, edge_key, edge): (
        &mut Body<T>,
        &SlitTips,
        Operand,
        EdgeKey,
        &crate::entity::Edge,
    ),
    (y, face): (&mut Body<T>, FaceKey),
    (t, p, at): (T, Point3<T>, StandsOn),
    next_face: usize,
    (lying_in, declared): (&[Lying], &super::GluedPairs<T>),
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<(VertexKey, EdgeKey), BooleanError> {
    let (w, child) = match at {
        StandsOn::In(by) => {
            let (w, child) =
                split_at(x, x_is, edge_key, t, super::Cell::Face(face), tol, contacts)?;
            push_minted_in(contacts, x_is, w, face, by);
            (w, child)
        }
        StandsOn::OnEdge(ey, on) => {
            let (w, child) = split_at(x, x_is, edge_key, t, super::Cell::Edge(ey), tol, contacts)?;
            let wy = split_other_at_point(
                y,
                x_is.other(),
                ey,
                (p, None, on.and_then(|on| on.near)),
                super::Cell::Edge(edge_key),
                band,
                tol,
                contacts,
            )?;
            push_vv(contacts, x_is, w, wy, on);
            (w, child)
        }
        StandsOn::OnVertex(vy, on) => {
            let (w, child) = split_logged_pieces(
                x,
                x_is,
                edge_key,
                t,
                Some(y.resolve_vertex_point(vy, crate::live::Proven)),
                super::Cell::Vertex(vy),
                tol,
                contacts,
            )?;
            push_vv(contacts, x_is, w, vy, on);
            (w, child)
        }
    };
    if x.edge_vertices(child).map(|(start, _)| start) != Some(w) {
        return Err(BooleanError::ClassificationInvariant {
            what: "a split's second child does not start at the vertex it minted",
        });
    }
    read_then_requeue(
        worklist,
        (x, tips, x_is, edge_key, edge),
        y,
        w,
        next_face,
        lying_in,
        declared,
        contacts,
        band,
        tol,
    )?;
    Ok((w, child))
}

/// An edge end: the vertex and its point.
type End<T> = (VertexKey, Point3<T>);

/// An edge's two ends ([`Body::edge_vertices`]) with their points.
fn edge_ends<T: Decide>(x: &Body<T>, edge: EdgeKey) -> Result<(End<T>, End<T>), BooleanError> {
    let end = |vk| -> Option<End<T>> { Some((vk, *x.get_point(x.get_vertex(vk)?.point)?)) };
    x.edge_vertices(edge)
        .and_then(|(a, b)| Some((end(a)?, end(b)?)))
        .ok_or(BooleanError::ClassificationInvariant {
            what: "edge endpoints unresolvable",
        })
}

/// **The reduction sweep, both directions** (D9: A's edges first),
/// then the deferred touches settled on what both directions split
/// ([`settle_deferred`]) and the pieces of every line edge lying in a
/// face recorded ([`settle_in_face`]). Every boolean driver sweeps through
/// here, with each operand's slit tips read at rest
/// ([`crate::sector_shape::SlitTips`]).
///
/// `T: Decide + Bounds` is the driver seam [`sweep_direction`] carries
/// (the face tree reads brackets): this forwards to it and adds no
/// bracket read of its own.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the one driver every boolean sweeps
// through; forwards to sweep_direction and reads no bracket of its own
#[allow(clippy::too_many_arguments)] // the two directions' knobs and traces, side by side
pub(super) fn sweep_and_settle<T: Decide + Bounds + crate::props::AtRestPolicy>(
    (a, b): (&mut Body<T>, &mut Body<T>),
    [a_tips, b_tips]: &[SlitTips; 2],
    declared: &super::GluedPairs<T>,
    contacts: &mut ContactAcc,
    band: Band,
    strategy: SweepStrategy,
    [ab_knobs, ba_knobs]: [&SweepKnobs<'_>; 2],
    [mut ab_trace, mut ba_trace]: [Option<&mut SweepPairs<(EdgeKey, FaceKey)>>; 2],
    tol: Tol,
) -> Result<(), BooleanError> {
    let mut deferred = Vec::new();
    // Both directions read one axis set, taken when the first curved
    // face is met.
    let axes = crate::separating::OperandAxes::new();
    sweep_direction(
        (a, a_tips),
        b,
        Operand::A,
        declared,
        contacts,
        band,
        strategy,
        ab_knobs,
        ab_trace.as_deref_mut(),
        &mut deferred,
        &axes,
        tol,
    )?;
    sweep_direction(
        (b, b_tips),
        a,
        Operand::B,
        declared,
        contacts,
        band,
        strategy,
        ba_knobs,
        ba_trace.as_deref_mut(),
        &mut deferred,
        &axes,
        tol,
    )?;
    settle_deferred(
        a,
        b,
        deferred,
        declared,
        contacts,
        band,
        [ab_trace, ba_trace],
        tol,
    )?;
    settle_in_face([a, b], contacts, band)
}

/// The vertices bounding `face` of `body`, outer loop and rings, for a
/// face the contact record names ([`crate::live::FaceView::boundary`]).
fn face_vertices<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> std::collections::BTreeSet<VertexKey> {
    body.proven_face(face)
        .boundary()
        .map(|member| member.vertex())
        .collect()
}

/// A fragment of a line edge read on a face's carrier by its ends: the
/// line lane's in a planar face's plane ([`LyingIn::Plane`]), or
/// [`curved_face_arm`]'s on a curved face ([`LyingIn::Curved`]); named
/// as it stood when read: `fragment`, before every split from `mark` on.
/// Its pieces are what those splits made of it ([`super::Mints::pieces_since`]),
/// so each piece's ends are the fragment's ends or vertices those splits
/// minted: by this edge's own sweep, which reads the vertex against
/// `face` as it reads the ends (`lying_in`), or by the other operand's
/// sweep at a vertex of its own ([`split_other_at_point`]), which ties
/// the two and reads nothing against `face`.
#[derive(Debug, Clone, Copy)]
struct InFace {
    /// The place of the pair that read it ([`REDUCE_EDGE_FACES`]).
    place: [usize; 2],
    x_is: Operand,
    fragment: EdgeKey,
    mark: super::SplitMark,
    face: FaceKey,
}

/// **Records each piece of a line edge lying in a face that the face
/// holds** (D1: every pair whose interiors meet is recorded, an
/// edge lying in a face included), once both directions have split the
/// edge.
///
/// A piece lies in a plane as the fragment's ends do. On a curved face its
/// ends leave open whether it does, so its carrier is read against the
/// surface ([`super::slit::carrier_on_surface`]), and one off it lies in no
/// face. The curved arm's cover is what leaves it open: a plane tangent to
/// a torus along a circle covers a chord of that circle too, both its ends
/// on the torus and nothing between ([`curved_face_arm`]'s `(Zero, Zero)`).
///
/// A piece's interior meets the face's where an end is recorded inside
/// the face; failing that, for a piece in a plane whose midpoint lies
/// within the band of its own end, where it leaves a corner of the face
/// into the face ([`held_at_corners`]); failing that, where its midpoint
/// is inside ([`contfp_decided`]; on a curved face
/// [`crate::contain::placement_on_carrier`]); and where the midpoint is in
/// the band of the face's boundary, at the corners again. A piece along the face's boundary is a touch of
/// two edges, which the classification records. Each record cites the
/// records that placed the piece's own two ends on the face
/// ([`ContactAcc::placed_on`]): it states no point a second time.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where the containment door cannot place a
/// midpoint ([`esc`]), or whether a piece lies on a curved face is in
/// band; [`BooleanError::CurvedBooleanUnsupported`] where a curved face's
/// trim places no midpoint; [`BooleanError::ClassificationInvariant`] where a
/// piece the face holds ends at a vertex no record places on the face, or
/// at one tied to two vertices bounding it, or where an edge bounding the
/// face no longer resolves ([`held_at_corners`]).
fn settle_in_face<T: crate::props::AtRestPolicy>(
    [a, b]: [&Body<T>; 2],
    contacts: &mut ContactAcc,
    band: Band,
) -> Result<(), BooleanError> {
    let lies = core::mem::take(&mut contacts.in_face);
    for x_is in Operand::BOTH {
        mark_search(SETTLE_IN_FACE);
        for lie in lies.iter().filter(|lie| lie.x_is == x_is) {
            try_candidate(SETTLE_IN_FACE, lie.place, || {
                settle_pieces([a, b], lie, contacts, band).map(|read| (read, ()))
            })?;
        }
    }
    Ok(())
}

/// [`settle_in_face`] of the pieces of one fragment: whether the face
/// holds any, unread where any piece's carrier was not read against the
/// face's, whatever the others say.
///
/// # Errors
///
/// As [`settle_in_face`].
fn settle_pieces<T: crate::props::AtRestPolicy>(
    [a, b]: [&Body<T>; 2],
    lie: &InFace,
    contacts: &mut ContactAcc,
    band: Band,
) -> Result<CandidateRead, BooleanError> {
    let (x, y) = match lie.x_is {
        Operand::A => (a, b),
        Operand::B => (b, a),
    };
    let (mut any, mut unread) = (false, false);
    // The contact record names the face, so its walk proves it first
    // and panics on a stale one; the plane's `None` is then a face
    // that is not planar.
    let bounding = face_vertices(y, lie.face);
    let plane = crate::face_normal::face_plane(y, lie.face);
    let pieces = contacts
        .splits
        .pieces_since(lie.x_is, lie.fragment, lie.mark)
        .0;
    for piece in pieces {
        let edge = x.edge(piece).ok_or(BooleanError::ClassificationInvariant {
            what: "a piece of an edge lying in a face vanished",
        })?;
        if plane.is_none() {
            // No operation is known to reach an `Off` or an `EndOnly` here:
            // the crossing layer refuses a face whose edge is a chord of its
            // tangent circle first. `settle_in_face_rows` holds the read.
            let curve = certified(edge)?;
            let on = super::slit::carrier_on_surface(
                y,
                curve.carrier(),
                curve.params(),
                lie.face,
                band,
            )?;
            match on {
                super::slit::Placed::On(_) => {}
                super::slit::Placed::Off | super::slit::Placed::EndOnly => continue,
                super::slit::Placed::Unread(_) => {
                    unread = true;
                    continue;
                }
            }
        }
        let ((w0, p0), (w1, p1)) = edge_ends(x, piece)?;
        // The corner of the face an end is tied to (`Some(None)` where
        // it is tied to none); `None` where it is tied to two, a slit,
        // which the corner read leaves to the midpoint.
        let corner = |w| {
            let mut ties = contacts
                .ties(lie.x_is, w, &bounding)
                .map(|c| match lie.x_is {
                    Operand::A => c.b,
                    Operand::B => c.a,
                });
            match (ties.next(), ties.next()) {
                (t, None) => Some(t),
                _ => None,
            }
        };
        let mid = p0.mid(p1);
        // Where the piece leaves a corner of the face.
        let corners = || {
            if plane.is_none() {
                return Ok(None);
            }
            let (Some(c0), Some(c1)) = (corner(w0), corner(w1)) else {
                return Ok(None);
            };
            held_at_corners(y, lie.face, [(c0, p0, p1), (c1, p1, p0)], band)
        };
        // A midpoint within the band of the piece's own end is no
        // witness (the guard compares it with the end, where the
        // refusing read compares it with the face's corner, up to a
        // zero band away): such a piece reads at its corners first.
        let at_corners = || {
            if beside_its_end(mid, p0, band) {
                corners()
            } else {
                Ok(None)
            }
        };
        let at_midpoint = || -> Result<bool, BooleanError> {
            let refused = |e| esc(e, lie.x_is.other(), lie.face);
            let at = match &plane {
                Some(plane) => {
                    // question-mark: not-a-search — every piece is recorded or passed over by its own reading.
                    contfp_decided(y, lie.face, plane.normal, mid, band)
                        .map_err(refused)?
                        .0
                }
                // question-mark: not-a-search — settle_in_face: each piece the
                // face holds is recorded, so none waits on another.
                None => curved_midpoint(y, (lie.x_is.other(), lie.face), mid, band)?,
            };
            Ok(matches!(at, FaceContainment::In))
        };
        let held = [w0, w1]
            .into_iter()
            .any(|w| contacts.rests_in(lie.x_is, w, lie.face))
            || piece_held(at_corners, at_midpoint, corners)?;
        if !held {
            continue;
        }
        let placed = |w| {
            contacts
                .placed_on(lie.x_is, w, lie.face, &bounding)?
                .cloned()
                .ok_or(BooleanError::ClassificationInvariant {
                    what: "a piece a face holds ends at a vertex no record places on the face",
                })
        };
        any = true;
        let cites = placed(w0)?.union(&placed(w1)?);
        contacts.ef(
            lie.x_is,
            EfContact {
                edge: piece,
                face: lie.face,
            },
            cites,
        );
    }
    // An unread piece may leave nothing else on the record, so one the face
    // holds beside it does not speak for it.
    Ok(match (any, unread) {
        (_, true) => CandidateRead::Unread,
        (true, false) => CandidateRead::Stands,
        (false, false) => CandidateRead::Clear,
    })
}

/// **Whether a piece's midpoint is shown in the band of its end**, which is
/// when a corner speaks for the piece ([`settle_in_face`]). Shown, not
/// merely undecided: a box whose distance runs past the band has members
/// that part the two points, and those are read at the midpoint.
fn beside_its_end<T: Decide>(mid: Point3<T>, end: Point3<T>, band: Band) -> bool {
    super::one_vertex_at(ReduceUnraisedRead::PieceMidpointAtEnd, mid, end, band)
        .is_err_and(|gap| gap.erased().in_band())
}

/// **Whether a face holds a piece lying in it** ([`settle_in_face`]), one
/// question of the reader door (`PieceHeldRead::Held`): the corners the
/// piece leaves where its midpoint is in the band of its end, then, where
/// they say nothing, its midpoint, then the corners of any piece: one
/// longer than the band crosses a face so narrow there that its midpoint is
/// in the band of a side. A box can leave a corner undecided that its
/// members read, so the record holds the answer and not which gave it.
///
/// # Errors
///
/// A corner's fault, or the midpoint's refusal.
fn piece_held(
    at_corners: impl FnOnce() -> Result<Option<bool>, BooleanError>,
    at_midpoint: impl FnOnce() -> Result<bool, BooleanError>,
    corners: impl FnOnce() -> Result<Option<bool>, BooleanError>,
) -> Result<bool, BooleanError> {
    enum Reading<C, M, D> {
        Corners(C),
        Midpoint(M),
        Across(D),
    }
    let read = geom_core::k_stats::read_in_turn_with(
        PieceHeldRead::Held,
        [
            Reading::Corners(at_corners),
            Reading::Midpoint(at_midpoint),
            Reading::Across(corners),
        ],
        |reading, _| match reading {
            Reading::Corners(read) => {
                let held = geom_core::k_stats::step(
                    "one corner speaks for the whole piece, whatever the other left undecided; and \
                     that the midpoint is in the band of its end is why the corner is asked, at \
                     every member",
                    read,
                    |read| matches!(read, Ok(Some(_))),
                )?;
                Ok::<_, BooleanError>(held.map(Answered::<bool, ()>::bare).ok_or(Ended {
                    ending: AttemptEnd::Unread,
                    report: None,
                }))
            }
            Reading::Midpoint(read) => Ok(read().map(Answered::bare).map_err(|refusal| Ended {
                ending: AttemptEnd::Unread,
                report: Some(refusal),
            })),
            Reading::Across(read) => Ok(read()?.map(Answered::bare).ok_or(Ended {
                ending: AttemptEnd::Unread,
                report: None,
            })),
        },
    )?;
    match read {
        Ok(held) => Ok(held.answer),
        Err(unanswered) => {
            // reader_door: refusal — no reading answered: the midpoint's refusal is handed on
            let mut reports = unanswered.into_attempts().into_iter();
            match reports.find_map(|(_, report)| report) {
                Some(refusal) => Err(refusal),
                None => unreachable!("the midpoint ends with its refusal"),
            }
        }
    }
}

/// Where curved face `face` of `y`, operand `y_is`, holds `mid`, the
/// midpoint of a line piece on its carrier ([`settle_in_face`]).
fn curved_midpoint<T: geom_brep::ScalarLanes>(
    y: &Body<T>,
    (y_is, face): (Operand, FaceKey),
    mid: Point3<T>,
    band: Band,
) -> Result<FaceContainment, BooleanError> {
    use crate::contain::CurvedPlacement;
    let held = crate::held::Held::settled(mid);
    match crate::contain::placement_on_carrier(y, face, held, band) {
        Ok((CurvedPlacement::Trim(Some(at)), ..)) => Ok(at),
        Ok((CurvedPlacement::Trim(None), ..)) => Err(BooleanError::CurvedBooleanUnsupported {
            operand: y_is,
            face,
            kind: y.proven_face(face).expect_described().kind(),
        }),
        Ok((CurvedPlacement::OffCarrier, ..)) => Err(BooleanError::ClassificationInvariant {
            what: "the midpoint of a line read on a curved face's carrier is off it",
        }),
        Err(e) => Err(esc(e, y_is, face)),
    }
}

/// **Whether `face` holds a line piece lying in its plane, read where
/// the piece leaves a corner of the face** ([`settle_in_face`], for a
/// piece whose midpoint lies within the band of its own end, and one whose
/// midpoint the face does not place). Each end
/// `(corner, at, to)` tied to a corner of the face reads the corner's
/// shape at its two boundary chords ([`sector_shape`], the one home of
/// a corner's convex, reflex and straight rungs and of their metering
/// arm), then the piece's germ `to − at` against it
/// ([`germ_in_corner`]). The sweep split the piece at every crossing of
/// the face's boundary it decided, so one germ speaks for its whole
/// interior; the germ is read over the whole piece. A germ along a boundary chord is not
/// held: the piece is a touch of two edges, which the classification
/// records.
///
/// `None`, and the midpoint reads the piece, where no end is tied, a
/// corner has other than one line edge in and one out, the corner's
/// shape refuses (a boundary that folds back on itself, a spike), a
/// sign falls in band, or the two ends disagree: a crossing within the
/// band that the sweep did not split could part them.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where a boundary edge does
/// not resolve.
fn held_at_corners<T: Decide>(
    y: &Body<T>,
    face: FaceKey,
    ends: [(Option<VertexKey>, Point3<T>, Point3<T>); 2],
    band: Band,
) -> Result<Option<bool>, BooleanError> {
    let Some(normal) = crate::face_normal::face_outward_normal(y, face) else {
        return Ok(None);
    };
    let edges = y.proven_face(face).edges();
    let point = |v| y.resolve_vertex_point(v, crate::live::Proven);
    // How far a line edge of the face reaches from its end `from`, and
    // which way it leaves it; `None` for a curved edge.
    let leaves = |e: &crate::live::FaceEdge, from: VertexKey| -> Result<_, BooleanError> {
        let edge = y
            .edge(e.edge)
            .ok_or(BooleanError::ClassificationInvariant {
                what: "an edge bounding a face does not resolve",
            })?;
        let out = if e.ends[0] == from { e.half } else { e.mate };
        let line = matches!(certified(edge)?.carrier(), geom::Curve3::Line(_));
        let base = point(from);
        // cover-reader: two-sided — a line edge's reach from a face's corner is the arm of the corner's convexity (geom_brep::sector_shape), read once on a line, where the cover is the reach itself: a looser cover lengthens the arm and reads the corner's turn definite sooner
        Ok(line
            .then(|| crate::cover::departure_reach(y, edge, base))
            .flatten()
            .zip(crate::straight_edge::heading(y, out)))
    };
    let mut read = None;
    for (corner, at, to) in ends {
        let Some(corner) = corner else { continue };
        let mut ins = edges.iter().filter(|e| e.ends[1] == corner);
        let mut outs = edges.iter().filter(|e| e.ends[0] == corner);
        let (Some(e_in), None, Some(e_out), None) =
            (ins.next(), ins.next(), outs.next(), outs.next())
        else {
            continue;
        };
        // The interior sweeps counter-clockwise about the outward normal
        // from the chord out (CCW-first) to the chord back along the
        // edge in (CCW-last).
        let (Some((own_reach, own)), Some((next_reach, next))) =
            (leaves(e_in, corner)?, leaves(e_out, corner)?)
        else {
            continue;
        };
        let arm = geom_brep::sector_shape::CornerArm::of(own_reach, next_reach);
        let Ok(shape) = sector_shape((own, next), arm, normal, false, band) else {
            continue;
        };
        let Some(held) = germ_in_corner(&shape, normal.vec(), to - at, band) else {
            continue;
        };
        match read {
            Some(earlier) if earlier != held => return Ok(None),
            _ => read = Some(held),
        }
    }
    Ok(read)
}

/// **Whether `germ` leaves a corner of shape `shape` into its interior**
/// ([`held_at_corners`]), about the face's outward normal `n`: strictly
/// inside a convex corner, or inside either convex half of one
/// [`sector_shape`] subdivided, or along its subdividing direction. A
/// direction strictly inside both bounds of a corner so subdivided is in it,
/// and that is asked first: a germ is not left unread for lying in band of
/// the subdividing direction, which is no edge of the face. Each
/// sign is the germ's offset from a unit bound toward the bound's left
/// (`ReduceUnraisedRead::InPlaneCornerSide`), over the germ's own length. `None`
/// where a sign the answer rests on falls in band.
fn germ_in_corner<T: Decide>(
    shape: &SectorShape<T>,
    n: Vec3<T>,
    germ: Vec3<T>,
    band: Band,
) -> Option<bool> {
    let read = |along: Vec3<T>| {
        geom_core::k_stats::decide_reported(
            ReduceUnraisedRead::InPlaneCornerSide,
            Margin::of(along.dot(germ)),
            band,
        )
        .ok()
        .map(|d| d.sign)
    };
    let left_of = |bound: Vec3<T>| read(n.cross(bound));
    // Strictly inside the convex corner from `first` counter-clockwise
    // to `last`: left of the first bound and right of the last.
    let within = |first: Vec3<T>, last: Vec3<T>| match (left_of(first), left_of(last)) {
        (Some(Sign::Positive), Some(Sign::Negative)) => Some(true),
        (Some(Sign::Zero | Sign::Negative), _) | (_, Some(Sign::Zero | Sign::Positive)) => {
            Some(false)
        }
        _ => None,
    };
    let (next, own) = (shape.unit_next.get(), shape.unit_own.get());
    let Some(d) = shape.bisector.map(geom_core::UnitVec3::get) else {
        return within(next, own);
    };
    if within(next, own) == Some(true) {
        return Some(true);
    }
    let halves = [within(next, d), within(d, own)];
    if halves.contains(&Some(true)) {
        return Some(true);
    }
    if left_of(d) == Some(Sign::Zero) {
        return read(d).map(|s| s == Sign::Positive);
    }
    (halves == [Some(false); 2]).then_some(false)
}

/// A covered edge × curved-face pair whose touch lies inside the edge
/// ([`CurvedEvent::Deferred`]), deferred until both sweep directions
/// have run.
#[derive(Debug)]
pub(super) struct DeferredTouch {
    /// The operand the edge belongs to.
    x_is: Operand,
    /// The edge as it was read; a split keeps this key on its leading
    /// fragment.
    edge: EdgeKey,
    /// The edge's far end, `start(he_minus)`, where its fragments stop.
    end: VertexKey,
    /// The other operand's curved face.
    face: FaceKey,
    /// The typed frontier the pair answers if its fragments do not
    /// settle it.
    refusal: BooleanError,
}

/// **Settles the deferred touches on the edges' fragments**, after both
/// sweep directions have run.
///
/// Which operand's edges are swept first decides only which vertices
/// exist when a pair is read, and settling the deferred pairs last is
/// what makes that order immaterial to whether a covered touch is seen:
/// a touch inside an edge of one operand very often sits at a vertex of
/// the other (a fillet's tangent point, where its flat wall ends), and
/// that vertex splits the edge only when the other direction reaches
/// it. What settling adds is the ACCEPTANCE: the touch's records are
/// the other direction's (its vertex on this edge), and settling is
/// what licenses the pair once that vertex has put the touch at a
/// fragment's end, where the deferring direction had to refuse.
///
/// Each fragment, walked from the deferred key along `he_plus` to the
/// edge's far end, is read again by [`curved_face_arm`] against the
/// deferred face, and is written to its direction's trace as the sweep
/// writes one: examined, and accepted where the arm accepts. A fragment that clears or records is
/// done; one whose touch is still inside it, or that the arm reads as a
/// crossing, answers the pair's typed frontier. So does a pair nothing
/// split, read again exactly as it was deferred.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: rides the sweep's seam to
// face_reading::face_crossings; reads no bracket of its own
#[allow(clippy::too_many_arguments)]
pub(super) fn settle_deferred<T: Decide + Bounds + crate::props::AtRestPolicy>(
    a: &mut Body<T>,
    b: &mut Body<T>,
    deferred: Vec<DeferredTouch>,
    declared: &super::GluedPairs<T>,
    contacts: &mut ContactAcc,
    band: Band,
    mut traces: [Option<&mut SweepPairs<(EdgeKey, FaceKey)>>; 2],
    tol: Tol,
) -> Result<(), BooleanError> {
    for d in deferred {
        let (x, y, trace): (&Body<T>, &mut Body<T>, _) = match d.x_is {
            Operand::A => (&*a, &mut *b, traces[0].as_deref_mut()),
            Operand::B => (&*b, &mut *a, traces[1].as_deref_mut()),
        };
        let mut trace = trace;
        let mut fragment = d.edge;
        // A fragment per pass; the walk ends at the deferred edge's far
        // end within one pass per edge of `x`.
        let mut reached = false;
        for _ in 0..x.edges().count() {
            let edge =
                x.get_edge(fragment)
                    .cloned()
                    .ok_or(BooleanError::ClassificationInvariant {
                        what: "a deferred edge's fragment vanished",
                    })?;
            let (_, (v, _)) = edge_ends(x, fragment)?;
            if let Some(tr) = trace.as_deref_mut() {
                tr.examine((fragment, d.face));
            }
            let event = curved_face_arm(
                x,
                y,
                d.x_is,
                x.proven_edge(fragment),
                d.face,
                declared,
                contacts,
                band,
                tol,
            )?;
            // question-mark: not-a-search — settle_deferred's fragment walk: the fragment's own
            // event, which every later step of the pair needs.
            match settled_on_locus(event, (x, d.x_is, fragment), (y, d.face), declared, band)? {
                CurvedEvent::Deferred | CurvedEvent::Pierce { .. } => return Err(d.refusal),
                event => {
                    if event.holds() == PairHolds::SharesAPoint
                        && let Some(tr) = trace.as_deref_mut()
                    {
                        tr.accept_last();
                    }
                }
            }
            if v == d.end {
                reached = true;
                break;
            }
            // A split leaves its trailing child's `he_plus` next after
            // the parent's, starting at the minted vertex.
            let next_key = x.get_half_edge(edge.he_plus).map(|he| he.next);
            let next = next_key.and_then(|k| Some((k, x.get_half_edge(k)?)));
            let Some((next_key, next)) = next else {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a deferred edge's fragment chain is unresolvable",
                });
            };
            let leads = x.get_edge(next.edge).map(|e| e.he_plus) == Some(next_key);
            if next.start != v || !leads {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a deferred edge's fragments do not chain",
                });
            }
            fragment = next.edge;
        }
        if !reached {
            return Err(BooleanError::ClassificationInvariant {
                what: "a deferred edge's fragments do not reach its far end",
            });
        }
    }
    Ok(())
}

/// **A deferral the glue's locus settles**: `event`, the arm's answer
/// for `x`'s edge against `face`, unless it defers and the edge's touch
/// reads off the locus its parent was glued `Tangent` along
/// ([`touch_on_glued_locus`]).
///
/// # Errors
///
/// As [`touch_on_glued_locus`].
fn settled_on_locus<T: Decide + crate::props::AtRestPolicy>(
    event: CurvedEvent<T>,
    edge: (&Body<T>, Operand, EdgeKey),
    on: (&Body<T>, FaceKey),
    declared: &super::GluedPairs<T>,
    band: Band,
) -> Result<CurvedEvent<T>, BooleanError> {
    Ok(match event {
        CurvedEvent::Deferred => {
            touch_on_glued_locus(edge, on, declared, band)?.unwrap_or(CurvedEvent::Deferred)
        }
        event => event,
    })
}

/// **Where a covered edge touches `face`, read off the locus the glue
/// decided** (C7: the touch the glue already decided is not root-found
/// again). A parent face of the edge glued `Tangent` with `face` along a
/// locus ([`super::GluedPairs::tangent_locus`]) carries the edge on a
/// carrier that meets `face`'s on that locus alone, so the edge meets
/// `face`'s carrier exactly where it meets the locus. Those meetings are
/// read as two curves' ([`geom_brep::curve_pair::meet`]), the edge's
/// span against the locus over a window holding the edge's cover
/// ([`crate::tangent_line`]), and each one strictly inside the edge is placed
/// in `face`'s trim, every one before any is acted on. The first, in the
/// reader's order, that lands in the face or on its boundary is the
/// event: a [`CurvedEvent::Pierce`] the sweep splits the edge at and
/// records as it records any landing, its fragments read again against
/// `face` with the minted vertex as an end on the carrier. With every
/// meeting placed outside the face, the edge meets the face nowhere: no
/// event.
///
/// **The band.** Beside a tangent locus the two carriers part only to
/// second order, so the edge's residual against `face`'s carrier lies in
/// the zero band over a strip about the locus, not on the locus alone.
/// The arms defer a covered edge where their own reading of that
/// residual reaches the band somewhere inside it, and in one place where
/// it cannot read it: a crossing count that refuses (an escalation, or a
/// root door that does not settle) on an edge with no end on the carrier.
/// Either way, an edge they deferred that meets the locus nowhere is one
/// the locus does not place, within the strip off the line or unread, and
/// keeps its deferral, refusing typed as before.
///
/// `None`, keeping the caller's deferral, where no covering parent was
/// glued along a locus, where the meeting does not read (the edge running
/// along the locus, a meeting at an end of the edge, a refusal of the
/// meeting reader, an edge carrier with no window), where the edge meets
/// the locus nowhere, or where a landing is unplaced.
///
/// # Errors
///
/// [`first_landing`]'s.
fn touch_on_glued_locus<T: Decide + crate::props::AtRestPolicy>(
    (x, x_is, edge_key): (&Body<T>, Operand, EdgeKey),
    (y, face): (&Body<T>, FaceKey),
    declared: &super::GluedPairs<T>,
    band: Band,
) -> Result<Option<CurvedEvent<T>>, BooleanError> {
    let Some((_, locus)) = glued_locus((x, x_is, edge_key), face, declared) else {
        return Ok(None);
    };
    let view = x.proven_edge(edge_key);
    let curve = certified(view)?;
    let span = geom_brep::curve_pair::Span::new(curve.carrier(), curve.params());
    match span_on_locus(&span, (&locus, window(&locus, x, view)), band)? {
        // A meeting at an end is the end's own incidence, which the arms
        // read: the deferral stands, and the interior meetings read beside
        // it are dropped with it.
        LocusMeetings::Points(met) if met.ends.is_empty() && !met.inside.is_empty() => {
            first_landing(&met, (y, face), band)
        }
        LocusMeetings::Points(_) | LocusMeetings::Along | LocusMeetings::Unread => Ok(None),
    }
}

/// The parent face of an edge that was glued tangent with another, and the
/// curve it was glued along.
type GluedLocus<T> = (FaceKey, geom::Curve3<T>);

/// **The curve a parent face of an edge was glued tangent with `face` along**
/// ([`super::GluedPairs::tangent_locus`]), with that parent. The two carriers
/// meet on the curve alone, so the edge's meetings with it, read as two curves'
/// ([`span_on_locus`]), are its meetings with `face`'s carrier.
fn glued_locus<T: crate::props::AtRestPolicy>(
    (x, x_is, edge_key): (&Body<T>, Operand, EdgeKey),
    face: FaceKey,
    declared: &super::GluedPairs<T>,
) -> Option<GluedLocus<T>> {
    let edge = x.proven_edge(edge_key).record();
    covering_parents(x, x_is, edge, face, declared).find_map(|(f, _)| {
        let locus = declared.tangent_locus(x_is, f, x_is.other(), face)?;
        Some((f, locus))
    })
}

/// **Where a covered `x`'s edge, an end of it on `face`'s carrier (`on`),
/// touches `face` strictly inside itself**: a [`CurvedEvent::Pierce`] the
/// sweep splits the edge at, each fragment read again, or `None` where the
/// ends are the pair's whole incidence.
///
/// The touches are the edge's meetings with the curve the two carriers
/// are tangent along ([`glued_locus`]). Every one inside the edge is a
/// touch of its own, however near an end it stands: an end on the carrier
/// by the band may stand off that curve, and its own meeting then lies
/// beside it on the edge or just past it, which no reading here tells
/// apart.
///
/// The band can hold the edge where it meets the curve nowhere, so the
/// crossing reading `answer` ([`geom_brep::curve_face::cross()`]) is asked
/// for every stretch within the band of the carrier, and each has to be
/// accounted for: it holds an end that is on the carrier, or a meeting, or
/// it is off the face ([`super::face_reading::window_off_face`]).
///
/// One stretch may hold several near approaches, since a reading can run
/// them together. So an end or a meeting accounts for one only where the
/// edge comes near the curve once for each meeting, and once at most where
/// it has none ([`one_approach_a_meeting`]): every approach the edge holds
/// is then at a meeting inside it, or runs out through an end, which is on
/// the carrier. Elsewhere, and with no meetings read (of two faces tangent
/// along a rim they both end on, and of a junction whose carriers are not
/// shown to meet at its rim alone, [`off_the_rim`]), every stretch has to be off the face.
///
/// # Errors
///
/// `frontier`'s, where a stretch is not accounted for, whether it holds an
/// end or its edge comes near once a meeting is undecided, the edge is in band
/// of the carrier over its whole length and not along the curve, a
/// crossing is read, which the cover rules out, or a touch is not placed in
/// the face's trim. [`first_landing`]'s, or a ball's escalation;
/// [`BooleanError::ClassificationInvariant`] for a reading's fault.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: rides the sweep's seam to
// face_reading::window_off_face; reads no bracket of its own
#[allow(clippy::too_many_arguments)]
fn touch_inside<T: Decide + Bounds + crate::props::AtRestPolicy>(
    (x, x_is, edge_key): (&Body<T>, Operand, EdgeKey),
    (y, face, surface): (&Body<T>, FaceKey, &geom::Surface<T>),
    on: [bool; 2],
    answer: &CrossAnswer<T>,
    declared: &super::GluedPairs<T>,
    band: Band,
    frontier: impl Fn() -> BooleanError,
) -> Result<Option<CurvedEvent<T>>, BooleanError> {
    use geom_brep::curve_face::{Crossings, MeetingKind, OnSpan, Pose};
    let view = x.proven_edge(edge_key);
    let curve = certified(view)?;
    let (t0, t1) = curve.params();
    let span = geom_brep::curve_pair::Span::new(curve.carrier(), (t0, t1));
    let glued = glued_locus((x, x_is, edge_key), face, declared);
    let touches = match &glued {
        None => None,
        Some((on, locus)) => {
            match span_on_locus(&span, (locus, window(locus, x, view)), band)? {
                // The edge lies on the carrier, and touches it at no point
                // apart from its ends.
                LocusMeetings::Along => return Ok(None),
                LocusMeetings::Points(met) => Some((*on, locus, met)),
                LocusMeetings::Unread => None,
            }
        }
    };
    let mut stretches = Vec::new();
    let meetings = match answer {
        Ok(Crossings {
            pose: Pose::Lies(_) | Pose::Through(_),
            ..
        }) => return Err(frontier()),
        Ok(found) => &found.meetings,
        Err(refusal) => {
            for w in &refusal.windows {
                if let Some(what) = w.why.fault() {
                    return Err(BooleanError::ClassificationInvariant { what });
                }
                stretches.push(w.window);
            }
            &refusal.found
        }
    };
    for m in meetings {
        match (m.kind, m.on_span) {
            (MeetingKind::Touch { arc }, _) => stretches.push(arc),
            (MeetingKind::Cross, OnSpan::End(_) | OnSpan::Joined { .. }) => {}
            (MeetingKind::Cross, OnSpan::Inside) => return Err(frontier()),
        }
    }
    // Whether the stretch holds the parameter: an order the scalar cannot
    // tell places nothing.
    let holds = |(lo, hi): (T, T), t: T| -> Result<bool, BooleanError> {
        let past = |s: T, t: T| {
            geom_core::k_stats::param_order(ReduceUnraisedRead::TouchInStretch, s, t)
                .map(|sign| sign == Sign::Positive)
                .map_err(|_| frontier())
        };
        Ok(!past(lo, t)? && !past(t, hi)?)
    };
    // Whether the stretch holds the edge's end at `t`, read as a length: a
    // touch's arc can run out past the end, and a stretch read to the end
    // itself has that end's parameter, which an enclosure cannot order
    // against itself.
    let speed = geom::carrier_speed::speed_sup(curve.carrier());
    let holds_end = |(lo, hi): (T, T), t: T| -> Result<bool, BooleanError> {
        let short = |by: T| {
            geom_core::k_stats::decide(
                ReduceUnraisedRead::StretchToEnd,
                Margin::metered_sup(by, speed),
                band,
            )
            .map(|sign| sign == Sign::Positive)
            .map_err(|_| frontier())
        };
        Ok(!short(lo - t)? && !short(t - hi)?)
    };
    for stretch in stretches {
        let mut held = (on[0] && holds_end(stretch, t0)?) || (on[1] && holds_end(stretch, t1)?);
        for &(t, _) in touches.iter().flat_map(|(_, _, met)| &met.inside) {
            held |= holds(stretch, t)?;
        }
        let accounted = match &touches {
            Some((on, locus, _)) if held => {
                let on = x.proven_face(*on).expect_described();
                one_approach_a_meeting(curve.carrier(), on, locus, band).map_err(|_| frontier())?
            }
            _ => false,
        };
        if !accounted
            && !super::face_reading::window_off_face(y, face, surface, &span, stretch, band)?
        {
            return Err(frontier());
        }
    }
    let Some((_, _, met)) = &touches else {
        return Ok(None);
    };
    match first_landing(met, (y, face), band)? {
        Some(CurvedEvent::None) => Ok(None),
        Some(event) => Ok(Some(event)),
        None => Err(frontier()),
    }
}

/// **What an edge of `x` meets of `face` where a parent of it was glued to
/// `face` a junction, and the two carriers meet at the rim alone**
/// ([`super::JunctionRim::alone`]): the edge lies on its parent's carrier, so it
/// meets `face`'s where it meets the rim's circle, however near it runs beside.
/// Clear of the circle between its ends, it has its ends on the rim for its whole
/// incidence, and each is placed in `face`'s trim as any end on its carrier is
/// ([`covered_ends`]). `None` where no parent answers: its crossing reading does.
///
/// **An end on either parent's rim is on the rim**, so both are asked
/// ([`crate::tangent_line::ask_rims`]). Exactly they say one thing, but beside
/// a rim the carriers part to second order, so a vertex within the zero of all
/// three may be on one rim and `√ε` off the other: neither parent speaks for the
/// other. Over a box where one is left open the crossing reading answers past
/// it, and the name that the ladder leaves splits the leaf.
///
/// # Errors
///
/// [`covered_ends`]'s, the curve reading's fault, and
/// [`BooleanError::ClassificationInvariant`] where the parents answer with
/// opposite sides, since the edge is on both.
#[allow(clippy::too_many_arguments)]
fn off_the_rim<T: Decide + crate::props::AtRestPolicy>(
    (x, x_is, edge_key, edge): (&Body<T>, Operand, EdgeKey, &crate::entity::Edge),
    (y, face, surface): (&mut Body<T>, FaceKey, &geom::Surface<T>),
    ends: [End<T>; 2],
    declared: &super::GluedPairs<T>,
    contacts: &mut ContactAcc,
    (band, tol): (Band, Tol),
    frontier: impl Fn() -> BooleanError,
) -> Result<Option<CurvedEvent<T>>, BooleanError> {
    use geom_brep::curve_pair::SpanEnd;
    let curve = certified(x.proven_edge(edge_key))?;
    let span = geom_brep::curve_pair::Span::new(curve.carrier(), curve.params());
    // A place is known to a face with no side.
    let rims = covering_parents(x, x_is, edge, face, declared).filter_map(|(f, cover)| {
        let rim = declared.junction(x_is, f, x_is.other(), face)?.alone()?;
        Some((rim, cover))
    });
    let mut on_the_rim = Vec::new();
    let unread = super::CoverSide::Unread;
    let answered = crate::tangent_line::ask_rims(
        &span,
        rims,
        band,
        |cover, inside, ends| {
            Ok(inside.is_empty().then(|| {
                on_the_rim.extend_from_slice(ends);
                cover
            }))
        },
        |one, other| one == other || *one == unread || *other == unread,
        || BooleanError::ClassificationInvariant {
            what: "an edge's two faces, each on one side of one face but at a rim, are on \
                   opposite sides of it",
        },
    )?;
    if answered.is_none() {
        return Ok(None);
    }
    let [start, stop] = ends;
    let on_it = |at, end| on_the_rim.contains(&at).then_some(end);
    covered_ends(
        x_is,
        (y, face, surface),
        [on_it(SpanEnd::Start, start), on_it(SpanEnd::Stop, stop)],
        // The rim is within the zero of both carriers, so an end on it stands
        // far short of a decided side of `face`'s.
        |_| false,
        |which| edge_face_read(x, x_is, edge, face, declared, which),
        (true, |_, _| Ok(None)),
        contacts,
        (band, tol),
        frontier,
    )
    .map(Some)
}

/// **A covered arc's ends, each read by its own side** of `face`'s carrier
/// (`VertexFaceRead::Covered`), `None` for one that is known to be off it, which
/// is no event: on it, the end is placed in the trim; off it on
/// a side a cover certifies (`admitted`), it is no event; off it on the other
/// is a crossing the cover rules out, the frontier's. Between the two, once
/// which ends are on the carrier is known and before either is placed, what the
/// arc touches strictly `inside` itself is asked, and answers where it finds
/// something. `clear` says that the arc is certified clear of the face's
/// boundary between its ends ([`Placement::declared`]).
///
/// # Errors
///
/// `frontier`'s, for an end off on the other side or placed nowhere; an end's
/// side in band, as the declaration (`read`) has it; `inside`'s and a
/// placement's.
#[allow(clippy::too_many_arguments)]
fn covered_ends<T: Decide + crate::props::AtRestPolicy>(
    x_is: Operand,
    (y, face, surface): (&mut Body<T>, FaceKey, &geom::Surface<T>),
    ends: [Option<End<T>>; 2],
    admitted: impl Fn(Sign) -> bool,
    read: impl Fn(Coincide) -> DeclarationRead,
    (clear, inside): (
        bool,
        impl FnOnce(&Body<T>, [bool; 2]) -> Result<Option<CurvedEvent<T>>, BooleanError>,
    ),
    contacts: &mut ContactAcc,
    (band, tol): (Band, Tol),
    frontier: impl Fn() -> BooleanError,
) -> Result<CurvedEvent<T>, BooleanError> {
    let mut on = [None, None];
    for (slot, end) in on.iter_mut().zip(ends) {
        let Some((_, p)) = end else { continue };
        let side = geom_core::k_stats::decide_reported(
            VertexFaceRead::Covered,
            Margin::of(geom_brep::implicit_residual(surface, p)),
            band,
        )
        .map_err(|undecided| BooleanError::reading(undecided, &read))?;
        match side.sign {
            Sign::Zero => *slot = Some(side.margin),
            sign if admitted(sign) => {}
            Sign::Positive | Sign::Negative => return Err(frontier()),
        }
    }
    if let Some(event) = inside(y, on.map(|end| end.is_some()))? {
        return Ok(event);
    }
    let mut placed = [None, None];
    for (slot, (end, on)) in placed.iter_mut().zip(ends.into_iter().zip(on)) {
        if let (Some((w, p)), Some(margin)) = (end, on) {
            *slot = Some(vertex_on_curved_face(
                x_is, y, w, p, face, margin, contacts, band, tol,
            )?);
        }
    }
    let on = OnCurved {
        rule: MintedRule::Declared {
            interior_clear: clear,
        },
        side: VertexFaceRead::Covered,
    };
    Placement::declared(placed, clear)
        .map(|event| event.lying(on))
        .ok_or_else(frontier)
}

/// Whether an edge on `carrier`, on a surface `on` tangent to another
/// along `locus`, comes near `locus` once for each time it meets
/// it, and once at most where it meets it nowhere.
///
/// - A line does. Across a straight `locus` its offset is linear, and so
///   is its height over a circle's plane where the surface is one of
///   revolution. In the plane of the circle its distance from the centre
///   is convex, so it meets the circle on both sides of its nearest point
///   or comes near at that point alone.
/// - A circle or an ellipse does against a line. In a plane its offset
///   from the line is a sinusoid: that rises and falls once, so it
///   vanishes twice or its size has one least value. Round a cylinder or a
///   cone its azimuth passes the line once a turn.
/// - It does against a circle on a cylinder, a sphere or a cone, which the
///   circle runs round. Its height over the circle's plane is a sinusoid,
///   and how far a point of the surface is from the circle, along the
///   meridian, grows with its height on either side.
/// - A circle round a torus's tube does against a circle about the torus's
///   axis. Its plane holds the axis, so the nearest point of `locus` to any
///   of it is the one it crosses `locus` at, and the chord to that point
///   grows with the angle round the tube, on either side, to the far side.
/// - In the circle's own plane an ellipse does not: it can come near the
///   circle on two sides and meet it on one. No conic there is said to, nor
///   any other one on a torus, where the distance along the meridian does
///   not grow with the height all the way.
///
/// # Errors
///
/// Whether a circle on a torus runs round its tube, undecided.
fn one_approach_a_meeting<T: Decide>(
    carrier: &geom::Curve3<T>,
    on: &geom::Surface<T>,
    locus: &geom::Curve3<T>,
    band: Band,
) -> Result<bool, geom_core::decision::Escalation<ReduceUnraisedRead>> {
    use geom::Surface::{Cone, Cylinder, Sphere};
    match carrier {
        geom::Curve3::Line(..) => Ok(true),
        geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..)
            if locus.as_line().is_some()
                || matches!(on, Cylinder { .. } | Sphere { .. } | Cone { .. }) =>
        {
            Ok(true)
        }
        geom::Curve3::Circle(tube) => round_the_tube(tube, on, locus, band),
        _ => Ok(false),
    }
}

/// Whether `tube` is a circle round the tube of the torus `on` that it
/// lies on, and `locus` a circle about the torus's axis: the one's axis
/// square to the torus's and the other's along it, each lean as far as it
/// moves its circle's points, read together.
///
/// # Errors
///
/// That reading, undecided.
fn round_the_tube<T: Decide>(
    tube: &geom::Circle<T>,
    on: &geom::Surface<T>,
    locus: &geom::Curve3<T>,
    band: Band,
) -> Result<bool, geom_core::decision::Escalation<ReduceUnraisedRead>> {
    let geom::Curve3::Circle(about) = locus else {
        return Ok(false);
    };
    let (geom::Surface::Torus { .. }, Some(axis)) = (on, on.axis_line()) else {
        return Ok(false);
    };
    let axis = axis.dir.get();
    let lean = tube.axis().dot(axis).abs() * tube.radius()
        + about.axis().cross(axis).norm() * about.radius();
    geom_core::k_stats::decide(ReduceUnraisedRead::RoundTheTube, Margin::of(lean), band)
        .map(|sign| sign == Sign::Zero)
}

/// **The event of an edge's touches on the glued locus**, each at its
/// parameter and point, in the reader's order: every one is placed in
/// `face`'s trim before any is acted on, and the first that lands in the
/// face or on its boundary is a [`CurvedEvent::Pierce`];
/// [`CurvedEvent::None`] where every one lands outside it. `None` where a
/// landing is unplaced.
///
/// **Over a box the face is asked of every place a member's own touch can
/// be** ([`LocusPoints::asked`]). No earlier reading of `face`'s boundary holds
/// the box for this one ([`Interior::Unseen`]).
///
/// **The place handed on is the one found**, and it is good for every member:
/// it is within the band's zero of the edge and of the curve at each, so the
/// split certifies both halves against it.
///
/// # Errors
///
/// A landing's escalation ([`landing`]), or the touch's own where it is not
/// decided where on the edge the members' are.
fn first_landing<T: Decide + crate::props::AtRestPolicy>(
    touches: &LocusPoints<'_, T>,
    (y, face): (&Body<T>, FaceKey),
    band: Band,
) -> Result<Option<CurvedEvent<T>>, BooleanError> {
    let asked = touches.asked(band, |own| {
        let (_, own) = own.map_err(|open| AskedReading::of_touch_place(open).raise())?;
        landing(y, face, own, band)
    });
    let mut event = CurvedEvent::None;
    let placed: Vec<_> = asked.collect::<Result<_, BooleanError>>()?;
    for (&(t, m), at) in touches.inside.iter().zip(placed).rev() {
        event = match at {
            Landing::Out => event,
            Landing::Unplaced => return Ok(None),
            Landing::At(at, on) => CurvedEvent::Pierce {
                t,
                p: m.point,
                at: StandsOn::landed(at, on, MintedBy::Touch)?,
                plane: None,
                chart: None,
                on_edge: None,
                node: None,
            },
        };
    }
    Ok(Some(event))
}

/// The one-sided covers an edge's parent faces hold against `face`
/// ([`super::GluedPairs::cover`]), one per covering parent.
fn edge_covers<T: crate::props::AtRestPolicy>(
    x: &Body<T>,
    x_is: Operand,
    edge: &crate::entity::Edge,
    face: FaceKey,
    declared: &super::GluedPairs<T>,
) -> Vec<super::CoverSide> {
    covering_parents(x, x_is, edge, face, declared)
        .map(|(_, cover)| cover)
        .collect()
}

/// An edge's parent faces that hold a one-sided cover against `face`,
/// each with its cover ([`super::GluedPairs::cover`]); a seam's one face, once.
fn covering_parents<'a, T: crate::props::AtRestPolicy>(
    x: &'a Body<T>,
    x_is: Operand,
    edge: &crate::entity::Edge,
    face: FaceKey,
    declared: &'a super::GluedPairs<T>,
) -> impl Iterator<Item = (FaceKey, super::CoverSide)> + 'a {
    let (one, other) = (
        x.face_of_half_edge(edge.he_plus),
        x.face_of_half_edge(edge.he_minus),
    );
    [one, other.filter(|_| other != one)]
        .into_iter()
        .flatten()
        .filter_map(move |f| Some((f, declared.cover(x_is, f, x_is.other(), face)?)))
}

/// **The window past the `end` of `edge`, at its point `p`, that lies on a
/// junction's rim**: where a parent face `P` of `edge` and `face` were
/// glued a junction on a rim (both end on it, leaving it on opposite
/// sides), and the end is decided on that rim inside the stretch the
/// junction was glued over, the end's root on `face`'s carrier is the
/// junction's, and [`junction_end_window`] reads the window past it.
/// `None` where no such junction holds the end, or the carrier lies on the
/// surface.
///
/// The end is the caller's to name, and its point `p` is read off the edge
/// here: the carrier runs from the edge's first vertex to its second
/// ([`crate::entity::Edge`]). A closed edge is so read past each of its
/// ends, which are one point, and where it has no window it says so by a
/// gap of its own ([`super::JunctionEndGap::Closed`]).
///
/// # Errors
///
/// [`BooleanError::JunctionEndUnread`] where the door has no lane or no
/// window; [`BooleanError::CurvedPierceEscalated`] where a reading is in
/// band.
#[allow(clippy::too_many_arguments)]
fn junction_window<T: Decide + crate::props::AtRestPolicy>(
    (x, x_is, edge_key, edge): (&Body<T>, Operand, EdgeKey, &crate::entity::Edge),
    (y, face): (&Body<T>, FaceKey),
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    span: (T, T),
    end: geom_brep::curve_pair::SpanEnd,
    declared: &super::GluedPairs<T>,
    band: Band,
) -> Result<Option<geom_brep::curve_face::end_root::EndWindow<T>>, BooleanError> {
    use geom_brep::curve_pair::SpanEnd;
    let ((first, p0), (last, p1)) = edge_ends(x, edge_key)?;
    let p = match end {
        SpanEnd::Start => p0,
        SpanEnd::Stop => p1,
    };
    let refused = |why| match why {
        // One end of a closed edge leaves the rim the other way from the
        // other, so turning the parts opens no window.
        JunctionEndUnsettled::Gap(super::JunctionEndGap::Window) if first == last => {
            BooleanError::JunctionEndUnread {
                operand: x_is,
                face,
                edge: edge_key,
                gap: super::JunctionEndGap::Closed,
            }
        }
        JunctionEndUnsettled::Gap(gap) => BooleanError::JunctionEndUnread {
            operand: x_is,
            face,
            edge: edge_key,
            gap,
        },
        JunctionEndUnsettled::OnRim(refusal) => {
            circle_refusal(AskedReading::of_rim_end(refusal), |asked| {
                asked.at(x_is, face, edge_key)
            })
        }
        JunctionEndUnsettled::InBand(asked) => asked.at(x_is, face, edge_key),
    };
    let mut held = None;
    for parent in [
        x.face_of_half_edge(edge.he_plus),
        x.face_of_half_edge(edge.he_minus),
    ]
    .into_iter()
    .flatten()
    {
        let Some((rim, touch)) = declared
            .junction(x_is, parent, x_is.other(), face)
            .and_then(|glued| Some((glued.rim()?, &glued.touch)))
        else {
            continue;
        };
        let on = junction_end_held(rim, touch, p, band).map_err(refused)?;
        match end_on_touch(on, || face_corner_within_pi(y, face, p, rim.radius(), band)) {
            Ok(None) => continue,
            Ok(Some(sign)) => {
                held = Some((parent, rim, sign));
                break;
            }
            Err(gap) => return Err(refused(JunctionEndUnsettled::Gap(gap))),
        }
    }
    let Some((parent, rim, a_rides)) = held else {
        return Ok(None);
    };
    // The touch records A's riding half-edge; B's runs it the other way.
    let rides = match x_is {
        Operand::A => a_rides,
        Operand::B => a_rides.flip(),
    };
    let p_face = x
        .face(parent)
        .ok_or(BooleanError::ClassificationInvariant {
            what: "a junction's glued face does not resolve",
        })?;
    let normal =
        geom_brep::implicit_outward_normal(p_face.expect_described(), p_face.sense(), p).vec();
    let question = JunctionEnd {
        carrier,
        span,
        end,
        p,
        surface,
        rim,
        normal,
        rides,
    };
    let Some(window) = junction_end_window(&question, band).map_err(refused)? else {
        return Ok(None);
    };
    if !junction_end_boundary_clear(y, face, &question, window.spread, band)? {
        return Err(refused(JunctionEndUnsettled::Gap(
            super::JunctionEndGap::NearBoundary,
        )));
    }
    Ok(Some(window))
}

/// **Whether an edge of the target face leaving the end holds the
/// target's own side of the rim within the spread**: one of its ends
/// decided at the end (`ReduceUnraisedRead::JunctionBoundaryAtEnd`); out to arc
/// `NEAR_PIECE·σ`, by its carrier's top speed and its bend there, the side margin
/// read with its departure toward the target (`JunctionRead::Side`, under
/// its premises); past that, its carrier's distance floor clearing `σ`
/// (`ReduceUnraisedRead::JunctionBoundaryClear`).
fn leaves_on_its_side<T: Decide>(
    q: &JunctionEnd<'_, T>,
    conormal: Vec3<T>,
    (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    spread: T,
    band: Band,
) -> bool {
    let (rim, p) = (q.rim, q.p);

    let at_end = |t: T| {
        geom_core::k_stats::decide(
            ReduceUnraisedRead::JunctionBoundaryAtEnd,
            Margin::of((carrier.eval(t) - p).norm()),
            band,
        ) == Ok(Sign::Zero)
    };
    let (t_end, t_far, forward) = if at_end(t0) {
        (t0, t1, true)
    } else if at_end(t1) {
        (t1, t0, false)
    } else {
        return false;
    };
    // Every kind's, a spline's proved at each scalar: a plane's cut of a torus
    // that misses its hole is a fitted one.
    let Some(speed) = geom::carrier_speed::ProvedSpeed::of(carrier) else {
        return false;
    };
    let toward = if forward { T::one() } else { -T::one() };
    let near = spread * T::from_f64(NEAR_PIECE);
    let split = t_end + toward * near / speed.sup().get();
    let bend =
        geom::carrier_speed::curvature_hi_over(carrier, (t_end.min(split), t_end.max(split)));
    let reach = geom_brep::one_sheet_radius(q.surface, p, near);
    let (_, d) = carrier.ders1(t_end);
    let into = -(d * toward).normalize().dot(conormal);
    let held = junction_side_premises(near, rim.radius(), reach)
        && junction_side(into, bend, rim.radius(), near, band) == Ok(Sign::Positive);
    // Proved, and not what is left where a rest is not proved: a speed with no
    // finite bound puts `split` nowhere.
    let none_left = matches!(
        geom_core::k_stats::prove(
            ReduceUnraisedRead::JunctionBoundarySplit,
            Margin::sign_of((t_far - split) * toward),
        ),
        Ok(Sign::Zero | Sign::Negative)
    );
    let rest = if forward {
        (split, t_far)
    } else {
        (t_far, split)
    };
    held && (none_left
        || super::carrier_touch::arc_clear_of_ball(carrier, rest, p, spread, band) == Some(true))
}

/// How far along an edge leaving the end, in spreads, its own side is
/// read before its carrier's distance floor takes over: far enough that
/// the floor of the rest clears the spread on a gently bent edge, near
/// enough that the side's premises hold at the belt's widest spread.
const NEAR_PIECE: f64 = 1.25;

/// **Whether `face` is bounded within `spread` of the end by the rim
/// alone, or by edges leaving the end on its own side**
/// (`ReduceUnraisedRead::JunctionBoundaryClear`), asked of every window: the side
/// reading places the roots of the edge on `face`'s carrier inside the
/// spread off `face` only where nothing but the rim bounds `face` on the
/// edge's side within the spread.
///
/// - An edge of `face` whose circle is decided the rim
///   ([`crate::rim_wedge::circle_is_rim`], to second order the reading
///   the glue found the rim by) is the rim's: the side margin already charges the rim's
///   offset. One in band is not, and is read as any other edge.
/// - An edge leaving the end (one of its ends decided at it,
///   `ReduceUnraisedRead::JunctionBoundaryAtEnd`) is read in two pieces, by its
///   carrier's top speed and bend. Out to arc `NEAR_PIECE·σ` it holds `face`'s own side of the rim, the
///   side margin read with its departure toward `face`
///   (`JunctionRead::Side`, under its premises), so `face`'s
///   corner there lies away from the edge's side. Past that, its
///   carrier's distance floor clears `σ`.
/// - Any other edge is read by its carrier's distance floor
///   ([`super::carrier_touch::arc_clear_of_ball`]), and a lone vertex by
///   its distance.
///
/// Anything not decided clear is near.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for an edge with no
/// certified carrier, or a ride along no direction.
fn junction_end_boundary_clear<T: Decide>(
    y: &Body<T>,
    face: FaceKey,
    q: &JunctionEnd<'_, T>,
    spread: T,
    band: Band,
) -> Result<bool, BooleanError> {
    use geom_core::ladder::{Answering, Climb, Rung, climb};
    // `junction_end_window` read a window only under a ride with a side.
    let conormal = junction_conormal(q).ok_or(BooleanError::ClassificationInvariant {
        what: "a junction end's window was read under a ride along no direction",
    })?;
    let (rim, p) = (q.rim, q.p);
    let past = |gap: T| {
        geom_core::k_stats::decide(
            ReduceUnraisedRead::JunctionBoundaryClear,
            Margin::of(gap - spread),
            band,
        ) == Ok(Sign::Positive)
    };
    // Every boundary member clear, an identity: any member not clear
    // answers `false`, whatever an earlier member read ([`climb`],
    // [`Answering::Any`]).
    //
    // any-climb: proof — decided-members: no reading answers past a
    // kept rung here. Every member's reading is a decided `bool` (a
    // reading in band is not clear, and answers), and the one error is a
    // torn carrier record, which no later member supersedes.
    let not_clear = climb(Answering::Any, y.proven_face(face).boundary(), |member| {
        let clear = match member {
            crate::live::BoundaryMember::Isolated { point, .. } => Ok(past((point - p).norm())),
            crate::live::BoundaryMember::Edge { edge, .. } => certified(edge).map(|curve| {
                let (carrier, span) = (curve.carrier(), curve.params());
                carrier.as_circle().is_some_and(|&circle| {
                    crate::rim_wedge::circle_is_rim(circle, rim, band) == Ok(true)
                }) || leaves_on_its_side(q, conormal, (carrier, span), spread, band)
                    || super::carrier_touch::arc_clear_of_ball(carrier, span, p, spread, band)
                        == Some(true)
            }),
        };
        Rung::holds(clear.map(|c| !c), (), BooleanError::refusal)
    });
    match not_clear {
        Climb::Answered { answer, .. } => answer.map(|()| false),
        Climb::Undecided(e) => Err(e),
        Climb::Passed => Ok(true),
    }
}

/// **Whether an end on a junction's rim is read, and the side the
/// touch's A rides it with**, from where it lies against the touch
/// ([`junction_end_held`]): off it, not read; where two stretches meet
/// ridden opposite ways, refused; where the touch stops, read only at a
/// corner of the other face `corner` decides within π, else refused; on
/// a stretch, read.
///
/// # Errors
///
/// The gap that refuses the end.
fn end_on_touch(
    on: crate::rim_wedge::OnTouch,
    corner: impl FnOnce() -> Result<bool, geom_core::Indeterminate>,
) -> Result<Option<Sign>, super::JunctionEndGap> {
    match on {
        crate::rim_wedge::OnTouch::Off => Ok(None),
        crate::rim_wedge::OnTouch::Opposed => Err(super::JunctionEndGap::OpposedStretches),
        crate::rim_wedge::OnTouch::Inside { sign, stops } => {
            if stops && corner() != Ok(true) {
                return Err(super::JunctionEndGap::ReflexCorner);
            }
            Ok(Some(sign))
        }
    }
}

/// **Whether `face`'s corner at `p` is no wider than π**
/// (`ReduceUnraisedRead::JunctionCorner`), in its own surface: the turn from the
/// half-edge leaving the vertex at `p` to the edge arriving there, about
/// `face`'s outward normal (its interior lies left of each half-edge),
/// levered at `lever`. A left turn is a corner within π, and so is no
/// turn with the two going opposite ways (`face`'s boundary straight
/// through `p`); a right turn is reflex, and no turn with the two going
/// the same way is a cusp, both false. Where no vertex of `face` lies at
/// `p` its boundary runs straight through it: true.
///
/// # Errors
///
/// The first reading in band.
fn face_corner_within_pi<T: Decide>(
    y: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
    lever: T,
    band: Band,
) -> Result<bool, geom_core::Indeterminate> {
    let Some(view) = y.face(face) else {
        return Ok(false);
    };
    let normal = geom_brep::implicit_outward_normal(view.expect_described(), view.sense(), p).vec();
    for (_, members, _) in view.boundary_by_loop() {
        let n = members.len();
        for i in 0..n {
            let at_p = |q: Point3<T>| {
                geom_core::k_stats::decide(
                    ReduceUnraisedRead::JunctionCornerVertex,
                    Margin::of((q - p).norm()),
                    band,
                )
                .map(|s| s == Sign::Zero)
            };
            // A lone vertex of `face` at `p`: `face` holds the whole
            // neighbourhood round it, no corner within π.
            let (he, half) = match &members[i] {
                crate::live::BoundaryMember::Isolated { point, .. } => {
                    if at_p(*point).map_err(Escalation::erased)? {
                        return Ok(false);
                    }
                    continue;
                }
                crate::live::BoundaryMember::Edge { he, half, .. } => (he, half),
            };
            let Some(at) = y.get_vertex(half.start).and_then(|v| y.get_point(v.point)) else {
                return Ok(false);
            };
            if !at_p(*at).map_err(Escalation::erased)? {
                continue;
            }
            // A cycle's members are its half-edges, each loop's own.
            let prev = match &members[(i + n - 1) % n] {
                crate::live::BoundaryMember::Edge { he, .. } => he,
                // loop-discard: audited — the discarded variant refuses by name — a cycle's members
                // are its half-edges, so the member before one in its loop is never a lone vertex,
                // and if it were the corner reads not within π and the end refuses ReflexCorner
                crate::live::BoundaryMember::Isolated { .. } => return Ok(false),
            };
            let Some(record) = y.get_half_edge(*prev).and_then(|h| y.get_edge(h.edge)) else {
                return Ok(false);
            };
            let back_he = if record.he_plus == *prev {
                record.he_minus
            } else {
                record.he_plus
            };
            let (Ok(out), Ok(back)) = (
                crate::star::Departure::of(y, half.start, *he),
                crate::star::Departure::of(y, half.start, back_he),
            ) else {
                return Ok(false);
            };
            return corner_within_pi(out.dir().get(), back.dir().get(), normal, lever, band);
        }
    }
    Ok(true)
}

/// [`face_corner_within_pi`]'s turn: from `out`, the unit direction
/// leaving the vertex, to `back`, the arriving edge's unit direction away
/// from it, about the face's outward `normal`.
///
/// # Errors
///
/// The turn's or the straightness's reading in band.
fn corner_within_pi<T: Decide>(
    out: Vec3<T>,
    back: Vec3<T>,
    normal: Vec3<T>,
    lever: T,
    band: Band,
) -> Result<bool, geom_core::Indeterminate> {
    let turn = out.cross(back).dot(normal);
    Ok(
        match geom_core::k_stats::decide(
            ReduceUnraisedRead::JunctionCorner,
            Margin::of(turn * lever),
            band,
        )
        .map_err(Escalation::erased)?
        {
            Sign::Positive => true,
            Sign::Negative => false,
            Sign::Zero => {
                geom_core::k_stats::decide(
                    ReduceUnraisedRead::JunctionCornerStraight,
                    Margin::of(out.dot(back) * lever),
                    band,
                )
                .map_err(Escalation::erased)?
                    == Sign::Negative
            }
        },
    )
}

/// **Whether `p` lies on a junction's rim, inside the stretch it was
/// glued over** ([`crate::rim_wedge::on_rim`], then the touch's own reading,
/// [`crate::rim_wedge::Touch::holds`]): `Off` where `p` is decided off
/// the rim or the touch, and `Opposed` where two stretches meeting at `p`
/// are ridden opposite ways, which names no side and refuses the window.
///
/// **An end where the touch stops** is read only at a corner of `face`
/// no wider than π ([`face_corner_within_pi`], in [`junction_window`]).
/// There `face`'s boundary turns off the rim, and `face`'s interior
/// starts on its own side of its riding edge; within π of it, `face`
/// lies in the closed half-plane on its own side of the rim's tangent,
/// so a root of the spread standing beyond the band on `P`'s side is off
/// it, as along the touch. A reflex corner (where `face` holds the rim on
/// past the touch: its departures read only the pieces both faces hold)
/// covers a sector on `P`'s side, and refuses
/// ([`super::JunctionEndGap::ReflexCorner`]).
///
/// # Errors
///
/// The first reading in band.
fn junction_end_held<T: geom::StoresFoot>(
    rim: crate::rim_wedge::Rim<T>,
    touch: &crate::rim_wedge::Touch<T>,
    p: Point3<T>,
    band: Band,
) -> Result<crate::rim_wedge::OnTouch, JunctionEndUnsettled> {
    if crate::rim_wedge::on_rim(rim, p, band).map_err(JunctionEndUnsettled::OnRim)? {
        touch.holds(p, band).map_err(JunctionEndUnsettled::asked)
    } else {
        Ok(crate::rim_wedge::OnTouch::Off)
    }
}

/// An edge's end on a junction's rim, as [`junction_end_window`] reads
/// it: the edge's carrier and span, which end of it `p` is, the other
/// face's surface, the rim, the outward normal of the edge's own face
/// `P` at `p`, and the sign `P`'s riding half-edge runs the rim with.
struct JunctionEnd<'a, T: geom_core::Real> {
    carrier: &'a geom::Curve3<T>,
    span: (T, T),
    end: geom_brep::curve_pair::SpanEnd,
    p: Point3<T>,
    surface: &'a geom::Surface<T>,
    rim: crate::rim_wedge::Rim<T>,
    normal: Vec3<T>,
    rides: Sign,
}

/// Why a junction's end read no window.
#[derive(Debug, PartialEq)]
enum JunctionEndUnsettled {
    /// What the reading does not cover ([`super::JunctionEndGap`]).
    Gap(super::JunctionEndGap),
    /// Whether the end is on the rim's circle, refused.
    OnRim(geom::CarrierRefusal),
    /// A reading in band, and the question it is asked of.
    InBand(AskedReading),
}

impl JunctionEndUnsettled {
    /// An undecided reading, under the question its own key names.
    fn asked<D: super::refusal_routes::OneQuestion>(e: Escalation<D>) -> Self {
        Self::InBand(AskedReading::of(e))
    }
}

/// **The window past a junction's end, and the side its spread lies
/// on.** The end-root door ([`geom_brep::curve_face::end_root`]) factors
/// the end's root and certifies the window past it; its roots inside the
/// spread, within `σ` of the end along the edge, are not.
///
/// **The side.** `P`'s face lies on one side of the rim, `face` on the
/// other (the junction's departures). So a root of the spread at `s` is
/// off `face` once the edge stands off the rim on `P`'s side beyond the
/// band. The edge leaves the rim with the
/// signed departure `d`, its unit tangent's component along `P`'s inward
/// conormal `ν = n_P × t_P` (the face's interior lies left of its riding
/// half-edge `t_P` about its outward normal `n_P`). Over arc length `s`
/// its component along `ν` is at least `d·s·(1 − (κ_e·s)²/6)` (a line's
/// `d·s`; a circle of curvature `κ_e` gives `d·sin(κ_e·s)/κ_e`), less its
/// own bend `κ_e·s²/2` toward `ν`'s negative and the rim's offset where it
/// reaches the same tangent coordinate, at most `R − √(R² − s²)`
/// ([`junction_side_premises`]). So the margin (`JunctionRead::Side`)
///
/// `g(σ) = d·σ·(1 − (κ_e·σ)²/6) − κ_e·σ²/2 − σ²/(R + √(R² − σ²))`
///
/// decided Positive is the side held at the spread's end, once the
/// premises it is read under are proven over `σ` (`ReduceUnraisedRead::JunctionReach`,
/// `ReduceUnraisedRead::JunctionRimReach`). `g` is concave in `σ` and zero at the end, so
/// it stays above the band over `[σ*, σ]`, `σ*` where `g` meets the
/// band's width `ε`.
///
/// **The margin carries no charge.** A root inside the spread lies ON
/// `face`'s carrier: what is asked of it is only its side of the rim,
/// which is the edge's own offset along the conormal, `g(s)`. The
/// end-root door's charge prices how far the carrier may stand from the
/// surface, not which side of the rim a point of it lies on, so it never
/// belongs in this margin, whatever the band's `K`.
///
/// **The two outward normals are aligned along the rim.** The glue
/// routes a junction only where the routing reads the π seam all round
/// (`RimRouting::Seam`: outward normals aligned); antiparallel normals
/// are a cusp, which no junction is glued on. So `n_P` is `face`'s
/// outward normal too at the rim, and `P`'s conormal names the side
/// `face` is not on.
///
/// **Below `σ*`** a root of the spread stands within the band of the
/// rim, which is `face`'s boundary: band-coincident with that boundary,
/// at most `σ*` along the edge from the vertex, and not necessarily at the
/// vertex. It is the touch the vertex's placement on `face` already
/// records (`vertex_on_curved_face`), and the band reads no crossing of
/// `face` there. `σ* ≈ ε/d` grows as the departure falls, which is why a
/// near-tangent end refuses rather than claim more.
///
/// # Errors
///
/// [`JunctionEndUnsettled`]: no lane for the kinds, no window, a side
/// premise not proven or a side not held
/// ([`super::JunctionEndGap::Window`]), or a reading in band.
fn junction_end_window<T: Decide>(
    q: &JunctionEnd<'_, T>,
    band: Band,
) -> Result<Option<geom_brep::curve_face::end_root::EndWindow<T>>, JunctionEndUnsettled> {
    use geom_brep::curve_face::end_root::{EndRootRefusal, end_window};
    use geom_brep::curve_pair::SpanEnd;
    let no_window = JunctionEndUnsettled::Gap(super::JunctionEndGap::Window);
    let no_lane = || {
        JunctionEndUnsettled::Gap(super::JunctionEndGap::NoLane {
            curve: q.carrier.kind(),
            surface: q.surface.kind(),
        })
    };
    // The kinds whose curvature the side reads; the door reads no other.
    let bend_e = match q.carrier {
        geom::Curve3::Line(_) | geom::Curve3::Circle(_) => {
            geom::carrier_speed::curvature_hi(q.carrier)
        }
        _ => return Err(no_lane()),
    };
    let window = match end_window(q.carrier, q.span, q.end, q.surface, band) {
        Ok(window) => window,
        Err(EndRootRefusal::LiesOn) => return Ok(None),
        Err(EndRootRefusal::NoLane) => return Err(no_lane()),
        Err(
            why
            @ (EndRootRefusal::Order(_) | EndRootRefusal::Spread(_) | EndRootRefusal::Window(_)),
        ) => {
            return Err(
                AskedReading::of_end_root(&why).map_or(no_window, JunctionEndUnsettled::InBand)
            );
        }
    };
    let (t_end, toward) = match q.end {
        SpanEnd::Start => (q.span.0, T::one()),
        SpanEnd::Stop => (q.span.1, -T::one()),
    };
    let (_, d) = q.carrier.ders1(t_end);
    let along = (d * toward).normalize();
    // A ride along no direction names no side.
    let Some(conormal) = junction_conormal(q) else {
        return Err(no_window);
    };
    let departure = along.dot(conormal);
    let reach = geom_brep::one_sheet_radius(q.surface, q.p, window.spread);
    if !junction_side_premises(window.spread, q.rim.radius(), reach) {
        return Err(no_window);
    }
    match junction_side(departure, bend_e, q.rim.radius(), window.spread, band) {
        Ok(Sign::Positive) => Ok(Some(window)),
        Ok(Sign::Zero | Sign::Negative) => Err(no_window),
        Err(e) => Err(JunctionEndUnsettled::asked(e)),
    }
}

/// The edge's own face's unit inward conormal at the end, `n_P × t_P`
/// with `t_P` the rim's tangent as `P`'s riding half-edge runs it; none
/// for a ride along no direction.
fn junction_conormal<T: Decide>(q: &JunctionEnd<'_, T>) -> Option<Vec3<T>> {
    let rim_tangent = q.rim.axis().get().cross(q.p - q.rim.center()).normalize();
    let ridden = match q.rides {
        Sign::Positive => rim_tangent,
        Sign::Negative => -rim_tangent,
        Sign::Zero => return None,
    };
    Some(q.normal.cross(ridden).normalize())
}

/// [`junction_end_window`]'s side margin `g(σ)` (`JunctionRead::Side`),
/// in metres: the signed `departure`'s lead over the spread, less the
/// edge's bend over it and the rim's offset where it reaches the spread's
/// tangent coordinate.
///
/// # Errors
///
/// The margin's in-band reading.
fn junction_side<T: Decide>(
    departure: T,
    bend_e: T,
    rim_radius: T,
    spread: T,
    band: Band,
) -> Result<Sign, Escalation<JunctionRead>> {
    let half = T::from_f64(0.5);
    let sixth = T::from_f64(1.0 / 6.0);
    let lead = departure * spread * (T::one() - (bend_e * spread).powi(2) * sixth);
    let rim = spread.powi(2) / (rim_radius + (rim_radius.powi(2) - spread.powi(2)).sqrt());
    let bent = bend_e * spread.powi(2) * half + rim;
    geom_core::k_stats::decide(JunctionRead::Side, Margin::of(lead - bent), band)
}

/// **The side's premises over the spread `σ`**, each proven: the other
/// face's carrier is one graph over the junction's tangent plane within
/// `σ` of the end (`ReduceUnraisedRead::JunctionReach`: `σ ≤ reach/2`, `reach` from
/// [`geom_brep::one_sheet_radius`]), and `σ` is short of the rim's radius
/// `R` (`ReduceUnraisedRead::JunctionRimReach`).
///
/// The projection along the normal at the end keeps every point's
/// offset along the conormal, so on that graph a root whose offset beats
/// the projected rim's at the root's own tangent coordinate `x ≤ σ` lies
/// on the edge's side of the rim within the carrier. The rim's points
/// within `σ < R` of the end lie on its near arc, where its offset at
/// tangent coordinate `x` is at most `R − √(R² − x²)`, rising in `x`:
/// [`junction_side`]'s rim term.
fn junction_side_premises<T: Decide>(spread: T, rim_radius: T, reach: T) -> bool {
    let proven = |name: ReduceUnraisedRead, m: T| {
        geom_core::k_stats::prove(name, Margin::sign_of(m)) == Ok(Sign::Positive)
    };
    proven(
        ReduceUnraisedRead::JunctionReach,
        reach * T::from_f64(0.5) - spread,
    ) && proven(ReduceUnraisedRead::JunctionRimReach, rim_radius - spread)
}

/// The rest of `[t0, t1]` past the window at `end`, which ends at `at`.
fn past_the_window<T: geom_core::Real>(
    (t0, t1): (T, T),
    end: geom_brep::curve_pair::SpanEnd,
    at: T,
) -> (T, T) {
    match end {
        geom_brep::curve_pair::SpanEnd::Start => (at, t1),
        geom_brep::curve_pair::SpanEnd::Stop => (t0, at),
    }
}

/// The curved-face sweep arm: endpoint sides come from the linearized
/// implicit residual; a definite miss is PROVEN — for a LINE carrier
/// against a cylinder or sphere the residual is convex (both-inside
/// means no wall crossing, both-outside clears through the span
/// minimum), against a torus or a cone the certified roots decide, and
/// for a CONIC carrier (a circle or an ellipse, `geom::Conic`) the arc
/// is posed against the face by [`geom_brep::curve_face::cross()`], whose
/// pose clears a definitely one-sided arc. What definitely MEETS the face is split by
/// kind, and the third paragraph below is the statement of record: a
/// LINE, a CIRCLE or an ELLIPSE carrier against a CYLINDER wall, a
/// SPHERE, a TORUS or a CONE is routed through the certified roots and
/// pierces; everything else — a tangency, a line parallel to a cone's
/// generator, an on-carrier edge beside a face not read distinct from
/// `face`, a trim with no verdict —
/// refuses typed at the named frontier door
/// ([`BooleanError::CurvedPierceUnsupported`]), and a root within the band
/// of a cone's apex that the root doors cannot place there (its spread
/// along the carrier past the band) at its own
/// ([`BooleanError::CrossingAtConeApex`]); a carrier through the apex
/// has its double root there, placed on the face's apex vertex. An in-band
/// clearance escalates (F6, the same margin's other half) — except an
/// uncovered conic's against one of those four kinds, where the
/// certified roots decide what the enclosures could not. Spiric and
/// NURBS carriers have no enclosure and refuse
/// ([`BooleanError::EdgeCarrierUnsupported`]) before any clearance test.
/// An end ON the carrier that lies on the rim of a junction its parent
/// face makes with `face` has that end's root factored and the window
/// past it certified first ([`junction_window`]), the rest of the span
/// left to the roots. Never a silent fallback.
///
/// **The carrier-identity rung** comes before any enclosure on a
/// CIRCLE carrier: an edge whose parent face is declared one carrier with
/// `face`, on a carrier the ladder calls the same, lies on `face`'s
/// carrier, so its clearance is zero by that certificate
/// ([`on_declared_shared_carrier`]).
///
/// **The one-sided cover rung** (C4's cover clause at the crossing
/// layer): a zero-clearance incidence whose edge has a parent face
/// whose carrier is CERTIFIED to lie in one closed side of `face`'s
/// ([`super::GluedPairs::one_sided`]) — by a verified `Rest` or
/// continuation (the edge bounds a face on the shared carrier, so it
/// lies ON that carrier) or a verified `Tangent` or junction (the
/// on-carrier locus IS the verified tangency: the ruling a tangent edge
/// realizes) — takes the planar sweep's
/// endpoint posture instead of the frontier door. A roots-lane
/// "tangent" verdict is a band decision and never a source, so a
/// graze within the band keeps the frontier. An edge with an end on the
/// carrier that may touch it again (a line against a torus or a cone,
/// any arc) is read for a touch strictly inside itself before its ends
/// are placed ([`touch_inside`]). The cover's own record is of
/// endpoints only, so a covered pair whose ends place nothing on the
/// face and which no enclosure or root set clears is deferred
/// ([`CurvedEvent::Deferred`]: a LINE against a wall or a sphere
/// whose roots do not settle, or a covered circle with no end on the
/// carrier, its interior unseen, [`Placement::declared`]'s rule) and
/// read again on the edge's fragments
/// once both sweep directions have run ([`settle_deferred`]), save one
/// touching the face's boundary where the two tangent sheets part,
/// which is split there ([`interior`]). Each
/// on-carrier endpoint is
/// classified through the boundary pre-pass rows
/// ([`crate::contain::curved_face_containment`] — the boundary walk,
/// and behind it the face's region), producing the same v-v record
/// family, or the v-f record when the region places the endpoint
/// strictly inside.
///
/// **Each on-carrier endpoint has three outcomes, not two**
/// ([`Placement`]). It is RECORDED; or the trim certifies it OUT of
/// this face, in which case it is eventless HERE and the pair's other
/// endpoint decides; or the door returns no verdict, which keeps the
/// typed frontier refusal. The middle case is a decision and not a
/// remainder: a shared carrier is covered by several faces per side, so
/// an endpoint outside THIS face's window is a site some sibling face
/// holds, and the sweep reaches that pair on its own visit.
///
/// **An edge lying ON the carrier is asked about its interior first**
/// ([`interior`]): where it crosses `face`'s boundary between
/// its ends — a shaft's seam ruling passing a full-turn bore's rim, a
/// rim arc passing the partner's seam ruling — the crossing is split
/// and recorded as a pierce landing on that boundary. With the interior
/// certified clear, a pair with both ends `Elsewhere` lies wholly
/// outside the face and is no event; without that certificate (a
/// `Tangent`-covered arc, which only touches the carrier) it still
/// refuses, since an overlap inside this face's window with both
/// endpoints beyond it would be an incidence this arm cannot see.
/// Of an edge off the carrier the answer is [`Interior::Unseen`] whether that
/// reading decided or not, and it holds nothing of where the edge touches the
/// face: a landing read off the glued locus asks that for itself
/// ([`first_landing`]).
///
/// UNDECLARED incidences unlock no RECORDING they did not already have
/// — the recording door only widens what a verified declaration
/// unlocks. Two undeclared arms do read the third outcome, and they
/// read it as SILENCE where the strict posture refused: a `NoInterior`
/// span — the MIXED-SIGN one (one endpoint ON the carrier, the other
/// definitely clear) and the `(Zero, Zero)` span with both ends on the
/// carrier — whose every ON endpoint is certified `Elsewhere` answers
/// NO EVENT on this face ([`Placement::undeclared_no_interior`]). That
/// is a claim of absence, and it rests on certificates, not on a
/// sibling face existing: the certified roots put every meeting of the
/// line with the carrier at a root, each interior root was placed
/// outside this face's trim, and each end was placed outside it too,
/// so the span meets this face nowhere. Where the ends' incidences live
/// — a pierce vertex interior to a sibling face, an operand's own
/// vertex on another face, or nowhere on this operand at all — is not
/// this pair's question.
///
/// **The pierce ring lane** (the definite-crossing half): a LINE edge
/// that definitely crosses a cylinder WALL, a SPHERE, a TORUS or a CONE
/// inside that face's trim is no longer the frontier. Its crossing
/// parameters are the same certified roots the ray lane has always
/// solved, read off the crossing reading
/// ([`geom_brep::curve_face::cross()`]): the quadratic on a wall and on
/// a sphere, the quartic on a torus, the cone's quadric form —
/// taken over the edge's own span instead of a ray's forward half; on
/// a torus or a cone the roots are consulted for every endpoint-sign
/// pattern, since the residual is not convex along a line and no
/// endpoint datum bounds a crossing between; the landing point is
/// placed by [`crate::contain::curved_face_containment`]; the
/// split/record triple is the planar conic lane's, verbatim. Still the
/// frontier is everything the roots do not cover: a TANGENCY (an
/// in-band discriminant, or a torus root count the quartic cannot
/// certify, is not a crossing at any order this lane sees), a line
/// parallel to a cone's generator, a root at a cone's apex, a root the
/// band cannot place, and a trim the chart door declines to express.
///
/// **A CIRCLE against a SPHERE, a CYLINDER, a TORUS or a CONE takes the
/// same arms as a line.** A circle or an ellipse against a sphere or a
/// cylinder wall has a degree-2 trigonometric polynomial for its
/// residual, in its eccentric anomaly, which one door decides
/// ([`geom_brep::curve_face::conic_quadric`]): a first harmonic wherever
/// its second harmonic is in the zero band (a circle against a sphere,
/// whose roots are in closed form, a circle square to a wall's axis, whose
/// roots are bisected), a quartic in the tangent half-angle otherwise.
/// Against a cone the same door reads the cone's quadric form, of degree
/// two along a conic: a carrier through the apex whole, its apex root
/// answered as the double root there, and a root beside the apex the band
/// cannot place refused.
/// Against a torus a circle's residual is of
/// degree two ([`geom_brep::curve_face::circle_torus`]) and an ellipse's of degree four
/// ([`geom_brep::curve_face::ellipse_torus`]). Every such door's
/// answer is the certified subdivision's, decided on the residual itself
/// ([`geom_brep::curve_face::circle_roots`]). A conic reaches those arms only from the
/// conic rung, after the enclosures failed to clear the arc, and never
/// through a one-sided cover arm — those rest on a line's separation
/// story.
///
/// A successful wall pierce reaches the join with a ring in the
/// pierced face, and the ring's chords take the arc the pierce germs'
/// directions name (`chord_join::Leave`).
///
/// **This lane WIDENS what an undeclared pair reaches, and the widening
/// is named here rather than left to be discovered.** Before it,
/// [`vertex_on_curved_face`] was reachable only behind the declared
/// cover; the new endpoint arms (`(Zero, definite)` and the
/// `(Zero, Zero)` chord) call it on UNDECLARED pairs too. That is not
/// the C8 gate reopening: C8 protects the claim that an on-carrier EDGE
/// is cosurface, and the arms below reach the endpoint treatment only
/// after the certified roots have proved there is no interior crossing.
/// The `(Zero, Zero)` arm takes an edge two ways. A chord it takes on
/// distinct certified roots, which exclude an edge lying on the carrier
/// (on a cylinder only rulings do, and a ruling answers `Constant`; on a
/// cone only generators do, which its lead rung leaves unanswered; no
/// line lies on a torus); what the door then does is point-in-face
/// containment on a chart, which is a trim question and not a gluing
/// one. An arc lying on the carrier (`LiesOn`) or a ruling (`Constant`
/// with both ends on it) it takes only when every parent is decided a
/// DIFFERENT carrier: a curve where two carriers meet, so it asks no
/// cosurface question either.
///
/// Returns what the caller must do about the pair — see
/// [`CurvedEvent`]. The split itself needs `&mut x` and the worklist,
/// both of which live in [`sweep_direction`], so the crossing is
/// REPORTED here and performed there rather than the body being
/// threaded in for one branch.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: rides the sweep's seam to
// face_reading::face_crossings; reads no bracket of its own
#[allow(clippy::too_many_arguments)]
pub(super) fn curved_face_arm<T: Decide + Bounds + crate::props::AtRestPolicy>(
    x: &Body<T>,
    y: &mut Body<T>,
    x_is: Operand,
    view: crate::live::EdgeView<'_, T>,
    face: FaceKey,
    declared: &super::GluedPairs<T>,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<CurvedEvent<T>, BooleanError> {
    use geom_brep::curve_pair::SpanEnd;
    let (edge_key, edge) = (view.key(), view.record());
    let ((u, pu), (v, pv)) = edge_ends(x, edge_key)?;
    let surface = y.proven_face(face).expect_described().clone();
    let pierce_unread = |trim| BooleanError::CurvedPierceUnsupported {
        operand: x_is,
        face,
        edge: edge_key,
        band,
        trim,
    };
    let frontier = || pierce_unread(None);
    // A root door's decision read in band (a classifying sign in the gap,
    // or a root finder's touch) of a span the face may hold: the decision
    // escalates, located at the edge and the face.
    let located = |asked: AskedReading| asked.at(x_is, face, edge_key);
    let escalate = |asked| Err(located(asked));
    let at_apex = || BooleanError::CrossingAtConeApex {
        operand: x_is,
        face,
        edge: edge_key,
        band,
    };
    // The one-sided cover (docs above): one of the edge's parent faces
    // has its carrier certified to lie in one closed side of `face`'s
    // carrier, so the edge's residual against it is one-signed and an
    // on-carrier endpoint is a touch, never an entry. The numeric rows
    // then certify each incidence. `read` is what each question below
    // reads of the parent faces' declaration against `face`: none of
    // them is one a declaration settles.
    let covers = edge_covers(x, x_is, edge, face, declared);
    let covered = !covers.is_empty();
    // A covered arc's crossings are read with no end named
    // ([`covered_posture`]), so every end here is read as `side` reads it.
    let named = EdgeEnds::of(x_is, (face, VertexFaceRead::Curved), [u, v]);
    // Whether a point of the edge whose residual against `face`'s
    // carrier decided `sign` lies where some parent's cover certifies it.
    let admitted = |sign| covers.iter().any(|c| c.admits(sign));
    let read = |which| edge_face_read(x, x_is, edge, face, declared, which);
    let curve = certified(view)?.clone();
    // The curve × face table's door for the pair. A spline face has no
    // residual for the arms below: it is read through the table's
    // boundary pass alone ([`spline_face`]). The analytic pairs take the
    // arms below, whose crossings are read by
    // [`geom_brep::curve_face::cross()`], on the same table.
    let kind = surface.kind();
    if geom_brep::curve_face::route(curve.carrier().kind(), kind).door
        == geom_brep::curve_face::Door::SplineFace
    {
        return spline_face(
            (x, edge_key),
            y,
            x_is,
            &curve,
            [(u, pu), (v, pv)],
            (face, kind),
            on_declared_shared_carrier(x, x_is, edge, face, declared),
            contacts,
            band,
            tol,
        );
    }
    // **An edge on a wall of an equal cylinder pair with meeting axes,
    // against the pair's other wall**: read through the two bisector
    // planes, whose crossings are first order where the quadric's are
    // not ([`factored_crossing`]).
    if !covered
        && matches!(surface, geom::Surface::Cylinder { .. })
        && let Some(event) = factored_crossing::factored_crossing(
            (x, x_is),
            (edge_key, edge, curve.carrier(), curve.params()),
            [(u, pu), (v, pv)],
            (&mut *y, face),
            declared,
            contacts,
            frontier,
            band,
            tol,
        )?
    {
        return Ok(event);
    }
    // Conic carriers: a COVERED arc reads its posture off its pose (the
    // covered rung below); an uncovered one takes the endpoint arms, as
    // a line does, and `cross` decides it there.
    let side = |p: Point3<T>| {
        geom_core::k_stats::decide_reported(
            VertexFaceRead::Curved,
            Margin::of(geom_brep::implicit_residual(&surface, p)),
            band,
        )
    };
    // An edge that leaves a rim the glue joined its parent to `face` on is
    // read against the rim, whatever its kind: beside it the carriers touch in
    // band, and no crossing reading tells that from two crossings.
    if let Some(event) = off_the_rim(
        (x, x_is, edge_key, edge),
        (&mut *y, face, &surface),
        [(u, pu), (v, pv)],
        declared,
        contacts,
        (band, tol),
        frontier,
    )? {
        return Ok(event);
    }
    match ((curve.carrier()).conic(), curve.carrier()) {
        (None, geom::Curve3::Line(_)) => {}
        // **The carrier-identity rung, for every other carrier that is no
        // conic**: read by the glue's record alone ([`riding`]).
        (None, _) if on_declared_shared_carrier(x, x_is, edge, face, declared) => {
            let inside = interior(
                true,
                (x, edge_key, edge),
                y,
                x_is,
                face,
                &curve,
                declared,
                band,
                (frontier, &located),
            )?;
            return match inside {
                Interior::Crossing(event) => Ok(event),
                Interior::Clear => riding(x_is, y, [(u, pu), (v, pv)], face, contacts, band, tol)?
                    .ok_or_else(frontier),
                Interior::Unseen => Err(frontier()),
            };
        }
        (Some(_), _) => {
            // **The carrier-identity rung, consulted FIRST.** An edge
            // bounding a face whose carrier the door verified to BE
            // `face`'s carrier lies on `face`'s carrier identically, so
            // its posture is the zero one by that certificate, read
            // before any reading of the geometry, which is what lets a
            // coincident pair reach the one-sided cover rung whatever
            // its pose reads of the stored carriers.
            let on_carrier = on_declared_shared_carrier(x, x_is, edge, face, declared);
            // The covered arc's one crossing reading, which both rungs below
            // read.
            let crossed = (covered && !on_carrier).then(|| {
                let span = geom_brep::curve_pair::Span::new(curve.carrier(), curve.params());
                geom_brep::curve_face::cross(&span, &surface, band)
            });
            // **A covered arc lying on a carrier its parents are all
            // decided distinct from is an ON event first**, the
            // uncovered `(Zero, Zero)` arm's `LiesOn` lane: a seam's
            // rim lies on the partner's carrier, and the cover must not
            // pre-empt the lane that places it: the cover's zero
            // posture below reads ends and an interior, not the arc
            // lying on the carrier. The pose alone says it lies there, and
            // the face's trim is not asked.
            if let Some(Ok(geom_brep::curve_face::Crossings {
                pose: geom_brep::curve_face::Pose::Lies(_),
                ..
            })) = &crossed
                && parents_distinct_from(x, edge, y, face, band)
            {
                let arc = ArcOnCarrier {
                    x,
                    x_is,
                    edge_key,
                    ends: ends_of_a_lying_curve([(u, pu), (v, pv)]),
                    face,
                    side: VertexFaceRead::Covered,
                    band,
                    tol,
                };
                return lying_on(&arc, y, contacts)?.ok_or_else(frontier);
            }
            // **The covered arc's posture, read off its crossing
            // reading** ([`covered_posture`]): clear is no event; the
            // zero posture is the covered rung below; a crossing, which
            // the cover rules out, the frontier; a pose rung in its gap
            // the coincidence the cover's posture cannot call; any other
            // refusal keeps the door. An uncovered arc reads no posture
            // here: the root lanes below decide it, and the pose's
            // `Apart` is their miss.
            //
            // A method's sign in band, gap included, is the zero posture:
            // the cover certifies the residual one-signed, so it is a
            // touch or a miss, never a crossing. The rung below then
            // records no incidence a miss would not: each endpoint is read
            // by its own side (`VertexFaceRead::Covered`: on the carrier its
            // containment, off on the cover's side no event, off on the
            // other the frontier), and an interior it cannot see is
            // deferred to the fragments both member orders leave
            // ([`settle_deferred`]), where a pair nothing split refuses
            // typed. So a near miss never builds a different body; where
            // nothing settles it, it refuses where a miss would build
            // (`work/germ/a-covered-near-miss-no-vertex-splits-refuses-where-a-miss-builds.md`).
            let clearance = if on_carrier {
                Some(Ok(Sign::Zero))
            } else if let Some(answer) = &crossed {
                Some(
                    match covered_posture(answer, !curve.carrier().is_curved()) {
                        CoveredPosture::Sign(sign) => Ok(sign),
                        CoveredPosture::InBand(diag) => Err(diag),
                        CoveredPosture::Frontier => return Err(frontier()),
                        CoveredPosture::Fault(what) => {
                            return Err(BooleanError::ClassificationInvariant { what });
                        }
                    },
                )
            } else {
                None
            };
            match clearance {
                Some(Ok(Sign::Positive)) => return Ok(CurvedEvent::None),
                // The one-sided cover rung: a covered zero-clearance
                // circle takes the planar sweep's endpoint posture —
                // each endpoint's own side decides its treatment
                // (existing row): ON the carrier ⇒ boundary
                // containment (which must decide, or the frontier
                // stands); definitely off on the side the cover
                // certifies ⇒ no event at that end (a covered circle
                // touches the carrier where it meets it); off on the
                // other side ⇒ the frontier. An arc touching the face's
                // boundary where the sheets part is split there
                // ([`interior`]); one with no end on the carrier, its
                // interior otherwise unseen, is deferred to the
                // fragments both directions leave ([`settle_deferred`]),
                // read by this arm as the other operand order reads
                // them. Uncovered keeps both doors verbatim.
                //
                // **An endpoint the trim places definitely OUT of THIS
                // face is eventless HERE, not a refusal.** Reading that
                // certificate as the frontier's remainder refuses a
                // pair that has no incidence to report — and refuses
                // the whole op, since one refusing pair is enough.
                //
                // `Out` has TWO sources on the carrier, and the argument differs by
                // source, so it is made per source rather than for the
                // one that motivated the change:
                //
                // - **AZIMUTH** — the endpoint is past this face's
                //   angular window. On a closed carrier the azimuth is
                //   covered by the operand's own wall faces, so the
                //   point is a seam site a SIBLING face holds, and the
                //   sweep reaches that pair on its own visit.
                // - **HEIGHT** — the endpoint is past the window in z.
                //   Here NO sibling need hold it: the carrier simply
                //   ends, and a floating peg's rim has no face of the
                //   other operand under it at all.
                //
                // An OFF-CARRIER answer is not a third source: the
                // endpoint's residual decided `Zero` just above, so a
                // containment that puts it definitely off the carrier
                // contradicts that decision, and
                // [`vertex_on_curved_face`] reports it `Undecided`.
                //
                // The HEIGHT source has no neighbour to appeal to, so the
                // widening does NOT rest on one existing. What carries
                // it is the **interior question**, asked before either
                // end: an arc lying on the carrier that crosses this
                // face's boundary between its ends is split there
                // ([`interior`]), and only an arc whose
                // interior is certified clear of the boundary reads an
                // all-`Elsewhere` pair as lying wholly outside the face
                // ([`Placement::declared`]).
                //
                // Still keeping the door: a no-verdict endpoint
                // ([`Placement::Undecided`]) and a boundary the interior
                // question has no closed form for. An arc with no end on
                // the carrier and its interior unseen (a `Tangent` cover,
                // no carrier identity, and no boundary touch where the
                // sheets part) is deferred: it meets the face, if at all,
                // strictly inside, at one point or several, and its
                // fragments are read again once both directions have split
                // it.
                Some(Ok(Sign::Zero)) if covered => {
                    let inside = interior(
                        on_carrier,
                        (x, edge_key, edge),
                        y,
                        x_is,
                        face,
                        &curve,
                        declared,
                        band,
                        (frontier, &located),
                    )?;
                    if let Interior::Crossing(event) = inside {
                        return Ok(event);
                    }
                    let touched = |y: &Body<T>, on: [bool; 2]| match &crossed {
                        Some(answer) if on != [false; 2] => touch_inside(
                            (x, x_is, edge_key),
                            (y, face, &surface),
                            on,
                            answer,
                            declared,
                            band,
                            frontier,
                        ),
                        _ => Ok(None),
                    };
                    return covered_ends(
                        x_is,
                        (y, face, &surface),
                        [Some((u, pu)), Some((v, pv))],
                        admitted,
                        read,
                        (inside.clear(), touched),
                        contacts,
                        (band, tol),
                        frontier,
                    );
                }
                // **The conic × sphere, × cylinder of either section, × cone
                // and × torus root lanes.** An uncovered arc against one of those
                // kinds takes the same endpoint-sign arms as a line
                // below, and `cross` decides every one of them through
                // [`wall_crossing`], its pose's `Apart` (the clearance
                // cull its first stage) the miss. Those arms never read
                // convexity for a circle (the same-side pairs go to the
                // roots, as a torus's do), so nothing they conclude rests
                // on the carrier being straight. An uncovered arc on the
                // carrier by a declaration takes them too.
                //
                // **Only an UNCOVERED circle falls through.** The
                // one-sided cover arms below rest on a line's separation
                // story, so a covered circle — whose covered-Zero case
                // returned above — keeps the frontier door here rather
                // than reaching them. That makes those arms structurally
                // line-only, which they assert.
                None | Some(Ok(Sign::Zero))
                    if !covered
                        && matches!(
                            surface,
                            geom::Surface::Torus { .. }
                                | geom::Surface::Sphere { .. }
                                | geom::Surface::Cylinder { .. }
                                | geom::Surface::EllipticCylinder { .. }
                                | geom::Surface::Cone(_)
                        ) => {}
                // Uncovered, an arc reaching here is against a kind with
                // no root lane (a plane face never reaches this arm:
                // `face_plane` routes it to the planar lane first);
                // covered, its pose crosses the carrier. The frontier
                // door either way.
                None | Some(Ok(Sign::Zero | Sign::Negative)) => return Err(frontier()),
                // A declared pair's declaration is spent here. An
                // undeclared one, declared `Rest` on this face's
                // carrier, is on it by the carrier-identity rung above,
                // and takes the covered arm, whose endpoint sides then
                // refuse the same in-band pose: no declaration settles
                // it.
                Some(Err(diag)) => {
                    let which = Coincide::ArcOnCoveredFace;
                    return Err(AskedReading::of_covered_pose(diag, read(which)).raise());
                }
            }
        }
        // A spline span: the curve × face table's ring-composite arm.
        (None, carrier @ geom::Curve3::Nurbs(net))
            if {
                let arm = geom_brep::curve_face::route(geom::CurveKind::Nurbs, kind);
                arm.door == geom_brep::curve_face::Door::SplineComposite && arm.implemented
            } =>
        {
            return spline_wall_event(
                (x, x_is, edge_key, edge),
                y,
                (carrier, net, curve.params(), &surface),
                [(u, pu), (v, pv)],
                face,
                (&covers, declared),
                contacts,
                band,
                tol,
            );
        }
        // A `Spiric` carrier: no enclosure of its residual along an arc
        // exists here (the sampled one needs bounds on the carrier's speed
        // and acceleration over the span), so nothing finds its crossings.
        (None, _) => {
            return Err(BooleanError::EdgeCarrierUnsupported {
                operand: x_is,
                edge: x
                    .split_root(edge_key, |_| false)
                    .map_err(BooleanError::SplitLineage)?,
                face,
                face_of: x_is.other(),
                site: super::EdgeCarrierSite::CurvedCrossing,
            });
        }
    }
    // The one-sided cover arms rest on a LINE's separation story; only an
    // uncovered circle reaches the endpoint arms (the circle rung above).
    let on_line = !curve.carrier().is_curved();
    let on_face = |undecided| BooleanError::reading(undecided, read);
    let (d1, d2) = (side(pu).map_err(on_face)?, side(pv).map_err(on_face)?);
    let (s1, s2, m1, m2) = (d1.sign, d2.sign, d1.margin, d2.margin);
    // What a covered line with the ends `on` the carrier touches strictly
    // inside itself. Against a cylinder or a sphere it is not asked: the
    // line's residual there is convex, so the band holds it over one
    // stretch, and an end on the carrier is in that stretch and stands for
    // it. A spheroid's is convex too, and is asked as every other pair is.
    let line_touch_inside = |y: &Body<T>, on| {
        if matches!(
            surface,
            geom::Surface::Cylinder { .. }
                | geom::Surface::EllipticCylinder { .. }
                | geom::Surface::Sphere { .. }
        ) {
            return Ok(None);
        }
        let span = geom_brep::curve_pair::Span::new(curve.carrier(), curve.params());
        touch_inside(
            (x, x_is, edge_key),
            (y, face, &surface),
            on,
            &geom_brep::curve_face::cross(&span, &surface, band),
            declared,
            band,
            frontier,
        )
    };
    match (s1, s2) {
        // The one-sided cover rung: a covered line with endpoint(s) ON
        // the carrier takes the planar sweep's endpoint posture — the
        // `(za, zb)` branch mirrored: each Zero endpoint gets boundary
        // containment (which must decide, or the frontier stands).
        // What makes the `(Zero, Positive)` branch eventless is NOT
        // convexity (a convex residual's endpoint bound is its
        // MAXIMUM, not its minimum — q(0) = 0, q(1) > 0 can dip
        // negative between): it is the cover's invariant — the edge's
        // parent carrier lies wholly in ONE closed residual half-space
        // of `face`'s ([`super::GluedPairs::one_sided`]; for a
        // `Tangent` source that is the witness lane's separation
        // invariant, the contract sentence on
        // [`geom_brep::tangent_locus`], and a one-carrier source's
        // shared carrier is residual-zero identically) — so a covered
        // on-carrier edge's residual is one-signed and a Zero endpoint
        // is a touch, never an entry. That a touch at the end is the
        // only one is a separate question, asked first
        // (`line_touch_inside`).
        // A configuration without that one-sign story must not be
        // admitted to the lane. The coaxial cylinder×sphere pair has
        // one (`crates/topo/tests/verbs_cylsph_tangent_residuals.rs`);
        // what keeps its circle arm out — no consumer builds the kiss
        // edge yet, and the arm must not pre-empt the rim routing — is
        // stated at [`geom_brep::tangent_locus`]. A NEGATIVE partner is
        // a genuine crossing — never the covered posture. Uncovered
        // keeps both frontier doors verbatim.
        // With one end on the carrier, the rest of the edge is not read clear
        // of the face: that end stands for the whole stretch beside it that the
        // band holds, which can run onto the face where the end is off it.
        // Both ends on the carrier. Where the carrier identity puts the
        // line ON it (a parent face verified as `face`'s carrier), its
        // interior is asked before its ends; a `Tangent`-covered line has
        // no such certificate, and is split at a touch of the face's
        // boundary where the sheets part ([`interior`]) and at a touch
        // inside itself (`line_touch_inside`). Its ends are then its whole
        // incidence, and that rests on the cover, not on the line's shape:
        // the line lies on its parent's carrier, which the certificate
        // holds in one closed side of `face`'s, so its residual is
        // one-signed and it crosses the carrier nowhere. (It need
        // not be a ruling: under a plane × torus seam a chord of the
        // tangent circle ends on the torus and runs inside the circle.)
        (Sign::Zero, Sign::Zero) if covered => {
            debug_assert!(
                on_line,
                "a covered circle keeps the frontier at the circle rung"
            );
            let on_carrier = on_declared_shared_carrier(x, x_is, edge, face, declared);
            let inside = interior(
                on_carrier,
                (x, edge_key, edge),
                y,
                x_is,
                face,
                &curve,
                declared,
                band,
                (frontier, &located),
            )?;
            if let Interior::Crossing(event) = inside {
                return Ok(event);
            }
            if !on_carrier && let Some(event) = line_touch_inside(y, [true, true])? {
                return Ok(event);
            }
            let hu = vertex_on_curved_face(x_is, y, u, pu, face, m1, contacts, band, tol)?;
            let hv = vertex_on_curved_face(x_is, y, v, pv, face, m2, contacts, band, tol)?;
            let on = OnCurved {
                rule: MintedRule::Declared {
                    interior_clear: inside.clear(),
                },
                side: VertexFaceRead::Curved,
            };
            Placement::declared([Some(hu), Some(hv)], inside.clear())
                .map(|event| event.lying(on))
                .ok_or_else(frontier)
        }
        (Sign::Zero, Sign::Positive) if admitted(Sign::Positive) => {
            debug_assert!(
                on_line,
                "a covered circle keeps the frontier at the circle rung"
            );
            if let Some(event) = line_touch_inside(y, [true, false])? {
                return Ok(event);
            }
            let h = vertex_on_curved_face(x_is, y, u, pu, face, m1, contacts, band, tol)?;
            Placement::declared([Some(h), None], false).ok_or_else(frontier)
        }
        (Sign::Positive, Sign::Zero) if admitted(Sign::Positive) => {
            debug_assert!(
                on_line,
                "a covered circle keeps the frontier at the circle rung"
            );
            if let Some(event) = line_touch_inside(y, [false, true])? {
                return Ok(event);
            }
            let h = vertex_on_curved_face(x_is, y, v, pv, face, m2, contacts, band, tol)?;
            Placement::declared([Some(h), None], false).ok_or_else(frontier)
        }
        // **One endpoint ON the surface, the other definitely off it.**
        // This is the shape a wall crossing LEAVES behind: the split
        // puts a vertex on the carrier and re-queues both fragments
        // against the same face, so each comes back with exactly one
        // Zero end. The exact roots are consulted FIRST, because an
        // interior crossing is still possible here and the endpoint
        // rows would silently miss it — the residual along a line is
        // convex and therefore lies BELOW its endpoint chord, so
        // `f(t₀) = 0` with `f(t₁) > 0` can still dip through zero
        // between. With no interior root the incidence is exactly the
        // endpoint's, and the v-on-curved-face door mints the same
        // record the planar sweep's `vertex_on_face` writes.
        //
        // `(Zero, Zero)` is NOT here: both endpoints on the carrier is
        // where the on-carrier-edge question could arise, so it has its
        // own arm below, which separates the chord from that question
        // structurally before it answers anything.
        (Sign::Zero, Sign::Positive | Sign::Negative)
        | (Sign::Positive | Sign::Negative, Sign::Zero) => {
            let (t0, t1) = curve.params();
            // `u` is at the span's start and `v` at its end: an edge's
            // carrier runs from its first vertex to its second.
            let end = if s1 == Sign::Zero {
                SpanEnd::Start
            } else {
                SpanEnd::Stop
            };
            let window = junction_window(
                (x, x_is, edge_key, edge),
                (y, face),
                &surface,
                curve.carrier(),
                (t0, t1),
                end,
                declared,
                band,
            )?;
            let verdict = match window {
                Some(w) if w.whole => SpanVerdict::NoInterior,
                Some(w) => {
                    let (a, b) = past_the_window((t0, t1), end, w.at);
                    match wall_crossing(
                        y,
                        face,
                        x_is.other(),
                        &surface,
                        curve.carrier(),
                        a,
                        b,
                        named.windowed(end),
                        band,
                        &escalate,
                    )? {
                        // The rest of the span stands off the carrier.
                        SpanVerdict::Miss => SpanVerdict::NoInterior,
                        verdict => verdict,
                    }
                }
                None => wall_crossing(
                    y,
                    face,
                    x_is.other(),
                    &surface,
                    curve.carrier(),
                    t0,
                    t1,
                    named,
                    band,
                    &escalate,
                )?,
            };
            match verdict {
                SpanVerdict::Pierce { t, p, at } => Ok(CurvedEvent::Pierce {
                    t,
                    p,
                    at,
                    plane: None,
                    chart: None,
                    on_edge: None,
                    node: None,
                }),
                // A span lying on the surface cannot be off it at one
                // end, and a definite miss cannot hold a zero endpoint:
                // both CONTRADICT the endpoint
                // rows that routed here, and a contradiction between
                // two certified predicates keeps the door.
                SpanVerdict::LiesOn | SpanVerdict::Miss | SpanVerdict::Unsettled => Err(frontier()),
                SpanVerdict::BesideTrim(trim) => Err(pierce_unread(Some(trim))),
                SpanVerdict::AtApex => Err(at_apex()),
                SpanVerdict::NoInterior | SpanVerdict::Elsewhere | SpanVerdict::OffFace => {
                    // UNDECLARED: the undeclared `NoInterior` rule
                    // ([`Placement::undeclared_no_interior`]), over this
                    // span's one ON end.
                    //
                    // Under `OffFace` every window `cross` refused was
                    // read off the face ([`super::face_reading`]), and
                    // the ON end's own meeting is read as `NoInterior`'s.
                    // An ON end inside a window cannot place In, OnEdge or
                    // OnVertex on THIS face, so the two reads cannot
                    // disagree: the end is a meeting of the span with the
                    // carrier, so no piece holding it clears, and it lies
                    // in one of the window's clusters, within
                    // `ℓ + |d(m)|` of that cluster's foot: `escalate`
                    // inside its ball. Every vertex and edge of the face
                    // was decided farther from the foot than the ball's
                    // radius, so each is more than `escalate` from the
                    // end, beyond the band an On answer needs. In would
                    // contradict the same door's (`curved_face_placement`)
                    // `Out` at the foot across a disc of the carrier no
                    // boundary enters. The one record left is the
                    // face-free vertex hit, a sibling face's incidence,
                    // which records here as it would there
                    // ([`Placement::FaceFree`]).
                    let mut ends = [None, None];
                    for (i, (on, w, pw, m)) in
                        [(s1 == Sign::Zero, u, pu, m1), (s2 == Sign::Zero, v, pv, m2)]
                            .into_iter()
                            .enumerate()
                    {
                        if on {
                            ends[i] = Some(vertex_on_curved_face(
                                x_is, y, w, pw, face, m, contacts, band, tol,
                            )?);
                        }
                    }
                    Placement::undeclared_no_interior(ends).ok_or_else(frontier)
                }
            }
        }
        // **BOTH endpoints on the carrier, the pair UNDECLARED** — the
        // chord between two pierces, or any edge whose two ends sit on
        // the carrier. The verdict decides which of two edges it is:
        //
        // - **`NoInterior` / `Elsewhere`: not an on-carrier edge.** Those
        //   are reached only through a certified root count with
        //   distinct roots. For a LINE: the lines that lie on a wall are
        //   its rulings, which answer `Constant`, and no line lies on a
        //   sphere or a torus. For a CIRCLE against a sphere: a circle
        //   lying on it is centred on its axis, answered `LiesOn`. For a
        //   CIRCLE against a torus: a circle lying on it is coaxial (a
        //   rim or latitude circle) or a meridian, both answered
        //   `LiesOn`, or a Villarceau circle, whose `F ≡ 0` puts the
        //   pole on the torus at every anchor (`Unsettled`). And its
        //   interior meets this face nowhere: the edge meets the carrier
        //   only at its certified roots, each root strictly inside the
        //   span was placed outside the trim, and each root at an end is
        //   that end's own incidence. So the ends decide, under the same rule as the
        //   mixed-sign arm ([`Placement::undeclared_no_interior`]).
        // - **`OffFace`**: every window `cross` refused was read off this
        //   face by the face reading's clusters, and every meeting it
        //   found is an end's or was placed outside the trim, so the ends
        //   decide under the same rule. Neither end can place on this face
        //   against the verdict (the mixed-sign arm above says why).
        // - **`LiesOn`: a circle or ellipse arc lying on the carrier**,
        //   exactly on by the conic root doors; **`Constant`: a ruling
        //   lying on a wall**, its residual decided Zero at both ends and
        //   its distance from the axis constant over the span. Either is an ON event (C4's
        //   one-sided cover, narrowed to touches) when every surface of a
        //   face it bounds is decided distinct from `face`'s
        //   ([`parents_distinct_from`]): the edge is then a curve where two different
        //   carriers meet, not a cosurface question. It takes the
        //   coplanar conic's posture, endpoint processing only, once its
        //   interior is certified to meet this face's boundary nowhere it
        //   does not run along, and is split where it does meet it
        //   ([`lying_on`]).
        //
        // - **A crossing on the face's boundary**: a member that the span
        //   meets on the run that joins a root to one of its ends
        //   (`face_reading::on_the_run`).
        //
        // Every other answer keeps the door: the undeclared cosurface
        // question (CONTACT-DESIGN C2/C4), a parent not decided distinct,
        // a tangency, a trim with no verdict, and a crossing inside the
        // face that runs on the carrier join to both ends
        // (`work/splice/a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface.md`).
        (Sign::Zero, Sign::Zero) => {
            let (t0, t1) = curve.params();
            // An end on a junction's rim gives its window up to the root
            // doors' span; both ends, the stretch between the windows. A
            // closed edge has both its ends at one point, and a window past
            // each.
            let window = |end| {
                junction_window(
                    (x, x_is, edge_key, edge),
                    (y, face),
                    &surface,
                    curve.carrier(),
                    (t0, t1),
                    end,
                    declared,
                    band,
                )
            };
            let (wu, wv) = (window(SpanEnd::Start)?, window(SpanEnd::Stop)?);
            let span = (wu.map_or(t0, |w| w.at), wv.map_or(t1, |w| w.at));
            let mut rest = named;
            for (end, w) in [(SpanEnd::Start, wu), (SpanEnd::Stop, wv)] {
                if w.is_some() {
                    rest = rest.windowed(end);
                }
            }
            let crossed = |(a, b): (T, T)| {
                wall_crossing(
                    y,
                    face,
                    x_is.other(),
                    &surface,
                    curve.carrier(),
                    a,
                    b,
                    rest,
                    band,
                    &escalate,
                )
            };
            let windowed = wu.is_some() || wv.is_some();
            // Two windows that meet or overlap leave no stretch between.
            let empty = windowed
                && geom_core::k_stats::prove(
                    ReduceUnraisedRead::JunctionWindowsApart,
                    Margin::of(span.1 - span.0),
                ) != Ok(Sign::Positive);
            let verdict = if empty {
                SpanVerdict::NoInterior
            } else {
                match crossed(span)? {
                    SpanVerdict::Miss if windowed => SpanVerdict::NoInterior,
                    verdict => verdict,
                }
            };
            match verdict {
                SpanVerdict::NoInterior | SpanVerdict::Elsewhere | SpanVerdict::OffFace => {
                    let hu = vertex_on_curved_face(x_is, y, u, pu, face, m1, contacts, band, tol)?;
                    let hv = vertex_on_curved_face(x_is, y, v, pv, face, m2, contacts, band, tol)?;
                    Placement::undeclared_no_interior([Some(hu), Some(hv)]).ok_or_else(frontier)
                }
                SpanVerdict::LiesOn if parents_distinct_from(x, edge, y, face, band) => {
                    let arc = ArcOnCarrier {
                        x,
                        x_is,
                        edge_key,
                        ends: [(u, pu, m1), (v, pv, m2)]
                            .map(|(w, p, m)| (w, crate::held::Held::decided(p, m))),
                        face,
                        side: VertexFaceRead::Curved,
                        band,
                        tol,
                    };
                    lying_on(&arc, y, contacts)?.ok_or_else(frontier)
                }
                // The face's boundary, met on an end's run.
                SpanVerdict::Pierce { t, p, at } if !matches!(at, StandsOn::In(_)) => {
                    Ok(CurvedEvent::Pierce {
                        t,
                        p,
                        at,
                        plane: None,
                        chart: None,
                        on_edge: None,
                        node: None,
                    })
                }
                SpanVerdict::AtApex => Err(at_apex()),
                SpanVerdict::BesideTrim(trim) => Err(pierce_unread(Some(trim))),
                _ => Err(frontier()),
            }
        }
        // **A definite surface crossing: the pierce RING lane.** The
        // endpoints straddle the carrier, so a root exists in the span;
        // `wall_crossing` finds it exactly and the trim decides whether
        // it lands in this face. A root set that ACCOUNTS for the
        // straddle off this face ([`SpanVerdict::Elsewhere`]) is no
        // event here; a `NoInterior` that does not — no root inside the
        // span, or one at an end the endpoint signs call definite —
        // CONTRADICTS the straddle and fails loud ([`straddle_event`]).
        (Sign::Positive, Sign::Negative) | (Sign::Negative, Sign::Positive) => {
            let (t0, t1) = curve.params();
            let verdict = straddled_crossing(
                y,
                face,
                x_is.other(),
                &surface,
                curve.carrier(),
                t0,
                t1,
                named,
                band,
                &escalate,
            )?;
            straddle_event(verdict, pierce_unread, at_apex)
        }
        // **Both endpoints on one side of a TORUS or a CONE, or of
        // anything along a CIRCLE: the roots decide, with no endpoint
        // bound in front of them.** The two arms below lean on the
        // residual being CONVEX along a line, which holds for a cylinder
        // and a sphere and fails for a torus: its residual
        // `((ρ − R)² + h² − r²)/2r` carries `−2Rρ`, concave in the line
        // parameter. So a segment with both ends inside the tube can leave
        // it and come back (a chord across the hole), and one with both
        // ends outside can dip through it anywhere — no endpoint datum
        // bounds either. A cone's `ρ cos α − |h| sin α` carries `−|h|`,
        // concave too: a segment from inside one nappe to inside the other
        // crosses both. Along a circle no
        // kind's residual is convex (against a sphere it is
        // `c₀ + A₁cos(θ − φ)`), so an arc takes this arm whatever the
        // face. The certified roots do:
        // an interior root in this face's trim is a pierce, a certified
        // absence of one is no event HERE, and an uncertain count keeps
        // the door.
        (Sign::Positive, Sign::Positive) | (Sign::Negative, Sign::Negative)
            if !on_line
                || matches!(
                    surface,
                    geom::Surface::Torus { .. } | geom::Surface::Cone(_)
                ) =>
        {
            let (t0, t1) = curve.params();
            match wall_crossing(
                y,
                face,
                x_is.other(),
                &surface,
                curve.carrier(),
                t0,
                t1,
                named,
                band,
                &escalate,
            )? {
                SpanVerdict::Pierce { t, p, at } => Ok(CurvedEvent::Pierce {
                    t,
                    p,
                    at,
                    plane: None,
                    chart: None,
                    on_edge: None,
                    node: None,
                }),
                SpanVerdict::NoInterior
                | SpanVerdict::Elsewhere
                | SpanVerdict::Miss
                | SpanVerdict::OffFace => Ok(CurvedEvent::None),
                SpanVerdict::LiesOn | SpanVerdict::Unsettled => Err(frontier()),
                SpanVerdict::BesideTrim(trim) => Err(pierce_unread(Some(trim))),
                SpanVerdict::AtApex => Err(at_apex()),
            }
        }
        // Both inside: the residual along a line is convex (cylinder,
        // sphere — the torus and every circle took the arm above), so
        // its maximum is at an endpoint — definitely no wall crossing.
        (Sign::Negative, Sign::Negative) => Ok(CurvedEvent::None),
        // Both outside, on a line against a wall or a sphere: the
        // answer decides. Along a line the residual is exactly
        // quadratic, and the pose's discriminant reads that quadratic's
        // class itself (`curve_face_pose_discriminant`): no real root,
        // or roots past the span, is no event; two roots inside the
        // span are the BELLY crossing, a pierce; a graze is a touch.
        // A convex residual positive at both ends can dip through zero
        // between them, so no endpoint datum clears it alone.
        (Sign::Positive, Sign::Positive) => {
            let (t0, t1) = curve.params();
            // Covered, a door's escalation is the fragments' as an
            // unsettled root set is (below).
            let covered_escalate = |asked| {
                if covered {
                    Ok(SpanVerdict::Unsettled)
                } else {
                    escalate(asked)
                }
            };
            match wall_crossing(
                y,
                face,
                x_is.other(),
                &surface,
                curve.carrier(),
                t0,
                t1,
                named,
                band,
                &covered_escalate,
            )? {
                SpanVerdict::Pierce { t, p, at } => Ok(CurvedEvent::Pierce {
                    t,
                    p,
                    at,
                    plane: None,
                    chart: None,
                    on_edge: None,
                    node: None,
                }),
                // No interior root, or no root at all, or roots
                // and touches read off this face: no event here.
                SpanVerdict::NoInterior
                | SpanVerdict::Elsewhere
                | SpanVerdict::Miss
                | SpanVerdict::OffFace => Ok(CurvedEvent::None),
                // **`Constant` is NOT a clearance here.** It
                // says the edge drifts off its distance from the
                // axis by less than the band over its span, so
                // the residual is constant along it, but not on
                // which side of the wall: an edge running along
                // the wall in band is a coincidence, and nothing
                // upstream put this one definitely off it. So it
                // keeps the door. (`solid_contain::cast_ray`
                // skips the face on its own axis-parallel
                // verdict, levered by the selection's reach,
                // because its pre-pass has put `q` definitely off
                // the wall.)
                SpanVerdict::LiesOn => Err(frontier()),
                SpanVerdict::AtApex => Err(at_apex()),
                // Covered, the edge lies in one closed side of
                // the carrier, so a root set the lane cannot
                // certify (a tangency) is a touch inside the
                // span. The residual along a line is convex here
                // (a wall or a sphere), so its zero set is one
                // point or one interval and a fragment's ends
                // see it: deferred for the fragments.
                SpanVerdict::Unsettled | SpanVerdict::BesideTrim(_) if covered => {
                    Ok(CurvedEvent::Deferred)
                }
                SpanVerdict::Unsettled => Err(frontier()),
                SpanVerdict::BesideTrim(trim) => Err(pierce_unread(Some(trim))),
            }
        }
    }
}

/// **The ends of an edge that rides a curved face's carrier**: one that
/// bounds a face glued one carrier with `face`
/// ([`on_declared_shared_carrier`]), its interior read clear of `face`'s
/// boundary. The glue decided that every point of the edge lies on the
/// carrier (C4), so no residual is measured: each end is placed in the
/// face's trim, as is a vertex a later split mints on the edge
/// ([`MintedRule::Rides`]). `None` where the trim reads no verdict for an
/// end.
fn riding<T: Decide + crate::props::AtRestPolicy>(
    x_is: Operand,
    y: &mut Body<T>,
    ends: [End<T>; 2],
    face: FaceKey,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<Option<CurvedEvent<T>>, BooleanError> {
    let mut placed = [None; 2];
    for (slot, (w, pw)) in placed.iter_mut().zip(ends) {
        let off = geom_brep::implicit_residual(y.proven_face(face).expect_described(), pw);
        let on = OnFace::Glue(quoted(VertexFaceRead::Curved, off, band));
        let (at, _) =
            vertex_on_curved_face_at(x_is, y, w, held_by(pw, on), face, contacts, band, tol)?;
        *slot = Some(at);
    }
    let on = OnCurved {
        rule: MintedRule::Rides,
        side: VertexFaceRead::Curved,
    };
    Ok(Placement::declared(placed, true).map(|event| event.lying(on)))
}

/// **The carrier-identity rung**: does one of the edge's parent faces
/// sit on `face`'s carrier by a verified one-carrier declaration?
///
/// `Rest` and a continuation are the classes that license it, and only
/// where the declaration door's carrier ladder CALLED the pair one carrier
/// ([`super::GluedPairs::verified_one_carrier`], recorded once at the
/// door rather than re-derived per event). An edge bounding a face on
/// that carrier lies on it. `Tangent` licenses nothing of the kind — a
/// tangent pair shares a locus, not a carrier — and an undeclared pair
/// is never read as coincident by value (CONTACT-DESIGN C2/C4).
fn on_declared_shared_carrier<T: crate::props::AtRestPolicy>(
    x: &Body<T>,
    x_is: Operand,
    edge: &crate::entity::Edge,
    face: FaceKey,
    declared: &super::GluedPairs<T>,
) -> bool {
    let parents = [edge.he_plus, edge.he_minus]
        .into_iter()
        .filter_map(|he| x.face_of_half_edge(he));
    declared.bounded_on(x_is, parents, face)
}

/// [`on_declared_shared_carrier`] for a vertex: is `w` of `x` a corner of
/// a face the glue door glued one carrier with `face`? The face lies on
/// that carrier, and its corners with it.
fn vertex_on_shared_carrier<T: crate::props::AtRestPolicy>(
    x: &Body<T>,
    x_is: Operand,
    w: VertexKey,
    face: FaceKey,
    declared: &super::GluedPairs<T>,
) -> bool {
    let corners = x
        .vertex_orbit_linked(w)
        .into_iter()
        .map(|he| crate::sector_face::face_of(x, w, he));
    declared.bounded_on(x_is, corners, face)
}

/// **Where an edge may meet a screw's wall inside it**, by the surfaces of
/// the faces that it lies on ([`geom_brep::screw_stand`]) and its own
/// heights along the axis ([`super::screw_parts`]). Nothing of the wall is
/// walked for it, so a wall's turns do not matter.
enum AgainstScrew<T: geom_core::Real> {
    /// Nowhere, and its boundary neither: a face of the edge's keeps clear of
    /// the whole wall.
    Clear,
    /// On its boundary alone: the edge is past an end of it.
    Boundary,
    /// On known columns of its chart, or its rows: a face of the edge's is on
    /// a cylinder that meets the wall in them.
    Columns(KnownColumns<T>),
}

/// The columns of a screw's wall that a cylinder about its axis meets it in,
/// and what an edge on that cylinder is read against them by.
struct KnownColumns<T: geom_core::Real> {
    /// The columns, on the chart.
    at: Vec<T>,
    /// The cylinder.
    on: geom::Surface<T>,
    /// The edge's heights along the axis, from the screw's frame's origin.
    heights: (T, T),
    /// The row that a face of the edge's meets the wall in, where one does:
    /// the edge is a rim of the cylinder, and meets the wall where that row
    /// crosses the columns and nowhere else.
    row: Option<T>,
}

/// What the faces of an edge of `x` meet `wall` in, a screw's surface: the
/// columns, with the cylinder that they are on, and the row, where one of
/// them meets it so. `None` where one of them keeps clear of the whole wall,
/// so that the edge meets nothing of it.
#[allow(clippy::type_complexity)]
fn faces_against_a_screw<T: Decide>(
    (x, edge): (&Body<T>, EdgeKey),
    wall: &geom::Surface<T>,
    band: Band,
) -> Option<(
    Option<(
        Vec<geom_brep::screw_stand::ScrewColumn<T>>,
        geom::Surface<T>,
    )>,
    Option<T>,
)> {
    use geom_brep::screw_stand::{ScrewStand, screw_stand};
    let of = x.proven_edge(edge);
    let (mut columns, mut row) = (None, None);
    for f in [of.record().he_plus, of.record().he_minus]
        .into_iter()
        .filter_map(|h| x.face_of_half_edge(h))
    {
        let on = x.proven_face(f).expect_described();
        match screw_stand(wall, on, band) {
            Some(Ok(ScrewStand::Clear)) => return None,
            Some(Ok(ScrewStand::Columns(found))) => columns = Some((found, on.clone())),
            Some(Ok(ScrewStand::Row { v, .. })) => row = Some(v),
            _ => {}
        }
    }
    Some((columns, row))
}

/// How an edge of `x` stands to `wall`, a face of `y`, where that is a
/// screw's wall and one of the edge's faces answers for it. Any other pair is
/// read as any spline face is, and a screw's wall read so is reported.
///
/// # Errors
///
/// The reading of the edge's heights in band.
fn against_a_screw<T: geom_brep::ScalarLanes>(
    (x, edge): (&Body<T>, EdgeKey),
    (y, wall): (&Body<T>, FaceKey),
    band: Band,
) -> Result<Option<AgainstScrew<T>>, BooleanError> {
    use super::screw_parts::{Part, screw_heights};
    use geom_brep::screw_stand::Heights;
    let surface = y.proven_face(wall).expect_described();
    if surface.screw().is_none() {
        return Ok(None);
    }
    let Some((columns, row)) = faces_against_a_screw((x, edge), surface, band) else {
        return Ok(Some(AgainstScrew::Clear));
    };
    let heights = screw_heights((y, wall), (x, Part::Edge(edge)), band)
        .map_err(|diag| BooleanError::Escalated(AskedReading::of_screw_stand(diag)))?;
    if heights != Heights::Shared {
        return Ok(Some(AgainstScrew::Boundary));
    }
    // cover-reader: refuses — an edge's cover's heights along a wall's axis: looser reads more of the wall's columns, which hold no more meetings
    let cover = crate::cover::edge_cover(x, edge).ok();
    let known = columns.zip(cover).zip(surface.screw());
    let known = known.map(|(((found, on), cover), stated)| {
        AgainstScrew::Columns(KnownColumns {
            at: found.iter().map(|c| c.u).collect(),
            on,
            heights: cover.range_along(stated.screw.frame.origin(), stated.screw.frame.axis()),
            row,
        })
    });
    if known.is_none() {
        geom::surfaces::screw::screw_took_general_route(surface, "an edge against a face");
    }
    Ok(known)
}

/// Which line of the chart of `wall`, a face of `y`, its boundary edge `edge`
/// is; `None` where it is none.
fn chart_line_of<T: Decide>(
    (y, wall): (&Body<T>, FaceKey),
    edge: EdgeKey,
) -> Option<geom_brep::ChartLine<T>> {
    let of = y.proven_edge(edge);
    [of.record().he_plus, of.record().he_minus]
        .into_iter()
        .filter(|&h| y.face_of_half_edge(h) == Some(wall))
        .filter_map(|h| y.pcurve(h))
        .find_map(|row| match row.pcurve() {
            geom_brep::Pcurve::IsoLine { line, .. } => Some(*line),
            _ => None,
        })
}

/// The column of the chart of `wall`, a face of `y`, that its boundary edge
/// `edge` is; `None` where it is none.
fn column_of<T: Decide>(of: (&Body<T>, FaceKey), edge: EdgeKey) -> Option<T> {
    chart_line_of(of, edge)
        .filter(|line| line.axis == geom_brep::ssi::ChartAxis::U)
        .map(|line| line.value)
}

/// **Where `edge` of `x`, a row of a screw's wall, meets `cylinder`, one about
/// the screw's axis**: on the wall's columns there, and nowhere else. `None`
/// for any other edge or surface.
///
/// The row stands off the turn that the columns are placed by, by what the
/// turn's spline is, and it comes to the cylinder at a slant: its own
/// crossing may be many times as far along it from the column's end. The
/// columns are the section's curves, so the row meets the cylinder at their
/// ends, which are on both to within the band ([`column_on`]).
///
/// [`column_on`]: geom_brep::screw_stand::column_on
fn row_meetings<T: Decide>(
    (x, edge): (&Body<T>, EdgeKey),
    cylinder: &geom::Surface<T>,
    band: Band,
) -> Option<Vec<Point3<T>>> {
    use geom_brep::screw_stand::{ScrewStand, column_on, screw_stand};
    let of = x.proven_edge(edge);
    [of.record().he_plus, of.record().he_minus]
        .into_iter()
        .filter_map(|h| x.face_of_half_edge(h))
        .find_map(|f| {
            let wall = x.proven_face(f).surface().ok()?;
            wall.screw()?;
            let row = chart_line_of((x, f), edge)
                .filter(|line| line.axis == geom_brep::ssi::ChartAxis::V)?;
            let Some(Ok(ScrewStand::Columns(columns))) = screw_stand(wall, cylinder, band) else {
                return None;
            };
            let chart = wall.spline_chart()?;
            (columns.iter())
                .map(|c| {
                    let on = column_on(wall, c.u, cylinder, band) == Some(true);
                    on.then(|| chart.eval(c.u, row.value))
                })
                .collect()
        })
}

/// **Whether one of an edge of each body is a row of a screw's wall and the
/// other lies on a cylinder about the screw's axis.** The two meet at that
/// wall's columns, where the row is split as it is read against the
/// cylinder's face ([`row_meetings`], [`on_known_points`]) and the other edge
/// with it. Their curves say another place, so neither is read against the
/// other's face boundary there.
fn a_row_and_its_rim<T: Decide>(
    one: (&Body<T>, EdgeKey),
    other: (&Body<T>, EdgeKey),
    band: Band,
) -> bool {
    let against = |row: (&Body<T>, EdgeKey), (b, edge): (&Body<T>, EdgeKey)| {
        let of = b.proven_edge(edge);
        [of.record().he_plus, of.record().he_minus]
            .into_iter()
            .filter_map(|h| b.face_of_half_edge(h))
            .filter_map(|f| b.proven_face(f).surface().ok())
            .any(|cylinder| row_meetings(row, cylinder, band).is_some())
    };
    against(one, other) || against(other, one)
}

/// **Whether `edge` meets `face` at isolated points alone, as a screw's
/// section says it**: the edge is a row of a screw's wall and the face lies on
/// a cylinder about its axis ([`row_meetings`]), or the edge is a conic of such
/// a cylinder and the face a screw's wall. The two surfaces meet in the wall's
/// columns there and nowhere else, and a column turns all along: a row crosses
/// it, and a plane curve meets it at isolated points. However near the
/// section's nearest point the cylinder is, nothing is searched for it.
pub(super) fn crosses_by_the_section<T: Decide>(
    (body, edge): (&Body<T>, EdgeKey),
    face: FaceKey,
    band: Band,
) -> bool {
    use geom_brep::screw_stand::{ScrewStand, screw_stand};
    let Ok(surface) = body.proven_face(face).surface() else {
        return false;
    };
    if surface.screw().is_none() {
        return row_meetings((body, edge), surface, band).is_some();
    }
    let of = body.proven_edge(edge);
    let conic = of
        .certified()
        .is_some_and(|c| c.carrier().conic().is_some());
    conic
        && [of.record().he_plus, of.record().he_minus]
            .into_iter()
            .filter_map(|h| body.face_of_half_edge(h))
            .filter_map(|f| body.proven_face(f).surface().ok())
            .any(|on| {
                matches!(
                    screw_stand(surface, on, band),
                    Some(Ok(ScrewStand::Columns(_)))
                )
            })
}

/// Whether `edge` of `wall`, a screw's face of `y`, is a column of its chart
/// that `known` answers for: one that keeps off the cylinder, or lies on it
/// and so is one of the known.
fn column_is_known<T: Decide>(
    (y, wall): (&Body<T>, FaceKey),
    edge: EdgeKey,
    known: &KnownColumns<T>,
    band: Band,
) -> bool {
    column_of((y, wall), edge).is_some_and(|u| {
        let wall = y.proven_face(wall).expect_described();
        geom_brep::screw_stand::column_on(wall, u, &known.on, band).is_some()
    })
}

/// **The first event that `event` makes of an edge's meetings with the
/// `known` columns of `wall`**, handed to it one at a time at their places on
/// its chart: the edge lies on a surface that meets the wall in
/// those columns, so it meets the wall nowhere else but on its rows. Only the
/// parts of a column that the edge comes to are read
/// ([`geom_brep::screw_stand::column_stretches`]), and none past the event:
/// the sweep reads the edge's fragments again.
///
/// # Errors
///
/// A meeting in band ([`super::carrier_cross::boundary_refusal`]), and
/// [`BooleanError::CurvedBooleanUnsupported`] where the curves are not read
/// against each other, or the edge runs along a column. `event`'s.
fn column_meetings<T: geom::StoresFoot>(
    swept: &geom_brep::curve_pair::Span<'_, T>,
    (wall, chart): (&geom::Surface<T>, &geom::NurbsSurface<T>),
    known: &KnownColumns<T>,
    located: (Operand, FaceKey, EdgeKey),
    band: Band,
    event: &mut dyn FnMut(OnChart<T>) -> Result<Option<CurvedEvent<T>>, BooleanError>,
) -> Result<Option<CurvedEvent<T>>, BooleanError> {
    use geom_brep::curve_face::BoundaryRefusal;
    use geom_brep::curve_pair::{Hit, Span, SpanEnd, meet};
    let kind = wall.kind();
    let unread = || BooleanError::CurvedBooleanUnsupported {
        operand: located.0.other(),
        face: located.1,
        kind,
    };
    let edge = (swept.carrier(), swept.params());
    for &u in &known.at {
        if let Some(v) = known.row {
            let point = chart.eval(u, v);
            let on = swept.contact(point, edge.1.0, band).map_err(|refusal| {
                AskedReading::of_division_point(&refusal).map_or_else(unread, AskedReading::raise)
            })?;
            if let Some(Hit::On { t, .. }) = on
                && let Some(uv) = u.middle().zip(v.middle())
                && let Some(event) = event(OnChart { t, point, uv })?
            {
                return Ok(Some(event));
            }
            continue;
        }
        let Ok(column) = geom_brep::nurbs_iso::interior_iso_u(chart, u) else {
            return Err(unread());
        };
        let parts = geom_brep::screw_stand::column_stretches(wall, u, edge, known.heights, band);
        let whole = column.knot_values().domain();
        for over in parts.unwrap_or(vec![whole]) {
            // The part alone, so that no more of the column is bounded.
            let Some((part, over)) = column.cut_to(over) else {
                return Err(unread());
            };
            let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(part));
            let met = match meet(swept, &Span::new(&carrier, over), band) {
                Ok(met) => met,
                Err(refusal) => {
                    let refused = BoundaryRefusal::of(refusal.fault);
                    super::carrier_cross::boundary_refusal(refused, located, false)?;
                    return Err(unread());
                }
            };
            if met.shared.is_some() {
                return Err(unread());
            }
            for m in met.points {
                let Hit::On { t, .. } = m.on_a else {
                    continue;
                };
                let v = match m.on_b {
                    Hit::On { t, .. } => t,
                    Hit::End(SpanEnd::Start) => over.0,
                    Hit::End(SpanEnd::Stop) => over.1,
                };
                let Some(uv) = u.middle().zip(v.middle()) else {
                    return Err(unread());
                };
                let point = m.point;
                if let Some(event) = event(OnChart { t, point, uv })? {
                    return Ok(Some(event));
                }
            }
        }
    }
    Ok(None)
}

/// A meeting of an edge's inside with a chart.
struct OnChart<T: geom_core::Real> {
    /// Where on the edge.
    t: T,
    /// The point.
    point: Point3<T>,
    /// Where on the chart.
    uv: (f64, f64),
}

/// **An edge against a spline face** (C5's curve × face clause): the
/// table's boundary pass ([`geom_brep::curve_face::boundary`]), which
/// reads the edge against each of the face's boundary edges and asks
/// nothing of the surface.
///
/// - A meeting strictly inside the edge is a meeting on the face's
///   boundary: a [`CurvedEvent::Pierce`] the sweep splits both edges at,
///   placed on the boundary entity it lands on by the boundary pre-pass,
///   each parameter as the meeting hands it out, with its tangent, where
///   the two curves touch as well ([`geom_brep::curve_pair::Meeting`]).
/// - An edge along a boundary edge is a coincidence the curve-pair
///   reading decided: its ends are placed on the boundary and recorded
///   against the vertices there (a boundary edge an end lands inside is
///   split), and the join glues the two edges
///   ([`CurvedEvent::Along`]).
/// - An edge that keeps off a screw's wall meets nothing of it, and is
///   dismissed before the pass; one past an end of it is the pass's alone;
///   and one on a cylinder about its axis meets its inside on known columns
///   ([`against_a_screw`]).
/// - An edge whose interior the boundary leaves undecided is the
///   table's interior door ([`spline_interior`]), built for a line, a
///   circle or an ellipse; any other edge refuses the face,
///   [`BooleanError::CurvedBooleanUnsupported`]. Two such edges are
///   decided without the door: an edge of `y` ([`twin_edge`]), and one
///   that `rides` the face's surface.
///
/// `rides` is the glue's record: a face the edge bounds is glued one
/// carrier with this one ([`on_declared_shared_carrier`]), so every point
/// of the edge lies on the face's surface and no search meets it there.
/// With the boundary clear of its interior the edge lies on one side of the
/// trim, and its ends are placed ([`spline_ends`]).
///
/// The pass and the boundary pre-pass are two readings of one point on
/// one boundary, so a point one puts on the boundary and the other off
/// it is a kernel fault, never a frontier.
#[allow(clippy::too_many_arguments)]
fn spline_face<T: Decide + crate::props::AtRestPolicy>(
    (x, edge_key): (&Body<T>, EdgeKey),
    y: &mut Body<T>,
    x_is: Operand,
    curve: &geom_brep::EdgeCurve<T>,
    ends: [End<T>; 2],
    (face, kind): (FaceKey, geom::SurfaceKind),
    rides: bool,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<CurvedEvent<T>, BooleanError> {
    use super::carrier_cross::{HeldBoundary, boundary_refusal, held_on, read_boundary};
    use geom_brep::curve_pair::Span;
    let unbuilt = || BooleanError::CurvedBooleanUnsupported {
        operand: x_is.other(),
        face,
        kind,
    };
    let screw = against_a_screw((x, edge_key), (y, face), band)?;
    if let Some(AgainstScrew::Clear) = screw {
        return Ok(CurvedEvent::None);
    }
    let swept = Span::new(curve.carrier(), curve.params());
    let known = |edge| {
        let elsewhere = match &screw {
            Some(AgainstScrew::Columns(known)) => column_is_known((y, face), edge, known, band),
            // A column climbs all along, so the edge past an end of the wall
            // comes to it at its end alone, which the row there holds too.
            Some(AgainstScrew::Boundary) => column_of((y, face), edge).is_some(),
            Some(AgainstScrew::Clear) | None => false,
        };
        elsewhere || a_row_and_its_rim((x, edge_key), (y, edge), band)
    };
    match read_boundary(y, face, &swept, &known, band)? {
        Some(Ok(HeldBoundary::Meets { t, held })) => {
            let p = curve.carrier().eval(t);
            match crate::contain::curved_boundary_containment(y, face, p, band)
                .map_err(|e| esc(e, x_is.other(), face))?
            {
                Some((at, margin)) => Ok(CurvedEvent::Pierce {
                    t,
                    p: curve.carrier().eval(t),
                    at: StandsOn::on_boundary(at, margin)?,
                    plane: None,
                    chart: None,
                    on_edge: held_on(at, held),
                    node: None,
                }),
                None => Err(disagree()),
            }
        }
        Some(Ok(HeldBoundary::Along)) => {
            for end in ends {
                along_boundary(x_is, y, end, face, contacts, band, tol)?;
            }
            Ok(CurvedEvent::Along { recorded: true })
        }
        Some(Ok(HeldBoundary::Clear)) if rides => spline_ends(
            (x_is, edge_key),
            y,
            ends,
            (face, rides),
            contacts,
            band,
            tol,
        ),
        Some(Ok(HeldBoundary::Clear)) => {
            if let Some(AgainstScrew::Boundary) = screw {
                let mut recorded = false;
                for end in ends {
                    recorded |= end_on_boundary(x_is, y, end, face, contacts, band, tol)?;
                }
                return Ok(if recorded {
                    CurvedEvent::Recorded
                } else {
                    CurvedEvent::None
                });
            }
            if !twin_edge(y, (x_is, face, edge_key), &swept, ends, band)? {
                return spline_interior(
                    (x, x_is, edge_key),
                    y,
                    curve,
                    ends,
                    (face, kind),
                    match &screw {
                        Some(AgainstScrew::Columns(known)) => Some(known),
                        _ => None,
                    },
                    contacts,
                    band,
                    tol,
                );
            }
            let mut recorded = false;
            for (w, pw) in ends {
                match crate::contain::curved_boundary_containment(y, face, pw, band)
                    .map_err(|e| esc(e, x_is.other(), face))?
                {
                    Some((FaceContainment::OnVertex(vy), margin)) => {
                        push_vv(contacts, x_is, w, vy, Some(margin));
                        recorded = true;
                    }
                    None => {}
                    // An end at a vertex of `y` read inside an edge of `y`.
                    Some((
                        FaceContainment::OnEdge(_) | FaceContainment::In | FaceContainment::Out,
                        _,
                    )) => return Err(disagree()),
                }
            }
            Ok(if recorded {
                CurvedEvent::Recorded
            } else {
                CurvedEvent::None
            })
        }
        Some(Err(refusal)) => {
            boundary_refusal(refusal, (x_is, face, edge_key), false).and_then(|()| Err(unbuilt()))
        }
        None => Err(unbuilt()),
    }
}

/// **An edge's interior against a spline face** (C5's interior arm):
/// the meetings of the edge's span with the face's chart
/// ([`geom_brep::NurbsLane::chart_meetings`]), each placed on the face,
/// then the edge's ends.
///
/// - The walk leaves out what of the chart is decided off the face
///   ([`crate::spline_region::OffTheTrim`]).
/// - A meeting on the face's boundary, by the boundary pre-pass, or
///   inside its trim at the chart point it was found at
///   ([`crate::spline_region::spline_chart_placement`]), is a
///   [`CurvedEvent::Pierce`]: the first, the sweep reading the fragments
///   again. A meeting outside the trim is no event of this face. Where
///   `columns` are given, the meetings are the edge's with those
///   ([`column_meetings`]).
/// - With no meeting on the face, its ends are placed ([`spline_ends`]).
///
/// # Errors
///
/// [`BooleanError::CurvedBooleanUnsupported`] where the table has no
/// built arm for the edge's carrier or the scalar has no certified lane;
/// [`BooleanError::SplineCrossingUnsettled`] or
/// [`BooleanError::Escalated`] where the arm refuses;
/// [`BooleanError::CurvedPierceUnsupported`] where the trim reads no
/// verdict for a meeting or an end.
#[allow(clippy::too_many_arguments)]
fn spline_interior<T: Decide + crate::props::AtRestPolicy>(
    (x, x_is, edge_key): (&Body<T>, Operand, EdgeKey),
    y: &mut Body<T>,
    curve: &geom_brep::EdgeCurve<T>,
    ends: [End<T>; 2],
    (face, kind): (FaceKey, geom::SurfaceKind),
    columns: Option<&KnownColumns<T>>,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<CurvedEvent<T>, BooleanError> {
    use geom_brep::curve_face::spline_face::SplineFaceRefusal;
    let unbuilt = || BooleanError::CurvedBooleanUnsupported {
        operand: x_is.other(),
        face,
        kind,
    };
    let frontier = || BooleanError::CurvedPierceUnsupported {
        operand: x_is,
        face,
        edge: edge_key,
        band,
        trim: None,
    };
    if !geom_brep::curve_face::route(curve.carrier().kind(), kind).implemented {
        return Err(unbuilt());
    }
    let surface = y.proven_face(face).expect_described().clone();
    let chart = surface
        .spline_chart()
        .ok_or(BooleanError::ClassificationInvariant {
            what: "spline face: the table routed a face with no spline chart",
        })?;
    let searched = || -> Result<Vec<OnChart<T>>, BooleanError> {
        geom::surfaces::screw::screw_took_general_route(&surface, "an edge's crossings of a face");
        // The rest of the wall's surface is left out of the walk. Each meeting
        // it lists is placed on the face below, one off it is no event, and
        // nothing reads their number.
        let trim = crate::spline_region::OffTheTrim::of(y, face, chart, band);
        let found = T::spline_chart_meetings(
            curve.carrier(),
            curve.params(),
            chart,
            band,
            Some(&|at| trim.holds(at)),
        );
        if matches!(found, Some(Ok(_))) {
            trim.answered();
        }
        let refused = |refusal| {
            if let Some(asked) = AskedReading::of_spline_face(&refusal) {
                return Ok(asked.raise());
            }
            Ok::<_, BooleanError>(match refusal {
                SplineFaceRefusal::Unsettled(why) => {
                    spline_unsettled((x, x_is, edge_key), face, why)?
                }
                SplineFaceRefusal::Escalated(_) | SplineFaceRefusal::Unread(_) => unbuilt(),
                SplineFaceRefusal::Fault(what) => BooleanError::ClassificationInvariant { what },
            })
        };
        match found.ok_or_else(unbuilt)? {
            Ok(found) => Ok(found
                .into_iter()
                .map(|m| OnChart {
                    t: m.t,
                    point: m.point,
                    uv: m.uv,
                })
                .collect()),
            Err(refusal) => Err(refused(refusal)?),
        }
    };
    let mut event = |m: OnChart<T>| {
        let esc_y = |e| esc(e, x_is.other(), face);
        // Read at the meeting's own point (`geom-core`'s README, DL5.2):
        // on a boundary cell it is a point of the edge there, and off every
        // one its side is every candidate's, since the boundary pass
        // ([`spline_face`]) read the edge's interior clear of the boundary.
        let on_rim =
            crate::contain::curved_boundary_containment(y, face, m.point, band).map_err(esc_y)?;
        if let Some((at, margin)) = on_rim {
            return Ok(Some(CurvedEvent::Pierce {
                t: m.t,
                p: m.point,
                at: StandsOn::on_boundary(at, margin)?,
                plane: None,
                chart: None,
                on_edge: None,
                node: None,
            }));
        }
        let bands = crate::spline_trim::ChartBands {
            chart: band,
            clear: None,
        };
        match crate::spline_region::spline_chart_placement(y, face, m.uv, bands) {
            ChartSide::In => {
                return Ok(Some(CurvedEvent::Pierce {
                    t: m.t,
                    p: m.point,
                    at: StandsOn::In(MintedBy::Crossing),
                    plane: None,
                    chart: Some(m.uv),
                    on_edge: None,
                    node: None,
                }));
            }
            ChartSide::Out => {}
            ChartSide::Near(diag) => {
                return Err(esc_y(ContainError::Escalated {
                    decision: None,
                    escalation: crate::Escalation::Margin,
                    diag,
                }));
            }
            ChartSide::Unread => return Err(frontier()),
        }
        Ok(None)
    };
    match columns {
        // The edge's surface meets the wall in these alone.
        Some(known) => {
            let swept = geom_brep::curve_pair::Span::new(curve.carrier(), curve.params());
            let located = (x_is, face, edge_key);
            let on = (&surface, chart);
            if let Some(met) = column_meetings(&swept, on, known, located, band, &mut event)? {
                return Ok(met);
            }
        }
        None => {
            for m in searched()? {
                if let Some(met) = event(m)? {
                    return Ok(met);
                }
            }
        }
    }
    spline_ends(
        (x_is, edge_key),
        y,
        ends,
        (face, false),
        contacts,
        band,
        tol,
    )
}

/// **The ends of an edge that meets a spline face nowhere inside itself**,
/// each placed on the face ([`crate::contain::placement_unheld`]) and
/// recorded where it lies: on a vertex, on an edge (split there), or
/// inside, citing the in-trim foot its distance was decided Zero from.
///
/// # Errors
///
/// [`BooleanError::CurvedPierceUnsupported`] where the trim reads no verdict
/// for an end; [`BooleanError::ClassificationInvariant`] where an end reads
/// off the surface the record says the edge `rides`.
fn spline_ends<T: Decide + crate::props::AtRestPolicy>(
    (x_is, edge_key): (Operand, EdgeKey),
    y: &mut Body<T>,
    ends: [End<T>; 2],
    (face, rides): (FaceKey, bool),
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<CurvedEvent<T>, BooleanError> {
    let mut recorded = false;
    for (w, pw) in ends {
        let (placement, on, foot) = crate::contain::placement_unheld(y, face, pw, band)
            .map_err(|e| esc(e, x_is.other(), face))?;
        match placement {
            CurvedPlacement::Trim(Some(FaceContainment::OnVertex(vy))) => {
                push_vv(contacts, x_is, w, vy, on);
            }
            CurvedPlacement::Trim(Some(FaceContainment::OnEdge(ey))) => {
                let wy = split_other_at_point(
                    y,
                    x_is.other(),
                    ey,
                    (pw, None, on.and_then(|on| on.near)),
                    super::Cell::Vertex(w),
                    band,
                    tol,
                    contacts,
                )?;
                push_vv(contacts, x_is, w, wy, on);
            }
            CurvedPlacement::Trim(Some(FaceContainment::In)) => {
                let Some(foot) = foot else {
                    return Err(BooleanError::ClassificationInvariant {
                        what: "spline face: an end placed in the trim names no foot",
                    });
                };
                push_vf(contacts, x_is, w, face, Some(foot.margin));
                contacts.chart_point(x_is, w, face, foot.uv);
            }
            CurvedPlacement::OffCarrier if rides => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "spline face: an end of an edge on a glued surface reads off it",
                });
            }
            // OffCarrier → Out (a reading: an edge's end is not held on the
            // face's carrier, and one off it is not on the face).
            CurvedPlacement::Trim(Some(FaceContainment::Out)) | CurvedPlacement::OffCarrier => {
                continue;
            }
            CurvedPlacement::Trim(None) => {
                return Err(BooleanError::CurvedPierceUnsupported {
                    operand: x_is,
                    face,
                    edge: edge_key,
                    band,
                    trim: None,
                });
            }
        }
        recorded = true;
    }
    Ok(if recorded {
        CurvedEvent::Recorded
    } else {
        CurvedEvent::None
    })
}

/// **The boundary pass puts a point on a face's boundary and the boundary
/// pre-pass puts it on no member** ([`spline_face`],
/// [`super::face_reading`]'s trim side). Both read one point of one body
/// against one boundary, by its distance from the member, at the one band.
/// The pass's is within the band's zero; the pre-pass's `None` is a distance
/// decided past the escalation, and a rounding's difference lands in the gap
/// between, which refuses. So no sound body gives this: a kernel fault.
pub(super) fn disagree() -> BooleanError {
    BooleanError::ClassificationInvariant {
        what: "the boundary pass and the boundary pre-pass place one point of a face's \
               boundary apart",
    }
}

/// **Whether the swept span is an edge of `y`**: one whose two ends are
/// the vertices of `y` at the span's ends and which the curve-pair
/// reading reads as one curve with it over a run of positive length
/// ([`geom_brep::curve_pair::Meetings::shares_a_run`]).
///
/// Its use rests on an edge of `y` meeting a face of `y` it does not
/// bound at most at its own vertices. That is the boolean's
/// precondition, not a check: an operand that meets itself is outside
/// the supported envelope ([`first_unsupported_pair`]'s docs), and tier 3
/// defers the whole-body self-intersection and clearance check
/// ([`mod@crate::validate`]'s "What tier 3 does NOT yet check"). `y` is the
/// reduction's working copy, split only at points of its own edges, so
/// its geometry is the operand's.
///
/// So against a face of `y` whose boundary leaves the span
/// [`Boundary::Clear`](geom_brep::curve_face::Boundary::Clear), the
/// span's ends are its whole incidence. An edge of `y` that bounds that
/// face would have read `Along`; met here, the two readings disagree.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where an end's coincidence with a vertex
/// falls in the band, [`BooleanError::CurvedPierceEscalated`] at the
/// edge `edge_key` of `x_is` where the meeting reading does;
/// [`BooleanError::ClassificationInvariant`] where the meeting reading
/// faults, a vertex's edges do not resolve, or the edge found bounds
/// `face`.
fn twin_edge<T: geom::StoresFoot>(
    y: &Body<T>,
    (x_is, face, edge_key): (Operand, FaceKey, EdgeKey),
    swept: &geom_brep::curve_pair::Span<'_, T>,
    [(_, pu), (_, pv)]: [End<T>; 2],
    band: Band,
) -> Result<bool, BooleanError> {
    use geom_brep::curve_face::BoundaryRefusal;
    use geom_brep::curve_pair::MeetKind;
    use geom_brep::curve_pair::{Span, meet};
    let vertex = |p| super::vertex_at(y, p, band).map(|v| v.map(|(v, _)| v));
    let (Some(wu), Some(wv)) = (vertex(pu)?, vertex(pv)?) else {
        return Ok(false);
    };
    let lost = |what| BooleanError::ClassificationInvariant { what };
    let around = y
        .edges_of_vertex(wu)
        .ok_or_else(|| lost("spline face: a vertex's edges do not resolve"))?;
    for ek in around {
        let e = y
            .edge(ek)
            .ok_or_else(|| lost("spline face: a vertex's edge is lost"))?;
        let starts = y.edge_vertices(ek);
        if starts != Some((wu, wv)) && starts != Some((wv, wu)) {
            continue;
        }
        let Some(curve) = e.certified() else {
            continue;
        };
        let met = match meet(swept, &Span::new(curve.carrier(), curve.params()), band) {
            Ok(met) => met,
            Err(refusal) => match BoundaryRefusal::of(refusal.fault) {
                BoundaryRefusal::Met(MeetKind::Unread(_)) => continue,
                refused => {
                    super::carrier_cross::boundary_refusal(refused, (x_is, face, edge_key), false)?;
                    continue;
                }
            },
        };
        if !met.shares_a_run() {
            continue;
        }
        if [e.record().he_plus, e.record().he_minus]
            .into_iter()
            .any(|he| y.face_of_half_edge(he) == Some(face))
        {
            return Err(lost(
                "spline face: an edge of the face's boundary the boundary pass read clear of it",
            ));
        }
        return Ok(true);
    }
    Ok(false)
}

/// **A vertex of an edge lying along `face`'s boundary**, placed on it by
/// the boundary pre-pass and recorded against the vertex of `y` there,
/// split out of a boundary edge it lands inside: an end of the edge
/// ([`spline_face`]), or a vertex a later split minted on it
/// ([`read_lying_in`]).
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where the pre-pass puts the
/// vertex off the boundary the pass put its edge along; the pre-pass's
/// own refusals, and the split's.
#[allow(clippy::too_many_arguments)]
fn along_boundary<T: Decide + crate::props::AtRestPolicy>(
    x_is: Operand,
    y: &mut Body<T>,
    (w, pw): End<T>,
    face: FaceKey,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<(), BooleanError> {
    let on = crate::contain::curved_boundary_containment(y, face, pw, band)
        .map_err(|e| esc(e, x_is.other(), face))?;
    let (wy, margin) = match on {
        Some((FaceContainment::OnVertex(vy), margin)) => (vy, margin),
        Some((FaceContainment::OnEdge(ey), margin)) => (
            split_other_at_point(
                y,
                x_is.other(),
                ey,
                (pw, None, margin.near),
                super::Cell::Vertex(w),
                band,
                tol,
                contacts,
            )?,
            margin,
        ),
        Some((FaceContainment::In | FaceContainment::Out, _)) | None => return Err(disagree()),
    };
    push_vv(contacts, x_is, w, wy, Some(margin));
    Ok(())
}

/// **An end of an edge that meets `face` on its boundary or not at all**
/// ([`super::screw_parts`]): recorded where the boundary pre-pass places it,
/// a boundary edge that it lands inside split there. Whether it was.
///
/// # Errors
///
/// The pre-pass's refusals, and the split's.
fn end_on_boundary<T: Decide + crate::props::AtRestPolicy>(
    x_is: Operand,
    y: &mut Body<T>,
    end: End<T>,
    face: FaceKey,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<bool, BooleanError> {
    let on = crate::contain::curved_boundary_containment(y, face, end.1, band)
        .map_err(|e| esc(e, x_is.other(), face))?;
    if on.is_none() {
        return Ok(false);
    }
    along_boundary(x_is, y, end, face, contacts, band, tol)?;
    Ok(true)
}

/// What the declared arms know of an edge's interior against `face`.
enum Interior<T: geom_core::Real> {
    /// It meets `face`'s boundary there: a pierce landing on that
    /// boundary, split and recorded by the caller like any other.
    Crossing(CurvedEvent<T>),
    /// Certified: the interior meets `face`'s boundary nowhere, so the
    /// endpoints' placements are the pair's whole incidence.
    Clear,
    /// The edge has no certificate that it lies ON the carrier, and its
    /// interior meets `face`'s boundary nowhere the boundary pass read:
    /// what it meets of the face's interior is not known.
    Unseen,
}

impl<T: geom_core::Real> Interior<T> {
    /// Whether [`Placement::declared`] may read an all-`Elsewhere` pair
    /// as lying outside the face.
    fn clear(&self) -> bool {
        matches!(self, Self::Clear)
    }
}

/// **The interior question**: where the edge meets `face`'s boundary
/// strictly inside its span ([`super::carrier_cross`]), asked of an edge
/// the carrier-identity rung puts ON `face`'s carrier (`on_carrier`); a
/// pair whose meetings that module cannot read keeps the frontier door.
/// An edge off the carrier, its parent covered against `face`, is
/// [`Interior::Unseen`], save where it touches `face`'s boundary at a
/// point the two tangent sheets only meet at ([`sheets_part`]): a rim
/// meeting the face's own rim on the ruling the two walls share, tangent
/// to it in one plane or crossing it in two, the walls leaving the rims
/// to either side there. There both edges are split, as a vertex there
/// would split them.
#[allow(clippy::too_many_arguments)]
fn interior<T: crate::props::AtRestPolicy>(
    on_carrier: bool,
    (x, edge_key, edge): (&Body<T>, EdgeKey, &crate::entity::Edge),
    y: &Body<T>,
    x_is: Operand,
    face: FaceKey,
    curve: &geom_brep::EdgeCurve<T>,
    declared: &super::GluedPairs<T>,
    band: Band,
    (frontier, located): (
        impl Fn() -> BooleanError,
        &impl Fn(AskedReading) -> BooleanError,
    ),
) -> Result<Interior<T>, BooleanError> {
    use super::carrier_cross::{BoundaryCrossing, boundary_crossing};
    let pierce = |t, p, at, margin, on_edge| {
        Ok(Interior::Crossing(CurvedEvent::Pierce {
            t,
            p,
            at: StandsOn::on_boundary(at, margin)?,
            plane: None,
            chart: None,
            on_edge,
            node: None,
        }))
    };
    let read = boundary_crossing(
        y,
        (x_is.other(), edge_key, on_carrier),
        face,
        curve.carrier(),
        curve.params(),
        &|other| a_row_and_its_rim((x, edge_key), (y, other), band),
        band,
    )?;
    match (read, on_carrier) {
        (
            BoundaryCrossing::At {
                t,
                p,
                at,
                margin,
                on_edge,
            },
            true,
        ) => pierce(t, p, at, margin, on_edge),
        (
            BoundaryCrossing::At {
                t,
                p,
                at,
                margin,
                on_edge,
            },
            false,
        ) => {
            if sheets_part(
                (x, x_is, edge),
                (y, face, at),
                declared,
                curve,
                (t, p, on_edge),
                band,
            )? {
                pierce(t, p, at, margin, on_edge)
            } else {
                Ok(Interior::Unseen)
            }
        }
        (_, false) => Ok(Interior::Unseen),
        (BoundaryCrossing::Clear, true) => Ok(Interior::Clear),
        (BoundaryCrossing::Unread, true) => Err(frontier()),
        (BoundaryCrossing::Touch(asked), true) => Err(located(asked)),
    }
}

/// **Whether a covered edge's parent and `face` part at `p`**, where the
/// edge meets `face`'s boundary edge `at`: the parent's direction into
/// itself from the edge and `face`'s from its own boundary edge there
/// ([`crate::stands::inward`], about each face's outward normal at `p`)
/// are definitely opposed (`TouchSheetsRead::Part`, the cosine levered
/// at the longer of the two faces' reaches from their edges,
/// [`crate::wedge_reach()`]). The two
/// faces are tangent sheets (the cover), so each leaves `p` along their
/// common tangent plane, across the edges there; opposed, they meet
/// nowhere else near `p`, and the meeting is a touch of the two
/// boundaries alone. Alike, the sheets run on together past `p` through
/// both faces' interiors, which the sweep does not read from a split
/// there (`face_face_touch.rs`'s nested disc), and so are directions at
/// right angles (a boundary edge running across the edge, such as a
/// seam ruling).
///
/// The boundary edge's direction at `p` is its carrier's derivative at
/// the meeting's held parameter on it ([`super::carrier_cross::Held`]),
/// else at the one read back from `p` ([`point_param`]), as the covered
/// edge's is at `t`. A spline boundary edge with no held parameter,
/// which has no such read-back, refuses there, before either face's
/// normal is read. The held arm on a circle or an ellipse is
/// `sheets_part_on_slanted_rims`' (`crates/sweep/tests`); no row yet puts
/// a spline boundary edge on a covered face
/// (`work/splice/sheets-part-on-a-spline-boundary-edge-has-no-row`).
///
/// `false`, with nothing read, where there is nothing to read: a
/// landing on a vertex, a boundary edge both of whose halves bound
/// `face`, or no single covered parent.
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] where an entity the sweep holds does not
/// resolve; [`BooleanError::PointSplitCarrierUnsupported`] where the
/// boundary edge's carrier is a spline (the split a parting would make
/// there needs the same parameter); a face's normal at `p` refused, in
/// the Boolean's words ([`BooleanError::of_pierced_normal`]: in band, at
/// a cone's apex, on a degenerate torus or a spline crease, or `p` off
/// the face's surface); [`BooleanError::CurvedBooleanUnsupported`] where
/// a face is a spline sheet, which has no normal at a point
/// ([`BooleanError::of_declined_normal`]); the [`Coincide::Sectors`]
/// coincidence where the cosine is in band.
fn sheets_part<T: crate::props::AtRestPolicy>(
    (x, x_is, edge): (&Body<T>, Operand, &crate::entity::Edge),
    (y, face, at): (&Body<T>, FaceKey, FaceContainment),
    declared: &super::GluedPairs<T>,
    curve: &geom_brep::EdgeCurve<T>,
    (t, p, on_edge): (T, Point3<T>, Option<super::carrier_cross::Held<T>>),
    band: Band,
) -> Result<bool, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let FaceContainment::OnEdge(e_y) = at else {
        return Ok(false);
    };
    let mut covered = Vec::new();
    for h in [edge.he_plus, edge.he_minus] {
        let f = x
            .face_of_half_edge(h)
            .ok_or(desync("a covered edge's half has no face"))?;
        if declared.cover(x_is, f, x_is.other(), face).is_some() {
            covered.push((h, f));
        }
    }
    let [(h_x, f_x)] = covered[..] else {
        return Ok(false);
    };
    let d_y = y.edge(e_y).ok_or(desync(
        "a boundary edge a crossing lands on does not resolve",
    ))?;
    let mut halves = Vec::new();
    for h in [d_y.record().he_plus, d_y.record().he_minus] {
        if y.face_of_half_edge(h)
            .ok_or(desync("a boundary edge's half has no face"))?
            == face
        {
            halves.push(h);
        }
    }
    let [h_y] = halves[..] else {
        return Ok(false);
    };
    let c_y = d_y
        .certified()
        .ok_or(desync("a boundary edge a crossing lands on is scaffolding"))?;
    let along = |dir: Vec3<T>, forward: bool| if forward { dir } else { -dir };
    let s = match held_param(on_edge, e_y)? {
        Some(s) => s,
        None => point_param(y, x_is.other(), e_y, c_y, p)?,
    };
    let tau_y = c_y.carrier().deriv(s);
    let normal = |body: &Body<T>, operand: Operand, f: FaceKey| -> Result<Vec3<T>, BooleanError> {
        match crate::face_normal::face_outward_normal_or_why(body, f, p, band) {
            Ok(Ok(n)) => Ok(n.vec()),
            Ok(Err(why)) => Err(BooleanError::of_declined_normal(
                operand,
                f,
                why,
                desync("a face a crossing reads does not resolve"),
            )),
            Err(why) => Err(BooleanError::of_pierced_normal(why, operand, f)),
        }
    };
    let (n_x, n_y) = (normal(x, x_is, f_x)?, normal(y, x_is.other(), face)?);
    let into_x = crate::stands::inward(
        n_x,
        along(curve.carrier().deriv(t), h_x == edge.he_plus).normalize(),
    );
    let into_y = crate::stands::inward(n_y, along(tau_y, h_y == d_y.record().he_plus).normalize());
    let (rx, ry) = (
        crate::wedge_reach(x, [f_x, f_x], curve.carrier(), curve.params(), band),
        crate::wedge_reach(y, [face, face], c_y.carrier(), c_y.params(), band),
    );
    let farther = crate::wedge_reach::Farther(&rx, &ry);
    let parting = into_x.dot(into_y);
    let decided = geom_brep::decide_at_reach(
        TOUCH_SHEETS_PART,
        geom_brep::Levered::first(parting),
        farther.bounds(),
        band,
    )
    // No declaration is read for this question.
    .map_err(|e| BooleanError::with_read(e, None))?;
    Ok(decided)
}

/// Two touching sheets' parting at the farther of their reaches
/// ([`geom_brep::decide_at_reach`]): only a Negative parts them, so a
/// Zero is acted on as a Positive is, and a Zero over a Positive is no
/// straddle.
const TOUCH_SHEETS_PART: geom_brep::ReachRows<TouchSheetsRead, geom_brep::ZeroAsPositive> =
    geom_brep::ReachRows {
        name: TouchSheetsRead::Part,
        straddle: TouchSheetsRead::Straddle,
        acts: geom_brep::ZeroAsPositive,
    };

/// The two ends of a curve read lying on a face's carrier, each settled
/// there: the reading bounds the curve off the carrier, and a stored end
/// stands off the curve by its own gap.
fn ends_of_a_lying_curve<T: Decide>(
    ends: [(VertexKey, Point3<T>); 2],
) -> [(VertexKey, crate::held::Held<T>); 2] {
    ends.map(|(w, p)| (w, crate::held::Held::settled(p)))
}

/// An arc of `x` lying on `face`'s carrier, as [`lying_on`] reads it.
struct ArcOnCarrier<'a, T: geom_core::Real> {
    x: &'a Body<T>,
    x_is: Operand,
    edge_key: EdgeKey,
    /// The arc's two ends, `he_plus`'s start first, each held on the
    /// carrier: by its own decided margin, or by the arc's reading
    /// ([`ends_of_a_lying_curve`]).
    ends: [(VertexKey, crate::held::Held<T>); 2],
    face: FaceKey,
    /// The reading the caller decides an end's side under.
    side: VertexFaceRead,
    band: Band,
    tol: Tol,
}

/// **An arc, an ellipse or a ruling lying on `face`'s carrier, its
/// parents distinct from it:** the endpoint records, once its interior
/// is certified to cross `face`'s boundary nowhere, or a split where it
/// crosses it. Three readings for an arc, in order, and the last alone
/// for an ellipse or a ruling; anything else keeps the door (`None`):
///
/// - **off the boundary but at its ends**: the face's boundary meets the
///   arc's own circle nowhere but at the vertices of `y` the arc's ends
///   were paired with ([`boundary_meets_circle_only_at`]), so the arc's
///   interior meets the boundary nowhere and lies wholly inside the face
///   or wholly outside it. With no end on the
///   boundary the ends must agree: both placed outside is no event, both
///   recorded is the endpoint posture; with an end on it, its record is.
/// - **along edges of the partner**: both ends were paired with
///   vertices of `y`, and `y` has a chain of circle arcs between them,
///   each leaving along this arc's tangent where it starts
///   ([`super::arcs::arcs_along`]) and arriving at a point decided on
///   this arc's circle. A circle through two points with a given tangent
///   at one is unique, so the chain IS this arc, and edges of a valid
///   body cross no face's interior: the end records, with the chain's inner
///   vertices that the other direction's sweep records on this arc, are
///   every incidence it has.
/// - **the interior question**: where the span meets the face's
///   boundary strictly inside it ([`super::carrier_cross`]). A meeting
///   is a `Pierce` the caller splits both edges at, as at a wall pierce
///   landing on the boundary, and each fragment is read again here; a
///   certified absence is (a)'s conclusion. A seam ruling a rim crosses
///   mid-arc is such a meeting: (a) reads the whole circle, which the
///   ruling meets wherever the rim is turned, and (b) has no chain.
///
/// (a) and the interior question are one reading, the boundary pass
/// ([`geom_brep::curve_face::read`]), over two spans: (a) over the
/// whole circle, the interior question over the arc. So where the
/// interior question reads the boundary, (a) is a fast path: what it
/// certifies the interior question would too. It still decides alone on
/// a face with a lone vertex, which the interior question leaves unread.
///
/// The interior question's candidates overlap. On a surface of
/// revolution a boundary ruling's end vertex lies on the arc at the
/// ruling's crossing, so the ruling's meeting finds nothing the vertices
/// do not. And where both of the arc's ends lie in this face, a circle
/// boundary's crossing missed here is split by the other sweep
/// direction, when that boundary edge pierces the arc's parent face at
/// it. Only a circle boundary's meeting with an arc that runs from this
/// face into another is pinned alone
/// (`sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`,
/// `a_rod_rim_on_the_dome_across_its_seam_meridian_builds_every_op_undeclared`).
///
/// The ends are placed, and recorded, before any certificate runs:
/// certificate (a) reads the vertices of `y` the placements pair them
/// with, minting one where an end lands on an edge. That is sound
/// because every answer but `Recorded` and `Pierce` either follows two
/// `Elsewhere` placements, which record nothing, or is `None`, which the
/// caller turns into the frontier that ends the op, so no record or
/// split made here outlives a certificate that did not hold. A `Pierce`
/// keeps the records: its fragments carry the same ends, and placing
/// them again records nothing new ([`ContactAcc`] keeps each record
/// once, by key).
fn lying_on<T: Decide + crate::props::AtRestPolicy>(
    arc: &ArcOnCarrier<'_, T>,
    y: &mut Body<T>,
    contacts: &mut ContactAcc,
) -> Result<Option<CurvedEvent<T>>, BooleanError> {
    let ArcOnCarrier {
        x,
        x_is,
        edge_key,
        ends,
        face,
        side,
        band,
        tol,
    } = *arc;
    let lost = |what| BooleanError::ClassificationInvariant { what };
    let e = x
        .edge(edge_key)
        .ok_or_else(|| lost("an arc on a carrier: the edge is lost"))?;
    let curve = e
        .certified()
        .ok_or_else(|| lost("an arc on a carrier: the edge's curve is lost"))?;
    // A ruling or an ellipse has no circle for (a) and (b) to read: the
    // interior question alone decides it.
    let circle = match curve.carrier() {
        c @ geom::Curve3::Circle(k) => Some((c, k)),
        geom::Curve3::Line(_) | geom::Curve3::Ellipse(_) => None,
        _ => return Ok(None),
    };
    let mut placed = [(Placement::Undecided, None); 2];
    for (slot, (w, held)) in placed.iter_mut().zip(ends) {
        *slot = vertex_on_curved_face_at(x_is, y, w, held, face, contacts, band, tol)?;
    }
    if placed.iter().any(|(p, _)| *p == Placement::Undecided) {
        return Ok(None);
    }
    let at_ends: Vec<VertexKey> = placed.iter().filter_map(|(_, w)| *w).collect();
    // The ends' placements, once the arc's interior is certified to cross
    // the boundary nowhere: it lies wholly inside the face, wholly outside
    // it, or within the zero of one boundary edge over its whole length,
    // its ends on the boundary with it.
    let lies = |ends, recorded| CurvedEvent::Lies {
        recorded,
        on: OnCurved {
            rule: MintedRule::LiesOn(ends),
            side,
        },
    };
    // Whether this face holds an end, so that the record is its own.
    let held_here = || placed.iter().any(|(p, _)| *p == Placement::Recorded);
    let interior_clear = || {
        let all = |p: Placement| placed.iter().all(|(q, _)| *q == p);
        if all(Placement::Elsewhere) {
            return Some(lies(LyingEnds::Outside, false));
        }
        // With no end paired with a vertex of `y`, one end in and one
        // out would need the arc to cross a boundary the certificate has
        // just kept off its interior: only two certified answers
        // contradicting reach it, and that keeps the door. An end paired
        // with a vertex is outside that argument (the face-free vertex
        // search can pair one off this face's boundary), and the record
        // it made is its answer.
        if !at_ends.is_empty() {
            Some(lies(LyingEnds::Paired, held_here()))
        } else {
            all(Placement::Recorded).then_some(lies(LyingEnds::Inside, true))
        }
    };
    if let Some((circle, round)) = circle {
        if boundary_meets_circle_only_at(y, face, round, &at_ends, band)? {
            return Ok(interior_clear());
        }
        if let [(_, Some(wu)), (_, Some(wv))] = placed {
            let (dir, _) = curve.walk_tangents(
                x.get_half_edge(e.record().he_plus)
                    .ok_or_else(|| lost("an arc on a carrier: its half is lost"))?
                    .start
                    == ends[0].0,
            );
            if arc_chain_reaches(y, wu, wv, dir, circle, band)? {
                return Ok(Some(lies(LyingEnds::Paired, held_here())));
            }
        }
    }
    use super::carrier_cross::{BoundaryCrossing, boundary_crossing};
    Ok(
        match boundary_crossing(
            y,
            (x_is.other(), edge_key, true),
            face,
            curve.carrier(),
            curve.params(),
            &|other| a_row_and_its_rim((x, edge_key), (y, other), band),
            band,
        )? {
            BoundaryCrossing::At {
                t,
                p,
                at,
                margin,
                on_edge,
            } => Some(CurvedEvent::Pierce {
                t,
                p,
                at: StandsOn::on_boundary(at, margin)?,
                plane: None,
                chart: None,
                on_edge,
                node: None,
            }),
            BoundaryCrossing::Clear => interior_clear(),
            BoundaryCrossing::Unread => None,
            // Where the caller's frontier door stands for `None`.
            BoundaryCrossing::Touch(asked) => return Err(asked.at(x_is, face, edge_key)),
        },
    )
}

/// Whether `y` has a chain of circle arcs from `from` to `to`, the
/// first leaving `from` along `dir` and each next one along the last
/// one's arrival tangent ([`super::arcs::arcs_along`]), every vertex it
/// passes on the way decided on `circle` ([`geom::Curve3::on_carrier`]).
/// `to` itself is not decided: the caller paired it with an end of an
/// arc on that circle.
fn arc_chain_reaches<T: geom::StoresFoot>(
    y: &Body<T>,
    from: VertexKey,
    to: VertexKey,
    mut dir: geom_core::Vec3<T>,
    circle: &geom::Curve3<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    // A chain visits each edge of `y` at most once.
    let mut at = from;
    for _ in 0..y.edges().count() {
        // question-mark: not-a-search — arc_chain_reaches' walk reads each step from the last.
        let steps = super::arcs::arcs_along(y, at, dir, band)?;
        let [step] = steps[..] else {
            return Ok(false);
        };
        if step.to == to {
            return Ok(true);
        }
        let p = y
            .get_vertex(step.to)
            .and_then(|vd| y.get_point(vd.point))
            .copied()
            .ok_or(BooleanError::ClassificationInvariant {
                what: "an arc on a carrier: a chain vertex has no point",
            })?;
        match circle.on_carrier(p, T::zero(), band) {
            Ok(geom::OnCarrier::On { .. }) => {}
            Ok(geom::OnCarrier::Off) => return Ok(false),
            Err(refusal) => {
                return Err(circle_refusal(
                    AskedReading::of_chain_vertex(refusal),
                    AskedReading::raise,
                ));
            }
        }
        at = step.to;
        dir = step.arrival;
    }
    Ok(false)
}

/// A circle's on-carrier refusal ([`geom::Curve3::on_carrier`]): its
/// escalation, by its consumer's map. Only a spline walks, so on a circle an
/// [`geom::PieceWalkRefusal`] is a misread carrier.
pub(super) fn circle_refusal(
    asked: Option<AskedReading>,
    raise: impl FnOnce(AskedReading) -> BooleanError,
) -> BooleanError {
    asked.map_or(
        BooleanError::ClassificationInvariant {
            what: "a circle's on-carrier reading refused as a spline's walk",
        },
        raise,
    )
}

/// Whether `face`'s boundary meets `circle`, the whole carrier, nowhere
/// but at the vertices `at`: the boundary pass
/// ([`geom_brep::curve_face::read`]) over the circle, every meeting at one
/// of `at` — a vertex of the walk or a lone vertex, or an end of a
/// boundary edge — and no boundary edge on the circle's own curve.
///
/// Everything else answers `false`: a meeting inside a boundary edge or
/// at a vertex that is not one of `at`, a boundary edge along the circle,
/// a pass that escalates or cannot run, and a boundary edge whose curve
/// is not certified.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where `face`, a key the
/// caller carries, does not resolve, or where the pass reports a kernel
/// fault ([`geom_brep::curve_pair::MeetKind::Fault`]).
///
/// # Panics
///
/// Where a record past `face` does not resolve or a loop walk does not
/// close (D2 row 4): a torn curve is not an uncertified one. `y` is a
/// working copy an end placement may just have split an edge of, whose
/// links hold by [`crate::live::OPERATORS_KEEP_LINKS`].
fn boundary_meets_circle_only_at<T: geom::StoresFoot>(
    y: &Body<T>,
    face: FaceKey,
    circle: &geom::Circle<T>,
    at: &[VertexKey],
    band: Band,
) -> Result<bool, BooleanError> {
    use geom_brep::curve_face::{BoundaryRefusal, OnBoundary};
    use geom_brep::curve_pair::MeetKind;
    use geom_brep::curve_pair::{Hit, Span, SpanEnd};
    let Some(boundary) = crate::face_boundary::face_boundary(y, face)? else {
        return Ok(false);
    };
    let carrier = geom::Curve3::Circle(*circle);
    let whole = Span::new(&carrier, (T::zero(), circle.period().length())).endless();
    let reading = match boundary.read(&whole, band) {
        Ok(reading) => reading,
        Err(BoundaryRefusal::Met(MeetKind::Fault { what })) => {
            return Err(BooleanError::ClassificationInvariant { what });
        }
        Err(
            BoundaryRefusal::Escalated(_)
            | BoundaryRefusal::Met(MeetKind::Escalated(_) | MeetKind::Touch(_) | MeetKind::Unread(_)),
        ) => return Ok(false),
    };
    let only_at = reading.meetings.iter().all(|m| {
        at.contains(&match m.on_boundary {
            OnBoundary::Vertex(i) => boundary.edges[i].start.0,
            OnBoundary::Lone(i) => boundary.lone[i].0,
            OnBoundary::Edge(i, Hit::End(SpanEnd::Start)) => boundary.edges[i].ends[0],
            OnBoundary::Edge(i, Hit::End(SpanEnd::Stop)) => boundary.edges[i].ends[1],
            OnBoundary::Edge(_, Hit::On { .. }) => return false,
        })
    });
    Ok(reading.shared.is_empty() && only_at)
}

/// Whether EVERY surface of a face the edge bounds is decided definitely
/// distinct from `face`'s carrier, read undeclared: by the carrier ladder,
/// or, for a spline parent the ladder has no description for, by
/// [`spline_off_carrier`]. One carrier, a refusal (an offset in band), a
/// spline not read off, or an `Approx` parent answers false.
fn parents_distinct_from<T: geom_brep::ScalarLanes>(
    x: &Body<T>,
    edge: &crate::entity::Edge,
    y: &Body<T>,
    face: FaceKey,
    band: Band,
) -> bool {
    [
        x.face_of_half_edge(edge.he_plus),
        x.face_of_half_edge(edge.he_minus),
    ]
    .into_iter()
    .all(|pf| {
        pf.is_some_and(|pf| {
            match super::carrier_pair::carrier_pair_relation(x, pf, y, face, band) {
                Ok(Ok(Some(geom_brep::CarrierRelation::Distinct))) => true,
                Err(super::carrier_pair::PairUnread::OutsideInventory) => {
                    match x.proven_face(pf).expect_described() {
                        geom::Surface::Nurbs(sheet) => {
                            spline_off_carrier(sheet, y.proven_face(face).expect_described(), band)
                        }
                        _ => false,
                    }
                }
                _ => false,
            }
        })
    })
}

/// **Whether spline sheet `sheet` lies on analytic `carrier` along no
/// piece**: true where every Bézier piece of the net (each cell between
/// consecutive distinct breakpoints of both knot vectors, whatever their
/// multiplicities) reads off `carrier`'s variety
/// ([`geom_brep::variety::Variety`], under `ReduceUnraisedRead::SplineSheetOffCarrier`).
///
/// False otherwise, which says only that the sheet is not certified off,
/// never that it lies on the carrier: a piece with every point on the
/// variety or in band, or a carrier the certificate does not hold for.
///
/// The certificate, and which carriers it holds for, is
/// [`geom_brep::variety`]'s; the schedule is this reading's: five
/// interior points of each piece.
fn spline_off_carrier<T: Decide>(
    sheet: &geom::NurbsSurface<T>,
    carrier: &geom::Surface<T>,
    band: Band,
) -> bool {
    use geom_brep::variety::{Piece, Variety};
    let Some(variety) = Variety::of(carrier) else {
        return false;
    };
    // Clamped, so the first and last runs are the domain's ends.
    let breaks = |knots: &geom_core::spline::Knots<T>| -> Vec<T> { knots.breakpoints().collect() };
    let (bu, bv) = (breaks(sheet.knot_values_u()), breaks(sheet.knot_values_v()));
    // The piece's centre, then four points about it, as fractions of
    // its two sides.
    let (quarter, half, three) = (T::from_f64(0.25), T::from_f64(0.5), T::from_f64(0.75));
    let fractions = [
        (half, half),
        (quarter, quarter),
        (three, three),
        (quarter, three),
        (three, quarter),
    ];
    let at = |a: T, b: T, f: T| a + (b - a) * f;
    bu.windows(2).all(|u| {
        bv.windows(2).all(|v| {
            let points: Vec<Point3<T>> = fractions
                .iter()
                .map(|&(fu, fv)| sheet.eval(at(u[0], u[1], fu), at(v[0], v[1], fv)))
                .collect();
            matches!(
                variety.read_piece(&points, ReduceUnraisedRead::SplineSheetOffCarrier, band),
                Ok(Piece::Off)
            )
        })
    })
}

/// **A spline sheet reads off a carrier only where every Bézier piece
/// does** ([`spline_off_carrier`]): a sheet that is a cylinder patch, or
/// that lies on the cylinder along one piece only, stays unread.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod spline_off_carrier_rows {
    use super::spline_off_carrier;
    use geom::{NurbsSurface, Surface};
    use geom_core::spline::{KnotVector, Knots};
    use geom_core::{Band, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn cylinder() -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    /// A quarter turn about `z` (exact, rational in `u`) through rows of
    /// `(radius, height)`, on clamped `knots_v` of `degree_v`.
    fn sheet(rows: &[(f64, f64)], knots_v: Vec<f64>, degree_v: usize) -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(knots_v, degree_v).unwrap();
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for (dir, wu) in [((1.0, 0.0), 1.0), ((1.0, 1.0), w), ((0.0, 1.0), 1.0)] {
            for &(r, z) in rows {
                control.push(Point3::new(r * dir.0, r * dir.1, z));
                weights.push(wu);
            }
        }
        NurbsSurface::new(Knots::from(ku), Knots::from(kv), control, weights).unwrap()
    }

    /// **A torus carrier reads the sheet off**: a sheet clear of a ring
    /// torus reads off. The ring is the surface's (`geom::RingTorus`),
    /// decided where the torus was minted, so no torus whose `R − r` is
    /// in band reaches this reader.
    #[test]
    fn a_sheet_clear_of_a_ring_torus_reads_off() {
        let s = sheet(
            &[(1.2, 0.5), (1.3, 0.6), (1.4, 0.7)],
            vec![0.0, 0.0, 0.1, 1.0, 1.0],
            1,
        );
        let torus = |major_radius: f64| Surface::Torus {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 10.0), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(major_radius, 1.0, geom_core::Tol::witness()),
        };
        // The torus holds its ring: nothing classifies its half `R − r`
        // under any row (`geom_core::k_stats::margin_watch`, bit for bit).
        // The fixture's own mint does, so it is made before the watch.
        let ring = torus(3.0);
        let watch = geom_core::k_stats::margin_watch::watch(&[3.0 - 1.0]);
        assert!(
            spline_off_carrier(&s, &ring, band()),
            "a ring torus far off"
        );
        assert_eq!(watch.finish(), [], "the ring half decided again");
    }

    #[test]
    fn a_sheet_off_the_cylinder_on_every_piece_reads_off() {
        let s = sheet(
            &[(1.0, 0.0), (1.2, 0.1), (2.0, 1.0)],
            vec![0.0, 0.0, 0.1, 1.0, 1.0],
            1,
        );
        assert!(spline_off_carrier(&s, &cylinder(), band()));
    }

    #[test]
    fn a_sheet_that_is_a_cylinder_patch_stays_unread() {
        let s = sheet(
            &[(1.0, 0.0), (1.0, 0.1), (1.0, 1.0)],
            vec![0.0, 0.0, 0.1, 1.0, 1.0],
            1,
        );
        assert!(!spline_off_carrier(&s, &cylinder(), band()));
    }

    /// The first piece, `v ∈ [0, 0.1]`, is the cylinder; the second
    /// leaves it. A point off on the second piece says nothing of the
    /// first, and a split of `[0, 1]` into equal cells misses the
    /// breakpoint.
    #[test]
    fn a_sheet_on_the_cylinder_along_one_piece_stays_unread() {
        let s = sheet(
            &[(1.0, 0.0), (1.0, 0.1), (2.0, 1.0)],
            vec![0.0, 0.0, 0.1, 1.0, 1.0],
            1,
        );
        assert!(!spline_off_carrier(&s, &cylinder(), band()));
    }

    /// The same across a crease: a double knot at `0.3` of a quadratic,
    /// the cylinder below it and a flare above.
    #[test]
    fn a_sheet_on_the_cylinder_up_to_a_crease_stays_unread() {
        let knots = vec![0.0, 0.0, 0.0, 0.3, 0.3, 1.0, 1.0, 1.0];
        let on = [(1.0, 0.0), (1.0, 0.15), (1.0, 0.3), (2.0, 0.6), (3.0, 1.0)];
        assert!(!spline_off_carrier(
            &sheet(&on, knots.clone(), 2),
            &cylinder(),
            band()
        ));
        let off = [(1.0, 0.0), (1.1, 0.15), (1.0, 0.3), (2.0, 0.6), (3.0, 1.0)];
        assert!(spline_off_carrier(
            &sheet(&off, knots, 2),
            &cylinder(),
            band()
        ));
    }
}

/// **A sheet reads off only where a point is decided off the carrier's
/// whole variety** ([`spline_off_carrier`]): a spindle, whose residual
/// sees one of its two sheets, a sheet in band on every piece, and the
/// cone's mirror nappe all stay unread.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod spline_off_carrier_review_rows {
    use super::spline_off_carrier;
    use geom::{NurbsSurface, Surface};
    use geom_core::spline::{KnotVector, Knots};
    use geom_core::{Band, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A quarter turn about `z` of the rational profile `rows` of
    /// `(radius, height, weight)` in one meridian half-plane, a single
    /// Bézier piece of degree `rows.len() - 1` in `v`.
    fn revolved(rows: &[(f64, f64, f64)]) -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let p = rows.len() - 1;
        let mut kv = vec![0.0; p + 1];
        kv.extend(vec![1.0; p + 1]);
        let kv = KnotVector::clamped(kv, p).unwrap();
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for (dir, wu) in [((1.0, 0.0), 1.0), ((1.0, 1.0), w), ((0.0, 1.0), 1.0)] {
            for &(r, z, wv) in rows {
                control.push(Point3::new(r * dir.0, r * dir.1, z));
                weights.push(wu * wv);
            }
        }
        NurbsSurface::new(Knots::from(ku), Knots::from(kv), control, weights).unwrap()
    }

    /// An apple spindle (`R = 0.5`, `r = 1`) and the exact revolved
    /// meridian arc from 90° to 150°, across the apex at 120°. Below the
    /// apex (`v < 0.5`) the sheet IS the spindle's sheet over an open
    /// set; past it the meridian circle runs on into the other sheet of
    /// the same algebraic torus, which the spindle's residual reads off.
    /// The sheet lies on the carrier over an open set, so it must not
    /// read distinct from it.
    #[test]
    fn a_sheet_on_a_spindle_across_its_apex_stays_unread() {
        let spindle = Surface::Spindle {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            sheet: geom::SpindleSheet::fixture(0.5, 1.0, geom_core::Tol::witness()),
        };
        let (c, s) = (0.5_f64, 0.0_f64);
        let at = |deg: f64| {
            let t = deg.to_radians();
            (c + t.cos(), s + t.sin())
        };
        let (p0, p2) = (at(90.0), at(150.0));
        let half = 30.0_f64.to_radians();
        let mid = 120.0_f64.to_radians();
        let p1 = (c + mid.cos() / half.cos(), s + mid.sin() / half.cos());
        let s = revolved(&[
            (p0.0, p0.1, 1.0),
            (p1.0, p1.1, half.cos()),
            (p2.0, p2.1, 1.0),
        ]);
        // The premise: the sheet's lower part is on the spindle.
        let on = s.eval(0.5, 0.25);
        let r = geom_brep::implicit::implicit_residual(&spindle, on);
        assert!(
            r.abs() < 1e-12,
            "the sheet's lower part lies on the spindle: {r}"
        );
        assert!(
            !spline_off_carrier(&s, &spindle, band()),
            "a sheet on the spindle over an open set reads distinct from it"
        );
    }

    /// Each other carrier the gate admits reads a sheet off it as
    /// distinct, and a sheet on it as unread: a plane, a sphere and a ring
    /// torus, each with an exact rational sheet lying on it.
    #[test]
    fn a_plane_a_sphere_and_a_ring_torus_read_a_sheet_off_them_and_not_one_on_them() {
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z(), Vec3::unit_x()),
        };
        let flat = revolved(&[(1.0, 0.5, 1.0), (2.0, 0.5, 1.0)]);
        let raised = revolved(&[(1.0, 1.0, 1.0), (2.0, 1.0, 1.0)]);
        assert!(!spline_off_carrier(&flat, &plane, band()));
        assert!(spline_off_carrier(&raised, &plane, band()));

        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let cap = revolved(&[(1.0, 0.0, 1.0), (1.0, 1.0, w), (0.0, 1.0, 1.0)]);
        let wall = revolved(&[(1.0, 0.0, 1.0), (1.0, 1.0, 1.0)]);
        assert!(!spline_off_carrier(&cap, &sphere, band()));
        assert!(spline_off_carrier(&wall, &sphere, band()));

        let torus = Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let tube = revolved(&[(2.5, 0.0, 1.0), (2.5, 0.5, w), (2.0, 0.5, 1.0)]);
        let above = revolved(&[(2.0, 1.0, 1.0), (2.0, 2.0, 1.0)]);
        assert!(!spline_off_carrier(&tube, &torus, band()));
        assert!(spline_off_carrier(&above, &torus, band()));
    }

    /// A cylinder patch pushed out by half the band's escalation: every
    /// point is in band, none off, so the sheet stays unread.
    #[test]
    fn a_sheet_in_band_of_the_cylinder_stays_unread() {
        let b = band();
        let d = 0.5 * b.escalate();
        assert!(b.zero() < d, "the band has room between its edges");
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let s = revolved(&[(1.0 + d, 0.0, 1.0), (1.0 + d, 1.0, 1.0)]);
        assert!(!spline_off_carrier(&s, &cylinder, b));
    }

    /// A sheet on the cone's MIRROR nappe, and one through the apex onto
    /// it: both lie on the double cone, so both stay unread.
    #[test]
    fn a_sheet_on_the_cones_mirror_nappe_stays_unread() {
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        let mirror = revolved(&[(1.0, -1.0, 1.0), (2.0, -2.0, 1.0)]);
        assert!(!spline_off_carrier(&mirror, &cone, band()));
        let through = revolved(&[(1.0, 1.0, 1.0), (-1.0, -1.0, 1.0)]);
        assert!(!spline_off_carrier(&through, &cone, band()));
        // And a sheet off it does read off: the rows can go red.
        let off = revolved(&[(1.0, -2.0, 1.0), (2.0, -1.0, 1.0)]);
        assert!(spline_off_carrier(&off, &cone, band()));
    }
}

/// The door's escalation, unlocated: the planar lane's for
/// [`crossing_unstored`], and a row's for [`wall_crossing`].
fn door_escalates<T: geom_core::Real>(asked: AskedReading) -> Result<SpanVerdict<T>, BooleanError> {
    Err(asked.raise())
}

/// The planar lane's nappe handler for [`span_verdict`]: a plane has no
/// nappe, so it is never called.
fn no_nappe<T: geom_core::Real>(
    nappe: Escalation<ConeNappeRead>,
) -> Result<SpanVerdict<T>, BooleanError> {
    Err(AskedReading::of_wall_nappe(nappe, true).raise())
}

/// **How a meeting strictly inside an edge's span stands on a face**: in
/// it, or on the cell of its boundary the trim placed the meeting on, by
/// the margin that decided it there. `None` is a landing decided without
/// one (a node's, on an edge that reads through it).
#[derive(Debug, Clone, Copy)]
pub(super) enum StandsOn {
    In(MintedBy),
    OnEdge(EdgeKey, Option<OnEdgeAt>),
    OnVertex(VertexKey, Option<OnEdgeAt>),
}

impl StandsOn {
    /// A meeting the trim placed at `at`, `on` the margin of a boundary
    /// landing and `by` how the edge meets the face in its interior.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] for a meeting placed
    /// outside the face, which is no event of it.
    fn landed(
        at: FaceContainment,
        on: Option<OnEdgeAt>,
        by: MintedBy,
    ) -> Result<Self, BooleanError> {
        Ok(match at {
            FaceContainment::In => Self::In(by),
            FaceContainment::OnEdge(edge) => Self::OnEdge(edge, on),
            FaceContainment::OnVertex(vertex) => Self::OnVertex(vertex, on),
            FaceContainment::Out => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a crossing placed outside the face's trim was split",
                });
            }
        })
    }

    /// A meeting read on the face's boundary, at the cell `at` by `margin`.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] for a meeting placed off
    /// the boundary.
    fn on_boundary(at: FaceContainment, margin: OnEdgeAt) -> Result<Self, BooleanError> {
        Ok(match at {
            FaceContainment::OnEdge(edge) => Self::OnEdge(edge, Some(margin)),
            FaceContainment::OnVertex(vertex) => Self::OnVertex(vertex, Some(margin)),
            FaceContainment::In | FaceContainment::Out => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a meeting read on a face's boundary was placed off it",
                });
            }
        })
    }
}

/// What the certified carrier × wall roots say about ONE edge span.
#[derive(Debug, Clone, Copy)]
pub(super) enum SpanVerdict<T: geom_core::Real> {
    /// A definite crossing strictly inside the span, which the trim
    /// placed at `at` in this face.
    Pierce { t: T, p: Point3<T>, at: StandsOn },
    /// A certified root set (two for a line, or a circle on a sphere;
    /// two or four for a circle on a wall or a torus, a conic on a cone,
    /// or a line on a torus), none of them STRICTLY INSIDE the span on
    /// this face: each lies outside the span, sits at one of its ends, or
    /// lands on the carrier outside the face's trim or on the cone's
    /// other nappe. Distinct certified roots also
    /// certify that the edge does not LIE on the carrier (a line: not a
    /// ruling of a wall or a cone, and no line lies on a sphere or a
    /// torus; a
    /// circle on a sphere or a wall answers [`Self::LiesOn`], and on a torus a
    /// certified count needs a pole definitely off the torus, which a
    /// circle lying on it has nowhere), which is what separates a chord
    /// from an on-carrier edge. What the
    /// absence of an interior crossing licenses depends on the
    /// endpoints, so the caller decides — an endpoint incidence is
    /// still an event, it is just not an interior one.
    NoInterior,
    /// The [`Self::NoInterior`] case with its crossing ACCOUNTED FOR: at
    /// least one root lies strictly inside the span, every such root
    /// was placed on the carrier and definitely OUTSIDE this face's
    /// trim, and no root sits at either end. It is `NoInterior` in every
    /// respect a caller that accepts `NoInterior` reads; what it adds is
    /// for the straddling span, whose endpoint signs PROMISE a crossing
    /// — here the promise is kept, on the carrier, off this face. A
    /// `NoInterior` with no such root cannot keep it, and that
    /// contradiction still keeps the door.
    Elsewhere,
    /// The span LIES on the surface, the curve × face pose's `Lies`: a
    /// conic whose residual is a zero constant, a ruling of a wall or a
    /// generator of a cone ([`geom_brep::roots::Roots::On`]; in band it
    /// escalates there).
    LiesOn,
    /// The span definitely misses the surface, the pose's `Apart`: a line
    /// parallel to a wall's axis off it included.
    Miss,
    /// The crossing reading left windows (stretches it could not read, a
    /// touch's in-band arc), and every one is certified off this face
    /// ([`super::face_reading::face_crossings`]): the span meets the
    /// carrier there, if at all, outside the trim. Like [`Self::Miss`] it accounts for no
    /// crossing of THIS face; unlike it, an endpoint the band puts ON the
    /// carrier is no contradiction.
    OffFace,
    /// The root door reached a limit ([`Unsettled`](geom_brep::roots::Unsettled)), or has no lane for
    /// the pair, and the caller keeps its own typed frontier door.
    Unsettled,
    /// A crossing strictly inside the span whose side of the face's trim is
    /// not read ([`super::face_reading::FaceCrossings::BesideTrim`]): as
    /// [`Self::Unsettled`], the frontier door saying what is not read.
    BesideTrim(super::TrimUnread),
    /// A root within the band of a cone's apex
    /// ([`Unsettled::AtApex`](geom_brep::roots::Unsettled::AtApex)): the caller refuses
    /// [`BooleanError::CrossingAtConeApex`].
    AtApex,
}

/// What the face reading made of a spline span against an analytic face
/// ([`spline_verdict`]).
struct SplineRead<T: geom_core::Real> {
    /// The span's event, a pierce at its stored parameter.
    verdict: SpanVerdict<T>,
    /// The lane's typed refusal where a window the face may hold, or a
    /// crossing's admission, refused: `verdict` is then
    /// [`SpanVerdict::Unsettled`], and a covered span may still defer.
    refusal: Option<BooleanError>,
}

/// `cross`'s answer for a span against an analytic face.
type CrossAnswer<T> =
    Result<geom_brep::curve_face::Crossings<T>, geom_brep::curve_face::CrossRefusal<T>>;

/// How many crossings strictly inside the span `answer` found, and
/// whether that is every one (an answer with no window).
fn inside_crossings<T: geom_core::Real>(answer: &CrossAnswer<T>) -> (usize, bool) {
    use geom_brep::curve_face::OnSpan;
    let (meetings, complete) = match answer {
        Ok(found) => (&found.meetings, true),
        Err(refusal) => (&refusal.found, false),
    };
    let inside = meetings
        .iter()
        .filter(|m| matches!(m.on_span, OnSpan::Inside))
        .count();
    (inside, complete)
}

/// **A spline span's crossing reading against an analytic face**, for
/// both lanes: the curve × face table's ring-composite arm
/// ([`geom_brep::curve_face::cross()`]), read before anything is stored,
/// so a span that meets the face nowhere stores nothing at any scalar.
///
/// # Errors
///
/// [`BooleanError::EdgeCarrierUnsupported`] at `site` where there is no
/// arm (`net` is `None`: a spiric).
fn spline_cross<T: crate::props::AtRestPolicy>(
    (x, x_is, edge_key): (&Body<T>, Operand, EdgeKey),
    (face, surface): (FaceKey, &geom::Surface<T>),
    (carrier, net, params): (&geom::Curve3<T>, Option<&geom::NurbsCurve3<T>>, (T, T)),
    site: super::EdgeCarrierSite,
    band: Band,
) -> Result<CrossAnswer<T>, BooleanError> {
    if net.is_none() {
        return Err(BooleanError::EdgeCarrierUnsupported {
            operand: x_is,
            edge: x
                .split_root(edge_key, |_| false)
                .map_err(BooleanError::SplitLineage)?,
            face,
            face_of: x_is.other(),
            site,
        });
    }
    let span = geom_brep::curve_pair::Span::new(carrier, params);
    Ok(geom_brep::curve_face::cross(&span, surface, band))
}

/// **A spline span's event against an analytic face**, for both lanes
/// (C5's curve × face clause): `answer` ([`spline_cross`]) read through
/// the face's trim by the lanes' one event reading ([`span_verdict`]).
/// A meeting at an end is the end's, which the lane reads by its vertex.
/// Each crossing inside the span is a proposal, stored through the
/// storing door before it is placed (DUAL-DESIGN DL5.2): admitted where
/// the scalar certifies, by its base's check on the value channel at a
/// dual. A window the face may hold,
/// and a crossing the door does not admit, are the lane's refusal:
/// `raise`'s where it was read in the band,
/// [`BooleanError::SplineCrossingUnsettled`] otherwise. A reading the
/// kernel does not have
/// ([`geom_brep::curve_pair::MeetFault::Unsupported`]) is the typed
/// frontier, [`BooleanError::CurvedPierceUnsupported`], as in the plane and
/// curved lanes: the operands are sound for all it says. A face whose own
/// frame or meter does not read
/// ([`geom_brep::curve_pair::MeetFault::SurfaceUnread`]) is the operand's
/// invalid input.
///
/// # Errors
///
/// [`BooleanError::InvalidInput`] for a degenerate face,
/// [`BooleanError::CrossingNotStored`] where the door's side at this
/// scalar is not built, and [`span_verdict`]'s.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: rides the sweep's seam to
// face_reading::face_crossings; reads no bracket of its own
fn spline_verdict<T: Bounds + crate::props::AtRestPolicy>(
    (x, x_is, edge_key): (&Body<T>, Operand, EdgeKey),
    (y, face, surface): (&Body<T>, FaceKey, &geom::Surface<T>),
    (carrier, params, named): (&geom::Curve3<T>, (T, T), EdgeEnds),
    answer: CrossAnswer<T>,
    band: Band,
    raise: &impl Fn(AskedReading) -> BooleanError,
) -> Result<SplineRead<T>, BooleanError> {
    use geom_brep::curve_face::{CrossWhy, StoreRefusal};
    use geom_brep::curve_pair::MeetFault;
    use geom_core::solved::Unadmitted;
    let unsettled = |u| spline_unsettled((x, x_is, edge_key), face, u);
    let refusal = core::cell::RefCell::new(None);
    let refuse = |typed| {
        *refusal.borrow_mut() = Some(typed);
        Ok(SpanVerdict::Unsettled)
    };
    let frontier = |trim| BooleanError::CurvedPierceUnsupported {
        operand: x_is,
        face,
        edge: edge_key,
        band,
        trim,
    };
    let refused = |why: CrossWhy| {
        refuse(match (AskedReading::of_spline_window(&why, named), why) {
            (
                _,
                CrossWhy::Method {
                    fault: MeetFault::SurfaceUnread { datum },
                    ..
                },
            ) => {
                return Err(BooleanError::InvalidInput {
                    operand: x_is.other(),
                    what: datum,
                });
            }
            (
                _,
                CrossWhy::Method {
                    fault: MeetFault::Unsupported { .. },
                    ..
                },
            ) => frontier(None),
            (Some(asked), _) => raise(asked),
            (
                None,
                CrossWhy::Method {
                    fault: MeetFault::Unsettled(u),
                    ..
                },
            ) => unsettled(u)?,
            (None, _) => unsettled(geom_brep::roots::Unsettled::Tangency)?,
        })
    };
    let unstored = |why: StoreRefusal| match why {
        why if let Some(asked) = AskedReading::of_store(&why) => refuse(raise(asked)),
        StoreRefusal::Unadmitted(Unadmitted::Outside { .. }) | StoreRefusal::Unbracketed(_) => {
            Err(BooleanError::ClassificationInvariant {
                what: StoreRefusal::UNHELD,
            })
        }
        StoreRefusal::Unadmitted(Unadmitted::Off { row, .. }) => {
            refuse(unsettled(geom_brep::roots::Unsettled::Meter { row })?)
        }
        StoreRefusal::Unadmitted(Unadmitted::Unbounded { .. }) => {
            refuse(unsettled(geom_brep::roots::Unsettled::Reach)?)
        }
        StoreRefusal::Desync => Err(BooleanError::ClassificationInvariant {
            what: "a spline crossing's proposal was stored against another span or surface",
        }),
        why @ (StoreRefusal::NoFoot
        | StoreRefusal::NotBuilt { .. }
        | StoreRefusal::Unadmitted(Unadmitted::Undecided(_))
        | StoreRefusal::FlatSlope(_)) => Err(BooleanError::CrossingNotStored {
            operand: x_is.other(),
            face,
            why,
        }),
    };
    let beside = |why| {
        refuse(AskedReading::of_trim(why, named).map_or_else(|trim| frontier(Some(trim)), raise))
    };
    let span = geom_brep::curve_pair::Span::new(carrier, params);
    let verdict = span_verdict(
        (y, x_is.other(), face),
        surface,
        &span,
        answer,
        band,
        (
            &|nappe| Err(raise(AskedReading::of_spline_nappe(nappe))),
            &refused,
            &unstored,
            &beside,
        ),
    )?;
    Ok(SplineRead {
        verdict,
        refusal: refusal.into_inner(),
    })
}

/// [`BooleanError::SplineCrossingUnsettled`] for `x`'s edge against
/// `face` of the other operand, the edge named by its split root.
///
/// # Errors
///
/// [`BooleanError::SplitLineage`] where the edge's lineage does not read.
fn spline_unsettled<T: Decide>(
    (x, x_is, edge_key): (&Body<T>, Operand, EdgeKey),
    face: FaceKey,
    why: geom_brep::roots::Unsettled,
) -> Result<BooleanError, BooleanError> {
    Ok(BooleanError::SplineCrossingUnsettled {
        operand: x_is,
        edge: x
            .split_root(edge_key, |_| false)
            .map_err(BooleanError::SplitLineage)?,
        face,
        face_of: x_is.other(),
        why,
    })
}

/// **A spline span against a cylinder, cone, sphere or torus face**: the
/// curve × face table's ring-composite arm, read through the face's trim
/// ([`spline_verdict`]). The arm locates every crossing it answers, each
/// certified ON the carrier and apart from the others and from the span's
/// ends; a touch, a run along the carrier or a meeting at a crease is a
/// window. So, unlike a line's or a conic's arms, nothing here rests on
/// the residual's shape along the span.
///
/// - **Pierced**: the first crossing the face holds, at its admitted
///   parameter; one off its nappe or outside its trim is a sibling
///   face's. With no pierce, the span meets this face at most at its
///   ends, each ON end placed by [`vertex_on_curved_face`] under the
///   undeclared rule ([`Placement::undeclared_no_interior`]).
/// - **Off the face**: every window read off the face; the ends decide as
///   above, and the crossings outside the windows stand.
/// - **Refused**: a window the face may hold is the lane's refusal, a
///   span lying on the carrier among them, save under a cover with no end
///   on the carrier.
/// - **The one-sided cover** ([`edge_covers`]): the span lies in one
///   closed side of the carrier, so a crossing contradicts it, as does an
///   end off on the side no cover admits; both keep the door. Its ends
///   take the declared rule ([`Placement::declared`]), the interior clear
///   where the count settled or the meetings were placed off the face. A
///   span whose meetings the arm refused, with no end on the carrier,
///   touches the carrier, if at all, strictly inside, and is deferred to
///   its fragments ([`CurvedEvent::Deferred`]).
///
/// # Errors
///
/// [`spline_cross`]'s and [`spline_verdict`]'s, an escalation
/// [`BooleanError::CurvedPierceEscalated`];
/// [`BooleanError::CurvedPierceUnsupported`] as above.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: rides the sweep's seam to
// face_reading::face_crossings; reads no bracket of its own
#[allow(clippy::too_many_arguments)]
fn spline_wall_event<T: Decide + Bounds + crate::props::AtRestPolicy>(
    (x, x_is, edge_key, edge): (&Body<T>, Operand, EdgeKey, &crate::entity::Edge),
    y: &mut Body<T>,
    (carrier, net, params, surface): (
        &geom::Curve3<T>,
        &geom::NurbsCurve3<T>,
        (T, T),
        &geom::Surface<T>,
    ),
    [(u, pu), (v, pv)]: [End<T>; 2],
    face: FaceKey,
    (covers, declared): (&[super::CoverSide], &super::GluedPairs<T>),
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<CurvedEvent<T>, BooleanError> {
    let frontier = || BooleanError::CurvedPierceUnsupported {
        operand: x_is,
        face,
        edge: edge_key,
        band,
        trim: None,
    };
    let covered = !covers.is_empty();
    let side = if covered {
        VertexFaceRead::Covered
    } else {
        VertexFaceRead::Curved
    };
    let known = if covered {
        None
    } else {
        row_meetings((x, edge_key), surface, band)
    };
    let (inside, complete, SplineRead { verdict, refusal }) = if let Some(known) = known {
        let span = geom_brep::curve_pair::Span::new(carrier, params);
        let (inside, verdict) = on_known_points((y, face), (carrier, &span), &known, band, || {
            BooleanError::CurvedBooleanUnsupported {
                operand: x_is.other(),
                face,
                kind: surface.kind(),
            }
        })?;
        let refusal = None;
        (inside, true, SplineRead { verdict, refusal })
    } else {
        let answer = spline_cross(
            (x, x_is, edge_key),
            (face, surface),
            (carrier, Some(net), params),
            super::EdgeCarrierSite::CurvedCrossing,
            band,
        )?;
        let (inside, complete) = inside_crossings(&answer);
        if covered && inside > 0 {
            return Err(frontier());
        }
        let read = spline_verdict(
            (x, x_is, edge_key),
            (y, face, surface),
            (carrier, params, EdgeEnds::of(x_is, (face, side), [u, v])),
            answer,
            band,
            &|asked| asked.at(x_is, face, edge_key),
        )?;
        (inside, complete, read)
    };
    match verdict {
        SpanVerdict::Pierce { t, p, at } => {
            return Ok(CurvedEvent::Pierce {
                t,
                p,
                at,
                plane: None,
                chart: None,
                on_edge: None,
                node: None,
            });
        }
        // A crossing the trim does not place keeps the door.
        SpanVerdict::Unsettled if refusal.is_none() => return Err(frontier()),
        _ => {}
    }
    let refused = refusal.is_some();
    let mut ends = [None, None];
    let mut sides = [Sign::Zero; 2];
    for (i, (w, pw)) in [(u, pu), (v, pv)].into_iter().enumerate() {
        let decided = geom_core::k_stats::decide_reported(
            side,
            Margin::of(geom_brep::implicit_residual(surface, pw)),
            band,
        )
        .map_err(|undecided| {
            BooleanError::reading(undecided, |which| {
                edge_face_read(x, x_is, edge, face, declared, which)
            })
        })?;
        sides[i] = decided.sign;
        match decided.sign {
            Sign::Zero => {}
            sign if covers.iter().any(|c| c.admits(sign)) || !covered => continue,
            Sign::Positive | Sign::Negative => return Err(frontier()),
        }
        if refused {
            continue;
        }
        ends[i] = Some(vertex_on_curved_face(
            x_is,
            y,
            w,
            pw,
            face,
            decided.margin,
            contacts,
            band,
            tol,
        )?);
    }
    let on_carrier = sides.contains(&Sign::Zero);
    // The count of the crossings inside the span, where the arm read the
    // whole of it: with a window read off the face, the count inside the
    // window is unknown.
    let counted = match refusal {
        Some(_) if covered && !on_carrier => return Ok(CurvedEvent::Deferred),
        Some(refusal) => return Err(refusal),
        None => complete.then_some(inside),
    };
    if covered {
        return Placement::declared(ends, true).ok_or_else(frontier);
    }
    // Ends definitely off on opposite sides with an even count, or on one
    // side with an odd one, contradict the count. No row reaches this: it
    // only refuses more, and no fixture gives a certified count the ends
    // disagree with.
    if let Some(count) = counted
        && !on_carrier
        && (sides[0] != sides[1]) != (count % 2 == 1)
    {
        return Err(frontier());
    }
    Placement::undeclared_no_interior(ends).ok_or_else(frontier)
}

/// **A span's event against a face whose carrier it meets at `known` points
/// alone** ([`row_meetings`]): how many of them are inside the span, and the
/// first that the face holds, as [`spline_verdict`] answers it.
fn on_known_points<T: crate::props::AtRestPolicy>(
    (y, face): (&Body<T>, FaceKey),
    (carrier, span): (&geom::Curve3<T>, &geom_brep::curve_pair::Span<'_, T>),
    known: &[Point3<T>],
    band: Band,
    unread: impl Fn() -> BooleanError,
) -> Result<(usize, SpanVerdict<T>), BooleanError> {
    use geom_brep::curve_pair::Hit;
    let (mut inside, mut verdict) = (0, SpanVerdict::NoInterior);
    for &point in known {
        let on = span
            .contact(point, span.params().0, band)
            .map_err(|refusal| {
                AskedReading::of_division_point(&refusal).map_or_else(&unread, AskedReading::raise)
            })?;
        let Some(Hit::On { t, .. }) = on else {
            continue;
        };
        inside += 1;
        let p = carrier.eval(t);
        // question-mark: which — each known point is placed, and one that is not decided may be the
        // first that the face holds
        match place_crossing(y, face, p, None, band)? {
            Placed::Out | Placed::OffNappe => {}
            Placed::At(at, margin) if matches!(verdict, SpanVerdict::NoInterior) => {
                let at = StandsOn::landed(at, margin, MintedBy::Crossing)?;
                verdict = SpanVerdict::Pierce { t, p, at };
            }
            Placed::At(..) => {}
            Placed::Unplaced | Placed::NappeGap(_) => return Ok((inside, SpanVerdict::Unsettled)),
        }
    }
    Ok((inside, verdict))
}

/// Where a crossing of a curved face's carrier stands against the face
/// ([`place_crossing`]).
pub(super) enum Placed {
    /// On a cone's double cone, definitely off the face's own nappe: the
    /// carrier is crossed, not here.
    OffNappe,
    /// On the carrier and definitely outside the face's trim.
    Out,
    /// In the face or on its boundary ([`Landing::At`]).
    At(FaceContainment, Option<OnEdgeAt>),
    /// Whether it stands on the face's nappe falls in the band's gap: the
    /// cone door's own question, which the caller escalates located.
    NappeGap(Escalation<ConeNappeRead>),
    /// No verdict: definitely below the face's own nappe (off the double
    /// cone the crossing was certified on, two readings that part), or a
    /// trim the containment door could not read. The caller keeps its door.
    Unplaced,
}

/// **Where a certified crossing `p` of `face`'s carrier lands**, for every
/// lane that finds one ([`wall_crossing`], [`spline_wall_event`]): told
/// off a cone's far nappe first ([`cone_nappe`]; the roots are the DOUBLE
/// cone's, [`geom_brep::implicit_residual`]'s carrier), then placed in
/// the trim ([`landing`]).
///
/// # Errors
///
/// [`landing`]'s.
pub(super) fn place_crossing<T: geom_brep::ScalarLanes>(
    y: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
    nappe: Option<ConeNappe<T>>,
    band: Band,
) -> Result<Placed, BooleanError> {
    if let Some((cone, nappe)) = nappe {
        let off = geom_brep::cone_elevation(&cone, Some(nappe), p);
        match decide(ConeNappeRead::Own, Margin::of(off), band) {
            Ok(Sign::Positive) => return Ok(Placed::OffNappe),
            Ok(Sign::Zero) => {}
            Ok(Sign::Negative) => return Ok(Placed::Unplaced),
            // No row reaches this: a crossing whose nappe the band cannot
            // tell lies within a few gaps of the apex, where the root doors
            // answer only the apex's own double root (the carrier through
            // the apex, placed on its vertex) and refuse a root beside it
            // (`Unsettled::AtApex`), and the composite cannot read past the
            // band between it and the other sheet
            // (`work/splice/the-cone-nappe-gap-arm-has-no-reaching-row`).
            Err(diag) => return Ok(Placed::NappeGap(diag)),
        }
    }
    Ok(match landing(y, face, p, band)? {
        Landing::Unplaced => Placed::Unplaced,
        Landing::Out => Placed::Out,
        Landing::At(at, on) => Placed::At(at, on),
    })
}

/// The curved-wall crossing route: solve the certified roots — a
/// line's quadratic on a cylinder wall, a sphere or a cone, its quartic
/// on a torus, a circle's closed form on a sphere and its half-angle
/// quartic on a torus or a cylinder wall, an ellipse's degree-2 residual
/// on a sphere or a cylinder wall, a conic's degree-2 quadric form on a
/// cone, and an ellipse's degree-4 residual on a torus — keep the roots
/// the EDGE's span carries strictly inside, tell off a cone's roots on
/// the nappe its face does not lie on, and place the landing point in
/// the face's trim.
///
/// **Roots at the span's ends are deliberately NOT interior.** A root
/// the span's end rule gives an endpoint
/// ([`geom_brep::curve_pair::Span::place_root`], as `cross` places every
/// root: its chord to the end decided zero, or a run of the carrier
/// everywhere decided on the surface joining it to the end, whatever its
/// chord) is that endpoint's own incidence, and the endpoint rows own
/// those (they mint a v-f or v-v record rather than a split, which is
/// what a split at `t₀` could not do anyway — `split_edge`'s interiority
/// trilean refuses it). Folding the two together here would have made an
/// endpoint touch look like a crossing to every caller. A root near an
/// end the rule does not give it, its chord in the band's gap, is no
/// endpoint's: it is a window of `cross`'s refusal, read off the face or
/// escalated ([`crossing_refused`]). `named` is the vertex at each end of
/// the span that is an end of the edge.
///
/// **Every root is examined, and the FIRST interior one wins.** A
/// segment through a wall meets it twice (a torus up to four times);
/// the sweep splits at one root and re-queues both fragments against
/// the SAME face, so the rest are found on later passes — the shape the
/// conic × plane lane already uses, and the reason this function does
/// not return a set.
///
/// **No crossing on the face is one answer on the record**
/// (`FaceReadingRead::WindowHeld`, negative), for a caller that goes on alike
/// from every way there is to have none. A member places a crossing and reads
/// the point against the trim, where a box whose members' crossings lie apart
/// holds them in a window and reads that off the face. The record says what both
/// say, and not which way it was read. Where anything was left undecided the
/// whole reading stays. A caller that tells no crossing at all from one off the
/// face asks [`straddled_crossing`].
///
/// It is another question than [`super::carrier_touch::off_face`]'s, which is
/// asked of one window and says that no meeting in it is on the face.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: rides the sweep's seam to
// face_reading::face_crossings; reads no bracket of its own
#[allow(clippy::too_many_arguments)]
fn wall_crossing<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    operand: Operand,
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    t0: T,
    t1: T,
    named: EdgeEnds,
    band: Band,
    escalate: &impl Fn(AskedReading) -> Result<SpanVerdict<T>, BooleanError>,
) -> Result<SpanVerdict<T>, BooleanError> {
    let (verdict, none) = geom_core::k_stats::step(
        "the face holds no crossing strictly inside the span, however each was found and read off it",
        || {
            let (verdict, undecided) = geom_core::k_stats::rests_undecided(|| {
                wall_reading(
                    y,
                    face,
                    operand,
                    surface,
                    carrier,
                    t0,
                    t1,
                    named,
                    band,
                    escalate,
                    no_crossing_here,
                )
            });
            let none = no_crossing_here(&verdict) && !undecided;
            (verdict, none)
        },
        |(_, none)| *none,
    );
    if none {
        geom_core::k_stats::answered(
            super::face_reading::FaceReadingRead::WindowHeld,
            Sign::Negative,
        );
    }
    verdict
}

/// **[`wall_crossing`]'s verdict of a span whose ends straddle the wall**, whose
/// readings all stay. No crossing at all contradicts such ends, and refuses
/// ([`straddle_event`]), where a crossing off the face is no event. So here the
/// two are two answers, and the record says how the crossing was read.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: rides the sweep's seam to
// face_reading::face_crossings; reads no bracket of its own
#[allow(clippy::too_many_arguments)]
fn straddled_crossing<
    T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing + Bounds,
>(
    y: &Body<T>,
    face: FaceKey,
    operand: Operand,
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    t0: T,
    t1: T,
    named: EdgeEnds,
    band: Band,
    escalate: &impl Fn(AskedReading) -> Result<SpanVerdict<T>, BooleanError>,
) -> Result<SpanVerdict<T>, BooleanError> {
    wall_reading(
        y,
        face,
        operand,
        surface,
        carrier,
        t0,
        t1,
        named,
        band,
        escalate,
        |_| false,
    )
}

/// The reading of [`wall_crossing`] and [`straddled_crossing`]. Where
/// `of_whole_windows` says so of the verdict, it rests on nothing that a
/// bracketed crossing left undecided
/// ([`geom_brep::curve_face::cross_read_of_windows`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: rides the sweep's seam to
// face_reading::face_crossings; reads no bracket of its own
#[allow(clippy::too_many_arguments)]
fn wall_reading<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    operand: Operand,
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    t0: T,
    t1: T,
    named: EdgeEnds,
    band: Band,
    escalate: &impl Fn(AskedReading) -> Result<SpanVerdict<T>, BooleanError>,
    of_whole_windows: impl FnOnce(&Result<SpanVerdict<T>, BooleanError>) -> bool,
) -> Result<SpanVerdict<T>, BooleanError> {
    let span = geom_brep::curve_pair::Span::new(carrier, (t0, t1));
    let of_answer = |answer| {
        span_verdict(
            (y, operand, face),
            surface,
            &span,
            answer,
            band,
            (
                &|nappe| escalate(AskedReading::of_wall_nappe(nappe, !carrier.is_curved())),
                &|why| crossing_refused(why, (carrier, named), surface, escalate),
                &|why| crossing_unstored(why, (operand, face), escalate),
                &|why| match AskedReading::of_wall_trim(why, named) {
                    Ok(asked) => escalate(asked),
                    Err(trim) => Ok(SpanVerdict::BesideTrim(trim)),
                },
            ),
        )
    };
    geom_brep::curve_face::cross_read_of_windows(&span, surface, band, of_answer, of_whole_windows)
}

/// Whether the span's crossings were all read, and the face holds none of them
/// strictly inside it. Every window is off the face whole then. A pierce is not
/// among them, whatever its windows: a member says of the far crossing how it was
/// placed, so the records part, and what the box left undecided is what says that
/// a smaller one may leave the same.
fn no_crossing_here<T: geom_core::Real>(verdict: &Result<SpanVerdict<T>, BooleanError>) -> bool {
    matches!(
        verdict,
        Ok(SpanVerdict::NoInterior | SpanVerdict::Elsewhere | SpanVerdict::OffFace)
    )
}

/// **The storing door's refusal of a crossing against `face`, as the
/// sweep's** ([`geom_brep::curve_face::StoresCrossing`]): a candidate
/// read in the band's gap escalates as the crossing's own decision; a
/// proposal stored against another span or surface is a kernel fault;
/// anything else is [`BooleanError::CrossingNotStored`], a side of the
/// door that is not built among them.
///
/// # Errors
///
/// As above.
fn crossing_unstored<V>(
    why: geom_brep::curve_face::StoreRefusal,
    (operand, face): (Operand, FaceKey),
    escalate: &impl Fn(AskedReading) -> Result<V, BooleanError>,
) -> Result<V, BooleanError> {
    use geom_brep::curve_face::StoreRefusal;
    use geom_core::solved::Unadmitted;
    match why {
        why if let Some(asked) = AskedReading::of_store(&why) => escalate(asked),
        StoreRefusal::Desync => Err(BooleanError::ClassificationInvariant {
            what: "a crossing's proposal was stored against another span or surface",
        }),
        StoreRefusal::Unadmitted(Unadmitted::Outside { .. }) | StoreRefusal::Unbracketed(None) => {
            Err(BooleanError::ClassificationInvariant {
                what: StoreRefusal::UNHELD,
            })
        }
        why => Err(BooleanError::CrossingNotStored { operand, face, why }),
    }
}

/// **One edge span's event against a face, for both of the sweep's lanes**
/// (C5's curve × face clause): `answer`, `cross`'s for `span` against
/// `surface`, read through `face`'s trim by the face
/// reading ([`super::face_reading::face_crossings`]), as a
/// [`SpanVerdict`]. A crossing the storing door refuses is `unstored`'s
/// ([`crossing_unstored`]). A refused window is the lane's own map's
/// (`refused`: [`crossing_refused`] on a curved face, [`plane_refused`]
/// on a plane),
/// and a cone's nappe the band cannot call is `nappe`'s, the pair's root
/// decision.
/// The lanes differ only in the touch treatment (U4 §2.3): a touch strictly
/// inside the span that the face may hold is, on a plane, placed at its
/// point and split there like a crossing (the graze net); on a curved face
/// it is [`SpanVerdict::Unsettled`], the typed frontier. A touch at an end
/// of the span is that end's on a plane, as a crossing there is.
///
/// # Errors
///
/// The face reading's; a placement's; `refused`'s.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: rides the sweep's seam to
// face_reading::face_crossings; reads no bracket of its own
fn span_verdict<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing + Bounds>(
    (y, operand, face): (&Body<T>, Operand, FaceKey),
    surface: &geom::Surface<T>,
    span: &geom_brep::curve_pair::Span<'_, T>,
    answer: Result<geom_brep::curve_face::Crossings<T>, geom_brep::curve_face::CrossRefusal<T>>,
    band: Band,
    (nappe, refused, unstored, beside): (
        &impl Fn(Escalation<ConeNappeRead>) -> Result<SpanVerdict<T>, BooleanError>,
        &impl Fn(geom_brep::curve_face::CrossWhy) -> Result<SpanVerdict<T>, BooleanError>,
        &impl Fn(geom_brep::curve_face::StoreRefusal) -> Result<SpanVerdict<T>, BooleanError>,
        &impl Fn(super::face_reading::TrimWhy) -> Result<SpanVerdict<T>, BooleanError>,
    ),
) -> Result<SpanVerdict<T>, BooleanError> {
    // The sweep splits the edge at the crossing the face holds, so each
    // crossing the reading places is stored where it is placed, before it
    // is placed: a searched one through the storing door.
    let store = |place: &geom_brep::curve_face::Place<T>| place.stored(span, surface, band);
    // A carrier with no root lane against the surface (a spiric) is
    // `cross`'s whole-span window (`PoseRefusal::Unbuilt`), which the
    // face reading reads off the face like any
    // other window, and which keeps the door where the face may hold it.
    use super::face_reading::{FaceCrossings, FaceMeeting, face_crossings, place_meeting};
    let planar = matches!(surface, geom::Surface::Plane { .. });
    let meetings = match face_crossings((y, operand), face, surface, span, answer, &store, band)? {
        FaceCrossings::Lies => return Ok(SpanVerdict::LiesOn),
        FaceCrossings::Apart => return Ok(SpanVerdict::Miss),
        FaceCrossings::Refused(window) => return refused(window.why),
        FaceCrossings::Unstored(why) => return unstored(why),
        FaceCrossings::BesideTrim(why) => return beside(why),
        FaceCrossings::Met { meetings, windowed } => (meetings, windowed),
    };
    let (meetings, windowed) = meetings;
    // Whether some meeting sits at an end of the span, and whether some
    // crossing strictly inside it was placed outside this face's trim: the
    // two facts that tell [`SpanVerdict::Elsewhere`] from
    // [`SpanVerdict::NoInterior`]. The first crossing the face holds wins.
    let mut at_end = false;
    let mut crossed_elsewhere = false;
    for meeting in meetings {
        match meeting {
            FaceMeeting::End => at_end = true,
            // A touch at an end on a plane: that end's, as a crossing there
            // is; the vertex rows read it.
            FaceMeeting::TouchOnFace(None) if planar => at_end = true,
            // A touch inside the span on a plane: the graze net, placed at
            // its point and split there where the face holds it.
            FaceMeeting::TouchOnFace(Some((t, p))) if planar => {
                // question-mark: which — each meeting is placed until the first the face holds:
                // which crossing is the event.
                match place_meeting(y, operand, face, surface, p, None, band)? {
                    Placed::At(at, on) => {
                        let at = StandsOn::landed(at, on, MintedBy::Touch)?;
                        return Ok(SpanVerdict::Pierce { t, p, at });
                    }
                    // On the plane, outside the trim: no event here.
                    Placed::Out => {}
                    // The planar door answers a containment or refuses typed.
                    Placed::OffNappe | Placed::NappeGap(_) | Placed::Unplaced => {
                        return Err(BooleanError::ClassificationInvariant {
                            what: "the planar door placed a touch other than in or out of its trim",
                        });
                    }
                }
            }
            // A touch the face may hold: the curved face's typed frontier.
            FaceMeeting::TouchOnFace(_) => return Ok(SpanVerdict::Unsettled),
            FaceMeeting::Inside { t, p, placed } => match placed {
                Placed::Unplaced => return Ok(SpanVerdict::Unsettled),
                Placed::NappeGap(gap) => return nappe(gap),
                // The carrier is crossed, but not here.
                Placed::OffNappe | Placed::Out => crossed_elsewhere = true,
                Placed::At(at, on) => {
                    let at = StandsOn::landed(at, on, MintedBy::Crossing)?;
                    return Ok(SpanVerdict::Pierce { t, p, at });
                }
            },
        }
    }
    Ok(match no_pierce_verdict(crossed_elsewhere, at_end) {
        // Every window read off the face, and no crossing found accounts for
        // the span: the span meets the carrier, if at all, off this face.
        SpanVerdict::NoInterior if windowed => SpanVerdict::OffFace,
        verdict => verdict,
    })
}

/// **What a refused window of `cross`'s answer is to the curved lane**:
/// the one reading of [`geom_brep::curve_face::CrossWhy`] both of the
/// lane's maps take, [`crossing_refused`] (an edge against a face) and
/// [`covered_posture`] (a covered arc's posture), so the two never
/// disagree on a window. A method's fault is read through its group
/// ([`geom_brep::curve_pair::MeetFault::kind`]), as §2.3 says. Read in
/// this order:
///
/// - a fault ([`geom_brep::curve_face::CrossWhy::fault`]: a pose's
///   fault, readings that contradict, a carrier its arm does not read)
///   fails loud;
/// - a reading at a cone's apex (an apex spread the band cannot call, a
///   conic's apex rung in band, `Unsettled::AtApex`) is the apex's,
///   before any zero-band reading, so an apex in its zero band is still
///   the apex's;
/// - a pose rung in its zero band is a graze ([`WhyReading::ZeroBand`]),
///   in its escalation gap the pair's question ([`WhyReading::PoseGap`]);
/// - a method's sign in band ([`WhyReading::MethodSign`]), or a tangency
///   it could not settle ([`WhyReading::MethodTangency`]);
/// - an end of the span in the band's gap ([`WhyReading::End`]);
/// - anything else unread (a limit, a meter, a count the walk could not
///   hold, a walk that could not run, a pose with no closed form, a pair
///   with no lane) is a limit ([`WhyReading::Limit`]).
#[derive(Clone, Copy, Debug)]
enum WhyReading {
    /// A kernel fault.
    Fault(&'static str),
    /// A reading at a cone's apex.
    AtApex,
    /// A pose rung read in its zero band: a graze the class cannot call.
    ZeroBand,
    /// A pose rung read in its escalation gap.
    PoseGap(
        geom_brep::curve_face::PoseRung,
        geom_brep::curve_face::PoseMargin,
    ),
    /// A method's sign or touch read in band.
    MethodSign(geom_brep::curve_pair::MeetKind),
    /// An end of the span read in the band's gap.
    End(geom_brep::curve_face::CrossWhy),
    /// A tangency, or a span reading zero along it, the method could not
    /// settle.
    MethodTangency,
    /// A limit or a dispatch question: never a sign read in the band.
    Limit,
}

/// [`WhyReading`] of `why`, the carrier a line or not.
fn read_why(why: geom_brep::curve_face::CrossWhy, line: bool) -> WhyReading {
    use geom_brep::curve_face::{CrossWhy, PoseRefusal, PoseRung};
    use geom_brep::curve_pair::MeetKind;
    use geom_brep::roots::Unsettled;
    if let Some(what) = why.fault() {
        return WhyReading::Fault(what);
    }
    match why {
        CrossWhy::Pose(
            PoseRefusal::InBand {
                rung: PoseRung::ApexSpread,
                ..
            }
            | PoseRefusal::Meter {
                rung: PoseRung::ApexSpread,
                ..
            },
        ) => WhyReading::AtApex,
        CrossWhy::Pose(PoseRefusal::InBand {
            rung: PoseRung::Apex,
            ..
        }) if !line => WhyReading::AtApex,
        CrossWhy::Pose(refusal) if refusal.unsettled().is_some() => WhyReading::ZeroBand,
        CrossWhy::Pose(PoseRefusal::InBand { rung, diag }) => WhyReading::PoseGap(rung, diag),
        CrossWhy::Pose(
            PoseRefusal::Meter { .. } | PoseRefusal::KernelLimit(_) | PoseRefusal::Unbuilt(_),
        ) => WhyReading::Limit,
        // `fault()` caught it above.
        CrossWhy::Pose(PoseRefusal::Fault(what)) => WhyReading::Fault(what),
        CrossWhy::End { .. } => WhyReading::End(why),
        CrossWhy::Method { fault, .. } => match fault.kind() {
            kind @ (MeetKind::Escalated(_) | MeetKind::Touch(_)) => WhyReading::MethodSign(kind),
            MeetKind::Unread(unread) => match unread.fault() {
                geom_brep::curve_pair::MeetFault::Unsettled(Unsettled::AtApex) => {
                    WhyReading::AtApex
                }
                geom_brep::curve_pair::MeetFault::Unsettled(
                    Unsettled::Tangency | Unsettled::Degenerate,
                ) => WhyReading::MethodTangency,
                _ => WhyReading::Limit,
            },
            MeetKind::Fault { what } => WhyReading::Fault(what),
        },
    }
}

/// **A window of `cross`'s answer that the face may hold, as the curved
/// lane reads it** ([`read_why`], the lane's one reading): a fault fails
/// loud; an apex reading is [`SpanVerdict::AtApex`]; a rung or a method's
/// sign in the band's gap is the pair's escalation,
/// located by `escalate` ([`AskedReading::of_wall_pose`],
/// [`AskedReading::of_wall_method`]); an end of the span in the
/// gap is that vertex's where `named` names it, and else the pair's; a graze, a tangency the
/// method could not settle, and a limit keep the caller's frontier door
/// ([`SpanVerdict::Unsettled`]).
///
/// # Errors
///
/// `escalate`'s, and a fault's [`BooleanError::ClassificationInvariant`].
fn crossing_refused<T: Decide>(
    why: geom_brep::curve_face::CrossWhy,
    (carrier, named): (&geom::Curve3<T>, EdgeEnds),
    surface: &geom::Surface<T>,
    escalate: &impl Fn(AskedReading) -> Result<SpanVerdict<T>, BooleanError>,
) -> Result<SpanVerdict<T>, BooleanError> {
    let line = !carrier.is_curved();
    match read_why(why, line) {
        WhyReading::Fault(what) => Err(BooleanError::ClassificationInvariant { what }),
        WhyReading::AtApex => Ok(SpanVerdict::AtApex),
        WhyReading::PoseGap(rung, margin) => escalate(AskedReading::of_wall_pose(
            margin,
            rung,
            (line, surface.kind()),
        )),
        WhyReading::MethodSign(kind) => AskedReading::of_wall_method(kind, (line, surface.kind()))
            .map_or(Ok(SpanVerdict::Unsettled), escalate),
        WhyReading::End(why) => AskedReading::of_wall_end(&why, named, (line, surface.kind()))
            .map_or(Ok(SpanVerdict::Unsettled), escalate),
        WhyReading::ZeroBand | WhyReading::MethodTangency | WhyReading::Limit => {
            Ok(SpanVerdict::Unsettled)
        }
    }
}

/// **The vertices at a span's ends, for a refusal of one of them**
/// ([`geom_brep::curve_face::CrossWhy::End`]): the edge's operand, the face
/// it is read against, how the lane reads a vertex against that face, and
/// the vertex at each end, the start's first.
/// `None` at an end that is no vertex's: where a stretch beside a smooth
/// junction's rim is taken off the edge, the rest of the span begins at the
/// window's own bound, and moving a vertex is no lever on what is read
/// there, which keeps the crossing's decision.
#[derive(Clone, Copy, Debug)]
pub(super) struct EdgeEnds {
    operand: Operand,
    face: FaceKey,
    read: VertexFaceRead,
    vertices: [Option<VertexKey>; 2],
}

impl EdgeEnds {
    /// Both ends of an edge of `operand`, against `face` of the other,
    /// where a vertex is read as `read`.
    pub(super) fn of(
        operand: Operand,
        (face, read): (FaceKey, VertexFaceRead),
        vertices: [VertexKey; 2],
    ) -> Self {
        Self {
            operand,
            face,
            read,
            vertices: vertices.map(Some),
        }
    }

    /// These, with a window taken off the end `at`.
    fn windowed(mut self, at: geom_brep::curve_pair::SpanEnd) -> Self {
        use geom_brep::curve_pair::SpanEnd;
        let [start, stop] = &mut self.vertices;
        *match at {
            SpanEnd::Start => start,
            SpanEnd::Stop => stop,
        } = None;
        self
    }

    /// A span whose ends are no vertex's.
    #[cfg(test)]
    pub(super) fn unnamed() -> Self {
        Self {
            operand: Operand::A,
            face: FaceKey::default(),
            read: VertexFaceRead::Plane,
            vertices: [None; 2],
        }
    }

    /// The vertex at `end`, against the face, for the question an end in the
    /// band's gap is refused on.
    pub(super) fn at(self, end: geom_brep::curve_pair::SpanEnd) -> Option<super::EndAtFace> {
        use geom_brep::curve_pair::SpanEnd;
        let [start, stop] = self.vertices;
        let vertex = match end {
            SpanEnd::Start => start,
            SpanEnd::Stop => stop,
        }?;
        Some(super::EndAtFace {
            operand: self.operand,
            vertex,
            face: self.face,
            read: self.read,
        })
    }
}

/// What a line's crossing strictly inside it contradicts where its ends
/// do not straddle the plane (the planar lane's line arm).
const LINE_PIERCE_UNSTRADDLED: &str = "a crossing strictly inside a line whose ends, read on \
     the plane, do not straddle it: an end on the plane owns its root by the end rule, and two \
     ends on one side leave the line's offset no zero";

/// **A window of `cross`'s answer that a plane face may hold, as the
/// planar lane reads it**: a fault fails loud; a pose rung read in band (a
/// conic's plane parallel to the face's at an offset in band, its belly
/// grazing it, a line along it) is the coincidence of the span with the
/// plane (`coincidence`), the question the conic root lane escalated on; a
/// root the placement cannot place against an end is the crossing's
/// interiority ([`super::CrossingDecision::OnEdge`]),
/// two it cannot order their order
/// ([`super::CrossingDecision::Order`]);
/// an end of the span in the band's gap is that vertex's, as `named` names
/// it ([`BooleanDecision::EdgeEnd`]);
/// two roots within the band of each other (a tangency the method cannot
/// settle), a limit and a pair with no lane are the typed frontier
/// (`frontier`). Where the conic root lane inserted the two close roots
/// once, a window the face may hold now refuses (C5).
///
/// # Errors
///
/// Always: the window's refusal.
pub(super) fn plane_refused<T: geom_core::Real>(
    why: geom_brep::curve_face::CrossWhy,
    named: EdgeEnds,
    coincidence: impl Fn(geom_brep::curve_face::PoseMargin) -> AskedReading,
    frontier: impl Fn() -> BooleanError,
) -> Result<SpanVerdict<T>, BooleanError> {
    Err(plane_refusal(why, named, coincidence).unwrap_or_else(frontier))
}

/// [`plane_refused`]'s refusal, `None` where it is the typed frontier: for
/// a reader that leaves such a window unread rather than refusing on it.
pub(super) fn plane_refusal(
    why: geom_brep::curve_face::CrossWhy,
    named: EdgeEnds,
    coincidence: impl Fn(geom_brep::curve_face::PoseMargin) -> AskedReading,
) -> Option<BooleanError> {
    use geom_brep::curve_face::{CrossWhy, PoseRefusal};
    use geom_brep::curve_pair::MeetKind;
    if let Some(what) = why.fault() {
        return Some(BooleanError::ClassificationInvariant { what });
    }
    match why {
        CrossWhy::Pose(PoseRefusal::InBand { diag, .. }) => Some(coincidence(diag).raise()),
        CrossWhy::Pose(
            PoseRefusal::Meter { .. } | PoseRefusal::KernelLimit(_) | PoseRefusal::Unbuilt(_),
        ) => None,
        CrossWhy::Pose(PoseRefusal::Fault(what)) => {
            Some(BooleanError::ClassificationInvariant { what })
        }
        CrossWhy::End { .. } => AskedReading::of_plane_end(&why, named).map(AskedReading::raise),
        CrossWhy::Method { fault, .. } => match fault.kind() {
            MeetKind::Fault { what } => Some(BooleanError::ClassificationInvariant { what }),
            kind => AskedReading::of_plane_method(kind).map(AskedReading::raise),
        },
    }
}

/// **A covered arc's posture, read off its crossing reading**
/// ([`curved_face_arm`]'s covered rung, [`geom_brep::curve_face::cross()`]
/// on the arc's span, which is asked first whether it stands clear).
#[derive(Debug)]
enum CoveredPosture {
    /// `Positive`: clear, no event (`Apart`, or no meeting on the span);
    /// `Zero`: the zero posture (the span on the carrier, a touch, a
    /// meeting at an end, a pose rung read in its zero band, or a method's
    /// sign or an end in band or a tangency not settled, each of which
    /// under the cover is a touch); `Negative`: a crossing strictly inside the
    /// span, or a cone's apex on it, which the cover rules out.
    Sign(Sign),
    /// A pose rung's reading in the band's escalation gap: the
    /// coincidence the cover's posture cannot call.
    InBand(geom_brep::curve_face::PoseMargin),
    /// A reading at a cone's apex, a limit, or a pair with no lane: the
    /// frontier.
    Frontier,
    /// A fault: the kernel's, failing loud.
    Fault(&'static str),
}

/// [`CoveredPosture`] of `cross`'s answer. The pose's `Isolated` carries
/// no class on its own (on the ladder lane it says only that the method
/// reads the meetings), so the meetings decide it.
///
/// A refusal is read whole, as an answer is: every window by the lane's
/// one reading ([`read_why`]), and the meetings found outside them. A
/// fault in any window fails loud; a crossing found strictly inside the
/// span crosses, whatever the windows read; then any window that is a
/// limit, an apex or a torus outside its convention decides; then any
/// pose rung in its gap; and only where every window is a graze, a
/// method's sign or an end in band or a tangency not settled is the
/// posture the zero one.
///
/// **Why a method's sign or an end in band under a cover is the zero
/// posture.**
/// The cover certifies the arc's residual one-signed, so no point of the
/// arc crosses the carrier. A method reading in band, in the zero band
/// or in its escalation gap, says only that the arc comes within the band
/// somewhere: a touch or a clear miss, never a crossing. The zero
/// posture's treatment records no incidence a miss would not, so it never
/// builds a body a miss would not build: each endpoint is read by its own
/// side (on the carrier, its containment; off on the side the cover
/// certifies, no event; off on the other, the frontier), and an interior
/// it cannot see is deferred ([`CurvedEvent::Deferred`]) to the fragments
/// both member orders leave ([`settle_deferred`]). There a fragment that
/// clears or records settles it, and a pair nothing split refuses typed,
/// where a miss would have built: the cost of reading a near miss as a
/// touch is a typed refusal, never a different body. A pose rung in its
/// gap stays the coincidence refusal: it reads the pair's class, not one
/// side of it, and the cover's one-signed residual does not settle the
/// class.
fn covered_posture<T: Decide>(answer: &CrossAnswer<T>, line: bool) -> CoveredPosture {
    use geom_brep::curve_face::{Crossings, Meeting, MeetingKind, OnSpan, Pose};
    // A meeting at an end, by its chord or by its run, is that end's: under
    // the cover, the zero posture.
    let crosses =
        |m: &Meeting<T>| matches!((m.on_span, m.kind), (OnSpan::Inside, MeetingKind::Cross));
    match answer {
        Ok(Crossings {
            pose: Pose::Apart, ..
        }) => CoveredPosture::Sign(Sign::Positive),
        Ok(Crossings {
            pose: Pose::Lies(_),
            ..
        }) => CoveredPosture::Sign(Sign::Zero),
        Ok(Crossings {
            pose: Pose::Through(_),
            ..
        }) => CoveredPosture::Sign(Sign::Negative),
        Ok(Crossings { meetings, .. }) => CoveredPosture::Sign(if meetings.iter().any(crosses) {
            Sign::Negative
        } else if meetings.is_empty() {
            Sign::Positive
        } else {
            Sign::Zero
        }),
        Err(refusal) => {
            let readings: Vec<WhyReading> = refusal
                .windows
                .iter()
                .map(|w| read_why(w.why, line))
                .collect();
            if let Some(what) = readings.iter().find_map(|r| match r {
                WhyReading::Fault(what) => Some(*what),
                _ => None,
            }) {
                return CoveredPosture::Fault(what);
            }
            if refusal.found.iter().any(crosses) {
                return CoveredPosture::Sign(Sign::Negative);
            }
            if readings
                .iter()
                .any(|r| matches!(r, WhyReading::AtApex | WhyReading::Limit))
            {
                return CoveredPosture::Frontier;
            }
            if let Some(diag) = readings.iter().find_map(|r| match r {
                WhyReading::PoseGap(_, diag) => Some(*diag),
                _ => None,
            }) {
                return CoveredPosture::InBand(diag);
            }
            CoveredPosture::Sign(Sign::Zero)
        }
    }
}

/// **A straddling span's event, from its verdict** ([`curved_face_arm`]'s
/// straddle arm): its endpoints decided definitely on opposite sides of
/// the carrier, so the residual has a zero strictly inside the span.
///
/// # Errors
///
/// `frontier` and `at_apex`'s; [`BooleanError::ClassificationInvariant`]
/// where the verdict says no crossing (below).
fn straddle_event<T: geom_core::Real>(
    verdict: SpanVerdict<T>,
    frontier: impl Fn(Option<super::TrimUnread>) -> BooleanError,
    at_apex: impl Fn() -> BooleanError,
) -> Result<CurvedEvent<T>, BooleanError> {
    match verdict {
        SpanVerdict::Pierce { t, p, at } => Ok(CurvedEvent::Pierce {
            t,
            p,
            at,
            plane: None,
            chart: None,
            on_edge: None,
            node: None,
        }),
        // The straddle's crossing, found and certified OFF this face:
        // every root inside the span is on the carrier outside the trim,
        // and both ends are definitely off the carrier, so the span meets
        // this face nowhere. Where the crossing's incidence lives — a
        // sibling face on the same carrier, or no face of this operand —
        // is that face's pair, not this one.
        SpanVerdict::Elsewhere => Ok(CurvedEvent::None),
        // Every window the answer left was read off this face
        // (`face_crossings`): the straddle's crossing, which the certified
        // meetings did not place inside the span, lies in one of them, and
        // so off this face.
        SpanVerdict::OffFace => Ok(CurvedEvent::None),
        SpanVerdict::AtApex => Err(at_apex()),
        // **A straddle the answer says has no crossing fails loud** (U4
        // §2.3). What reaches this arm is three certified readings that
        // cannot all hold: both endpoint residuals decided definitely past
        // the band on OPPOSITE sides (the caller's match), so the residual,
        // continuous along the span, has a zero strictly inside it; and
        // `cross` answered with no window at all (`span_verdict` turns a
        // windowed `NoInterior` into `OffFace`), so its meetings are the
        // whole of its claim, and they place no crossing strictly inside
        // the span (`NoInterior`: none, or only one at an end the endpoint
        // signs put past the band), or none at all (`Miss`, `Apart`), or the
        // span on the carrier (`LiesOn`, `Lies`, which the definite
        // endpoint residuals rule out). An uncertain reading never reaches
        // here: it is a window (`OffFace` above, or a refusal the reading
        // returned as `Err`) or `Unsettled`, which keeps the door below. So
        // this is a contradiction between certified predicates, which must
        // not be resolved by picking one.
        SpanVerdict::NoInterior | SpanVerdict::Miss | SpanVerdict::LiesOn => {
            Err(BooleanError::ClassificationInvariant {
                what: "a span whose endpoints straddle a curved face's carrier was answered \
                       with no crossing strictly inside it and no window",
            })
        }
        SpanVerdict::Unsettled => Err(frontier(None)),
        SpanVerdict::BesideTrim(trim) => Err(frontier(Some(trim))),
    }
}

/// **What `cross` answers of `carrier`'s `span` against `surface`, a
/// refusal read through the one map from `CrossWhy`**
/// ([`crossing_refused`], off the answer's leading window), an
/// escalation as the plain [`BooleanError::Escalated`]: the rows' view
/// of a door's refusal, the sweep's own reading short of the face. A
/// torus convention refusal is located at a placeholder face.
#[cfg(test)]
pub(super) fn crossing_mapped<T: geom_brep::ScalarLanes>(
    carrier: &geom::Curve3<T>,
    span: (T, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Result<geom_brep::curve_face::Crossings<T>, SpanVerdict<T>>, BooleanError> {
    let on = geom_brep::curve_pair::Span::new(carrier, span);
    match geom_brep::curve_face::cross(&on, surface, band) {
        Ok(found) => Ok(Ok(found)),
        Err(refused) => crossing_refused(
            refused.leading().why,
            (carrier, EdgeEnds::unnamed()),
            surface,
            &|asked: AskedReading| Err(asked.raise()),
        )
        .map(Err),
    }
}

/// A cone's axis line from its apex, its slope, and the nappe a face
/// of it lies on.
pub(super) type ConeNappe<T> = (geom::Cone<T>, geom_brep::Nappe);

/// **The nappe a cone face lies on**, with the cone's apex, axis and
/// slope, for telling a root of the double cone off it
/// ([`geom_brep::cone_elevation`]); `None` for any other kind, and for a
/// face whose corners do not decide its nappe (corners on both sides of
/// its apex), which leaves the question to its trim. A corner station in
/// the band escalates, as the trim's own reading would, and a face the
/// sweep holds that does not resolve is the sweep's desync.
pub(super) fn cone_nappe<T: Decide>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Option<ConeNappe<T>>, BooleanError> {
    let &geom::Surface::Cone(cone) = surface else {
        return Ok(None);
    };
    match crate::offset_nappe::face_nappe_reading(y, face, band) {
        Ok(nappe) => Ok(Some((cone, nappe))),
        Err(NappeRefusal::Straddles { .. }) => Ok(None),
        Err(why @ NappeRefusal::Escalated(_)) => {
            Err(AskedReading::held(AskedReading::of_face_nappe(&why)))
        }
        Err(NappeRefusal::Stale) => Err(BooleanError::ClassificationInvariant {
            what: "the crossing layer read the nappe of a cone face the sweep holds, and \
                   the face did not resolve",
        }),
    }
}

/// The verdict of a root set with no pierce in this face: `Elsewhere`
/// only when some root strictly inside the span was placed outside the
/// trim AND no root sits at an end — the one case that accounts for a
/// straddle's crossing. A root set with no interior root (or with one at
/// an end) is `NoInterior`, which the straddle arm reads as a
/// contradiction and fails loud on ([`straddle_event`]).
fn no_pierce_verdict<T: geom_core::Real>(crossed_elsewhere: bool, at_end: bool) -> SpanVerdict<T> {
    if crossed_elsewhere && !at_end {
        SpanVerdict::Elsewhere
    } else {
        SpanVerdict::NoInterior
    }
}

/// Where a crossing of a curved face's carrier lands in the face
/// ([`landing`]).
enum Landing {
    /// In the face or on its boundary, `at`, by the margin that decided
    /// a boundary landing.
    At(FaceContainment, Option<OnEdgeAt>),
    /// On the carrier and definitely outside the face's trim.
    Out,
    /// No verdict: the caller keeps its door.
    Unplaced,
}

/// **Where the crossing point `p`, certified on `face`'s carrier, lands
/// in the face's trim** ([`crate::contain::placement_on_carrier`]).
///
/// The certificate decides another quantity than `p`'s offset (a root's
/// slack along its curve, an apex's gap from it, a glue), so `p` is settled
/// there ([`crate::held::Held::settled`]).
///
/// `Unplaced` is the chart door's honest remainder (a ringed face, a
/// boundary outside its outline classes, a full-period window outside
/// the band class), never "outside". **A landing point definitely OFF
/// the carrier is not "outside the trim" either**: the crossing was
/// certified ON the surface, so a point containment decides is off it
/// contradicts that certificate, a crossing the band cannot stand behind
/// at this pose. Reading it as a sibling face's crossing would step over
/// a real one, so it is `Unplaced` too, as is a boundary read the face
/// refuses (a lone-vertex loop, a loop it cannot walk, a chart refusal,
/// an arc's end its corners disagree with).
fn landing<T: geom_brep::ScalarLanes>(
    y: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
    band: Band,
) -> Result<Landing, BooleanError> {
    let crossing = crate::held::Held::settled(p);
    match crate::contain::placement_on_carrier(y, face, crossing, band) {
        // OffCarrier → Unplaced (contradicts the crossing's certificate).
        Ok((CurvedPlacement::OffCarrier | CurvedPlacement::Trim(None), _, _)) => {
            Ok(Landing::Unplaced)
        }
        Ok((CurvedPlacement::Trim(Some(FaceContainment::Out)), _, _)) => Ok(Landing::Out),
        Ok((CurvedPlacement::Trim(Some(at)), on, _)) => Ok(Landing::At(at, on)),
        Err(why @ crate::contain::ContainError::Escalated { .. }) => {
            Err(AskedReading::held(AskedReading::of_contain(&why)))
        }
        Err(crate::contain::ContainError::StaleFace(face)) => {
            crate::contain::driver_face_stale(face)
        }
        Err(
            crate::contain::ContainError::EmptyLoop(_)
            | crate::contain::ContainError::LoopUnreadable(_)
            | crate::contain::ContainError::Curved(_)
            | crate::contain::ContainError::RayExhausted(_)
            | crate::contain::ContainError::Uncrossable(_)
            | crate::contain::ContainError::ArcEndClearOfCorners(_),
        ) => Ok(Landing::Unplaced),
    }
}

/// What one edge×curved-face pair asks of the sweep.
#[derive(Debug, Clone, Copy)]
pub(super) enum CurvedEvent<T: geom_core::Real> {
    /// No event: the pair is definitely clear, or the crossing lies
    /// outside this face's trim.
    None,
    /// The arm recorded the event itself (the one-sided cover rung,
    /// whose endpoint treatment mints its own contacts), at an end that the
    /// face holds. Reported so the differential suite's accepted-pair
    /// channel still sees it.
    Recorded,
    /// The arm recorded no end that the face holds, and one at a vertex of the
    /// face's body ([`Placement::FaceFree`]): a record that the pair of a face
    /// holding the vertex makes too. `clear` is whether the pair was read
    /// clear: each end on the carrier is certified off the face, and the rest
    /// of the edge meets it nowhere.
    FaceFree { clear: bool },
    /// The arm read the edge against the face by its ends only: an edge
    /// lying on the carrier, or a covered arc touching it ([`MintedRule`]).
    /// `recorded` is whether it recorded a contact at an end that the face
    /// holds. A vertex a later split mints on the edge is read against the
    /// face under `on`
    /// ([`LyingIn::Curved`]).
    Lies { recorded: bool, on: OnCurved },
    /// A covered edge with no end on the carrier, whatever it meets on
    /// the face lying strictly inside it, at one point or several: the
    /// cover puts the edge in one closed side of the carrier, and neither
    /// the roots (a line on a cylinder or sphere) nor the interior
    /// question settled it ([`Placement::declared`]). The cover records endpoints
    /// only, so the sweep defers the pair ([`DeferredTouch`]) until both
    /// directions have run and then reads it again on the edge's
    /// fragments ([`settle_deferred`]).
    Deferred,
    /// The edge lies along a boundary edge of a spline face
    /// ([`spline_face`]), its ends recorded on that boundary. A vertex a
    /// later split mints on the edge is placed on it too
    /// ([`LyingIn::Along`]).
    Along {
        /// Whether it recorded a contact.
        recorded: bool,
    },
    /// A definite wall crossing at the carrier parameter `t`, whose
    /// point `p` the trim placed at `at`. The sweep splits the edge and
    /// records the contact exactly as it does for a conic × plane root.
    Pierce {
        t: T,
        p: Point3<T>,
        at: StandsOn,
        /// The bisector plane the crossing lies on, by its index in
        /// `node::bisectors`' order, where the sweep read an equal
        /// cylinder pair's wall through its planes ([`factored_crossing`]):
        /// the root of that plane's factor. The pierce reads the partner
        /// wall through it.
        plane: Option<usize>,
        /// The chart point a spline face's interior meeting was found and
        /// placed in the trim at: the pierce reads the face's normal there
        /// ([`ContactAcc::charts`]).
        chart: Option<(f64, f64)>,
        /// The meeting's parameter on the boundary edge `at` names, where
        /// a meeting reading put `p` inside it
        /// ([`super::carrier_cross::Held`]).
        on_edge: Option<super::carrier_cross::Held<T>>,
        /// The node of an equal cylinder pair's section the crossing is
        /// at, where the edge's two bisector-plane roots are one
        /// ([`factored_crossing`]): `p` is then the point the section
        /// value lists for it, which the split's vertex takes.
        node: Option<NodeTagged>,
    },
}

impl<T: geom_core::Real> CurvedEvent<T> {
    /// **What the event says that the pair holds** (`separating::NotShownApart`).
    /// An edge read lying in with nothing recorded is not answered: a vertex
    /// that a later split mints on it is read against the face
    /// ([`read_lying_in`]), and that reading may refuse.
    fn holds(&self) -> PairHolds {
        match self {
            Self::None | Self::FaceFree { clear: true } => PairHolds::Clear,
            Self::Recorded | Self::Pierce { .. } => PairHolds::SharesAPoint,
            Self::Lies { recorded, .. } | Self::Along { recorded } if *recorded => {
                PairHolds::SharesAPoint
            }
            Self::FaceFree { clear: false }
            | Self::Lies { .. }
            | Self::Along { .. }
            | Self::Deferred => PairHolds::Unanswered,
        }
    }

    /// A covered arm's [`Placement::declared`] answer for an edge it read
    /// by its ends, carrying how it read them.
    fn lying(self, on: OnCurved) -> Self {
        match self {
            Self::None | Self::FaceFree { .. } => Self::Lies {
                recorded: false,
                on,
            },
            Self::Recorded => Self::Lies { recorded: true, on },
            other => other,
        }
    }
}

/// Where one on-carrier endpoint's incidence lives.
///
/// The distinction between the last two is the whole point of this
/// type: `Elsewhere` is a CERTIFIED verdict — the face's region proved
/// the point is not in this face — whereas `Undecided` is the
/// containment door's honest remainder. A caller that reads them as
/// one thing refuses at a frontier for a pair that has no incidence to
/// begin with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Placement {
    /// The face holds the endpoint, and a contact record was written for it.
    Recorded,
    /// The face is not read to hold the endpoint, which coincides with a
    /// vertex of `y`: a v-v record was written, the one that the pair of a
    /// face holding the vertex writes. `off` is whether the point is
    /// certified off this face, as under [`Self::Elsewhere`]; `false` is no
    /// verdict from its trim.
    FaceFree { off: bool },
    /// The point is definitely not on this face and coincides with no
    /// vertex of `y`: its incidence, if it has one, belongs to another
    /// face on the same carrier, which the sweep visits separately.
    Elsewhere,
    /// No verdict — the containment door's remainder.
    Undecided,
}

impl Placement {
    /// Whether a contact record was written for the endpoint, whichever face
    /// holds it.
    const fn records(self) -> bool {
        matches!(self, Self::Recorded | Self::FaceFree { .. })
    }

    /// The event of an edge that wrote a record at one of its `ends`:
    /// [`CurvedEvent::Recorded`] where the face holds that end. Where it holds
    /// none, the pair is clear if every end on the carrier is certified off the
    /// face and `rest_clear` says that the edge meets it nowhere between them:
    /// what makes a pair with no record no event.
    fn recorded<T: geom_core::Real>(ends: [Option<Self>; 2], rest_clear: bool) -> CurvedEvent<T> {
        let mut on = ends.into_iter().flatten();
        if on.clone().any(|p| p == Self::Recorded) {
            return CurvedEvent::Recorded;
        }
        let off = |p| matches!(p, Self::Elsewhere | Self::FaceFree { off: true });
        CurvedEvent::FaceFree {
            clear: rest_clear && on.all(off),
        }
    }

    /// **The covered rungs' one rule**, in one place because all of
    /// them apply it: given each of an edge's endpoints as
    /// `Some(placement)` when the residual put it ON the carrier and
    /// `None` when it is honestly not this arm's business (definitely
    /// clear, or the arm has only one on-carrier end), does this pair
    /// record an event, have none here, wait for the edge's fragments,
    /// or keep the typed frontier (`None`)?
    ///
    /// - **any `Undecided`** keeps the door: an endpoint the containment
    ///   door could not place leaves the pair unknown. Only the truth
    ///   table below holds this end to end: `Undecided` needs an
    ///   on-carrier end on a face whose trim the chart door declines (a
    ///   ringed face) while every boundary edge is a line or a circle
    ///   (anything else answers `Unread` first), and the one such bore
    ///   tried — a full-turn collar less a partial-revolve wedge —
    ///   builds under every op
    ///   (`sweep/tests/wedge_through_a_full_turn_collar.rs`) without
    ///   ever placing an end `Undecided`: measured over the full suites
    ///   of `topo`, `sweep`, `mesh`, `editor-core` and `step-import`
    ///   and the tour at ε 1e-9 (all 48 of its poses among them), no
    ///   endpoint is placed `Undecided` anywhere, and the rule reads
    ///   one only in the truth-table rows below;
    /// - **any record** at an end is an event, whichever face holds the end
    ///   ([`Self::recorded`]);
    /// - **every on-carrier end `Elsewhere`** has placed nothing on this
    ///   face. That is no event only when `interior_clear` — the arm
    ///   certified the span's interior meets this face's boundary
    ///   nowhere ([`interior`]), so a span with both ends
    ///   outside the face lies wholly outside it. Without that
    ///   certificate an end ON the carrier keeps the door: an overlap
    ///   lying wholly inside this face's window, with both ends beyond
    ///   it, must not turn into a silent no-event;
    /// - **no end on the carrier**, the interior unseen, is deferred
    ///   ([`CurvedEvent::Deferred`]): whatever the edge meets on this
    ///   face, at one point or several, lies strictly inside it, and
    ///   the settle stage reads it again on the fragments both
    ///   directions leave.
    fn declared<T: geom_core::Real>(
        ends: [Option<Self>; 2],
        interior_clear: bool,
    ) -> Option<CurvedEvent<T>> {
        let on = ends.iter().flatten();
        if on.clone().any(|p| *p == Self::Undecided) {
            None
        } else if on.clone().any(|p| p.records()) {
            Some(Self::recorded(ends, interior_clear))
        } else if interior_clear {
            Some(CurvedEvent::None)
        } else if ends == [None, None] {
            Some(CurvedEvent::Deferred)
        } else {
            None
        }
    }

    /// **The undeclared `NoInterior` arms' one rule** — the mixed-sign
    /// span (one end ON the carrier) and the `(Zero, Zero)` chord. Given
    /// each ON end's placement (`None` for an end that is not on the
    /// carrier), the pair:
    ///
    /// - **records** if any end was recorded, whichever face holds it
    ///   ([`Self::recorded`]: a sibling's answer does not veto a real
    ///   incidence);
    /// - is **no event HERE** if every ON end is `Elsewhere`: the span
    ///   has no incidence strictly inside it on this face (`NoInterior`),
    ///   and each ON end is certified outside this face's trim;
    /// - otherwise keeps the typed door (`None`): an `Undecided` end is
    ///   not evidence of absence.
    ///
    /// An all-`Elsewhere` pair is eventless here, as it is under
    /// [`Self::declared`] with a clear interior: the distinct certified
    /// roots behind `NoInterior` exclude an on-carrier edge overlapping
    /// the window.
    fn undeclared_no_interior<T: geom_core::Real>(
        ends: [Option<Self>; 2],
    ) -> Option<CurvedEvent<T>> {
        let on = ends.iter().flatten();
        if on.clone().any(|p| p.records()) {
            Some(Self::recorded(ends, true))
        } else if on.clone().all(|p| *p == Self::Elsewhere) {
            Some(CurvedEvent::None)
        } else {
            None
        }
    }
}

/// The declared-cosurface rung's endpoint treatment: classify an
/// on-carrier vertex of `x` against the CURVED face and record the
/// planar posture's contact kinds — `OnVertex` ⇒ v-v, `OnEdge` ⇒
/// split `y`'s boundary edge at the (bitwise-shared) point and pair
/// the minted vertex, `In` ⇒ the v-f record, exactly as
/// [`vertex_on_face`] does on a plane.
///
/// **`Out` and no-verdict are DIFFERENT answers, and this door reports
/// them apart.** `curved_face_containment` answers `Out` from a
/// certified comparison — the point is off the carrier, or the face's
/// region excludes it — so `Out`
/// says the endpoint's incidence is not this pair's. It says nothing
/// about whether the endpoint has an incidence at all: on a carrier
/// shared by several faces the endpoint is a seam site, and the face
/// that holds it records it when the sweep reaches that pair. A
/// no-verdict is the opposite: the door could not express this face's
/// trim, so nothing at all is known and the caller's typed frontier is
/// the only honest answer.
#[allow(clippy::too_many_arguments)]
pub(super) fn vertex_on_curved_face<T: Decide + crate::props::AtRestPolicy>(
    x_is: Operand,
    y: &mut Body<T>,
    vx: VertexKey,
    px: Point3<T>,
    face: FaceKey,
    on_carrier: MarginDiag,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<Placement, BooleanError> {
    let held = crate::held::Held::decided(px, on_carrier);
    vertex_on_curved_face_at(x_is, y, vx, held, face, contacts, band, tol).map(|(p, _)| p)
}

/// **What puts a vertex on a face's surface.** Either way its record on
/// the face quotes its own offset, so a vertex that is there by its values
/// is a row of its own (`[coincidence.door]`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum OnFace {
    /// Its offset, decided at this margin.
    Read(MarginDiag),
    /// The glue's record: it is a corner of a face glued one carrier with
    /// the face. The offset is quoted for the row alone ([`quoted`]).
    Glue(MarginDiag),
}

/// **The margin a row quotes for a vertex the glue's record put on a
/// face**: its offset `off`, read under the name that would have decided
/// it, outside the log ([`geom_core::k_stats::quote`], ledger row F96).
/// Nothing turns on it, an offset in band included.
fn quoted<T: Decide>(name: VertexFaceRead, off: T, band: Band) -> MarginDiag {
    geom_core::k_stats::quote(name, Margin::of(off), band, "F96")
}

/// **A vertex at `p` held on a face's surface** by `on`. The glue's record
/// is another decision's zero, which the vertex's own offset need not
/// repeat: it may stand its face's error past the glue's.
fn held_by<T: Decide>(p: Point3<T>, on: OnFace) -> crate::held::Held<T> {
    match on {
        OnFace::Read(margin) => crate::held::Held::decided(p, margin),
        OnFace::Glue(margin) => crate::held::Held::settled_by(p, margin),
    }
}

/// [`vertex_on_curved_face`] of a vertex the caller holds on `face`'s
/// carrier, also naming the vertex of `y` a recorded v-v contact paired
/// `vx` with (`None` for a v-f record, or no record).
#[allow(clippy::too_many_arguments)]
fn vertex_on_curved_face_at<T: Decide + crate::props::AtRestPolicy>(
    x_is: Operand,
    y: &mut Body<T>,
    vx: VertexKey,
    held: crate::held::Held<T>,
    face: FaceKey,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<(Placement, Option<VertexKey>), BooleanError> {
    let px = held.point();
    let (placement, on, chart) = crate::contain::placement_on_carrier(y, face, held, band)
        .map_err(|e| esc(e, x_is.other(), face))?;
    let verdict = match placement {
        CurvedPlacement::Trim(v) => v,
        // Off the whole surface, against what holds the vertex on it.
        CurvedPlacement::OffCarrier => {
            return Err(BooleanError::ClassificationInvariant {
                what: "a vertex held on a curved face's surface reads definitely off it",
            });
        }
    };
    match verdict {
        Some(FaceContainment::OnVertex(vy)) => {
            push_vv(contacts, x_is, vx, vy, on);
            return Ok((Placement::Recorded, Some(vy)));
        }
        Some(FaceContainment::OnEdge(ey)) => {
            let wy = split_other_at_point(
                y,
                x_is.other(),
                ey,
                (px, None, on.and_then(|on| on.near)),
                super::Cell::Vertex(vx),
                band,
                tol,
                contacts,
            )?;
            push_vv(contacts, x_is, vx, wy, on);
            return Ok((Placement::Recorded, Some(wy)));
        }
        // Strictly inside the curved face: the same v-f record the
        // planar sweep writes ([`vertex_on_face`]).
        Some(FaceContainment::In) => {
            push_vf(contacts, x_is, vx, face, held.cited());
            if let Some(foot) = chart {
                contacts.chart_point(x_is, vx, face, foot.uv);
            }
            return Ok((Placement::Recorded, None));
        }
        // Definitely outside this face, or no verdict at all:
        // fall through to the face-free question below.
        Some(FaceContainment::Out) | None => {}
    }
    // Not on THIS face's boundary. One face-free question is still
    // decidable by the same row: coincidence with a vertex of `y`
    // anywhere (arena order, D9). An on-carrier edge is a candidate
    // against EVERY face sharing the carrier, and against the faces
    // whose trim does not hold the endpoint the honest answer is "the
    // event belongs elsewhere": a valid body's vertices lie on face
    // boundaries, never interior to a face, so a vertex hit certifies
    // the endpoint is a boundary site — and the v-v record is
    // face-free, so it is the SAME record the holding face's pair
    // produces (the accumulator dedups).
    //
    // **A miss here is not automatically the frontier, and the reason
    // is the pierce ring.** The "vertices lie on face boundaries"
    // premise above holds for an operand's OWN vertices, but a wall
    // pierce mints a vertex INTERIOR to the pierced face: after such a
    // split the pierced edge's fragment endpoint sits strictly inside
    // one face of the carrier and strictly outside every sibling
    // face, and no vertex of `y` is there to be found. So the two
    // answers are reported apart — a definite `Out` says "this face
    // has no incidence", a `None` says "no verdict at all" — and the
    // caller decides what each licenses.
    let off = matches!(placement, CurvedPlacement::Trim(Some(FaceContainment::Out)));
    if let Some((vy, on)) = super::vertex_at(y, px, band)? {
        push_vv(contacts, x_is, vx, vy, Some(on.into()));
        return Ok((Placement::FaceFree { off }, Some(vy)));
    }
    // Only an ON-carrier `Out` is a certified absence. An off-carrier
    // answer contradicts what holds the endpoint, and is no evidence that
    // the incidence lives elsewhere: it keeps the door.
    Ok((
        if off {
            Placement::Elsewhere
        } else {
            Placement::Undecided
        },
        None,
    ))
}

/// A containment read of `face`, a face of `operand`, refused. The body
/// is MID-OPERATION — a working copy the reduction has been splitting —
/// so the operand gate's at-rest verdict does not bind it, and every
/// arm but the stale face answers typed: a refusal the face door owns
/// is carried whole with the face it read.
pub(super) fn esc(e: ContainError, operand: Operand, face: FaceKey) -> BooleanError {
    match e {
        why @ ContainError::Escalated { .. } => AskedReading::held(AskedReading::of_contain(&why)),
        ContainError::Uncrossable(cause) => {
            BooleanError::ArcLoopContainmentUnsupported { operand, cause }
        }
        ContainError::StaleFace(face) => crate::contain::driver_face_stale(face),
        refusal @ (ContainError::RayExhausted(_)
        | ContainError::EmptyLoop(_)
        | ContainError::LoopUnreadable(_)
        | ContainError::Curved(_)
        | ContainError::ArcEndClearOfCorners(_)) => BooleanError::PointInFaceRefused {
            operand,
            face,
            refusal,
        },
    }
}

/// Orients a v-v contact: `x_is` names the operand `wx` lives in.
/// `on` is the margin that decided the two one.
fn push_vv(
    contacts: &mut ContactAcc,
    x_is: Operand,
    wx: VertexKey,
    wy: VertexKey,
    on: Option<OnEdgeAt>,
) {
    let c = match x_is {
        Operand::A => VvContact { a: wx, b: wy },
        Operand::B => VvContact { a: wy, b: wx },
    };
    let row = PendingRow::on(
        (x_is, super::Cell::Vertex(wx)),
        (x_is.other(), super::Cell::Vertex(wy)),
        on.map(|on| on.margin),
    );
    contacts.vv(c, row);
}

/// Records `vertex` of `x_is` on `face` of the other operand, decided
/// there by `on`.
fn push_vf(
    contacts: &mut ContactAcc,
    x_is: Operand,
    vertex: VertexKey,
    face: FaceKey,
    on: Option<MarginDiag>,
) {
    let row = PendingRow::on(
        (x_is, super::Cell::Vertex(vertex)),
        (x_is.other(), super::Cell::Face(face)),
        on,
    );
    contacts.vf(x_is, VfContact { vertex, face }, row);
}

/// Records `vertex` of `x_is`, which a split minted strictly inside `face`
/// of the other operand: `by` is how its edge meets the face there.
fn push_minted_in(
    contacts: &mut ContactAcc,
    x_is: Operand,
    vertex: VertexKey,
    face: FaceKey,
    by: MintedBy,
) {
    let row = PendingRow {
        minted: Some(by),
        ..PendingRow::on(
            (x_is, super::Cell::Vertex(vertex)),
            (x_is.other(), super::Cell::Face(face)),
            None,
        )
    };
    contacts.vf(x_is, VfContact { vertex, face }, row);
}

/// `dovertexonface`: an existing vertex of `x`, `held` on `face`'s
/// plane by its caller — classify it against the face and
/// record the contact kind. Returns
/// whether the exact predicates ACCEPTED an event (anything but `Out`)
/// — the differential suite's accepted-pair channel; recording changes
/// no classification.
#[allow(clippy::too_many_arguments)]
fn vertex_on_face<T: Decide + crate::props::AtRestPolicy>(
    x_is: Operand,
    y: &mut Body<T>,
    vx: VertexKey,
    held: crate::held::Held<T>,
    face: FaceKey,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<bool, BooleanError> {
    let px = held.point();
    let (placement, on, _) = crate::contain::placement_on_carrier(y, face, held, band)
        .map_err(|e| esc(e, x_is.other(), face))?;
    let at = match placement {
        // A plane answers neither.
        CurvedPlacement::OffCarrier | CurvedPlacement::Trim(None) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "a plane placed a vertex held on it off its carrier, or read no verdict",
            });
        }
        CurvedPlacement::Trim(Some(at)) => at,
    };
    match at {
        FaceContainment::Out => return Ok(false),
        FaceContainment::In => push_vf(contacts, x_is, vx, face, held.cited()),
        FaceContainment::OnEdge(ey) => {
            let wy = split_other_at_point(
                y,
                x_is.other(),
                ey,
                (px, None, on.and_then(|on| on.near)),
                super::Cell::Vertex(vx),
                band,
                tol,
                contacts,
            )?;
            push_vv(contacts, x_is, vx, wy, on);
        }
        FaceContainment::OnVertex(vy) => push_vv(contacts, x_is, vx, vy, on),
    }
    Ok(true)
}

/// Splits `x`'s `edge` at `t` where it crosses `by`, a cell of the
/// other operand, and logs the split, the lineage a carried
/// `(vertex, edge)` record follows onto the piece it rests on. Returns
/// the new vertex and the piece split off past it (`edge` keeps the
/// piece before it).
#[allow(clippy::too_many_arguments)]
fn split_at<T: Decide + crate::props::AtRestPolicy>(
    x: &mut Body<T>,
    x_is: Operand,
    edge: EdgeKey,
    t: T,
    by: super::Cell,
    tol: Tol,
    contacts: &mut ContactAcc,
) -> Result<(VertexKey, EdgeKey), BooleanError> {
    split_logged_pieces(x, x_is, edge, t, None, by, tol, contacts)
}

/// [`split_at`], the new vertex holding `at`'s bits where it is `Some`
/// ([`Body::split_edge_at`]). `x` holds no key at `at`: it is the other
/// operand's vertex or a crossing read against it, and the result's
/// vertex-vertex record ties the two operands' keys
/// (`ops::record_classes`).
#[allow(clippy::too_many_arguments)]
fn split_logged<T: Decide + crate::props::AtRestPolicy>(
    x: &mut Body<T>,
    x_is: Operand,
    edge: EdgeKey,
    t: T,
    at: Option<Point3<T>>,
    by: super::Cell,
    tol: Tol,
    contacts: &mut ContactAcc,
) -> Result<VertexKey, BooleanError> {
    split_logged_pieces(x, x_is, edge, t, at, by, tol, contacts).map(|(w, _)| w)
}

/// [`split_logged`], with the piece split off past the new vertex (the
/// split's second child; `edge` keeps the piece before it).
#[allow(clippy::too_many_arguments)]
fn split_logged_pieces<T: Decide + crate::props::AtRestPolicy>(
    x: &mut Body<T>,
    x_is: Operand,
    edge: EdgeKey,
    t: T,
    at: Option<Point3<T>>,
    by: super::Cell,
    tol: Tol,
    contacts: &mut ContactAcc,
) -> Result<(VertexKey, EdgeKey), BooleanError> {
    let created = match at {
        None => x.split_edge(edge, t, tol),
        Some(p) => x.split_edge_at(edge, t, p, tol),
    }
    .map_err(|source| BooleanError::CrossingInsertion {
        operand: x_is,
        edge,
        source: source.from_driver(),
    })?;
    contacts.splits.push(super::EdgeSplit {
        operand: x_is,
        parent: edge,
        vertex: created.vertex,
        child: created.new_edge,
        by,
    })?;
    Ok((created.vertex, created.new_edge))
}

/// Splits the OTHER solid's boundary edge at the (already-computed)
/// event point `p` — the both-edges-split lane that turns an edge-edge
/// crossing into a v-v pair. The new vertex holds `p`'s own bits, not
/// its carrier's at the parameter read back from `p`, so the pair it
/// joins (an existing vertex, or the piercing edge's split at `p`)
/// reads one point whichever operand's point the merge keeps. `by` is
/// the cell of the splitting operand that meets the edge at `p`.
///
/// Off a circle, the parameter is [`geom::Curve3::param_near`] anchored
/// at the span's MIDPOINT: a line's projection `t = (p − origin)·dir`,
/// an ellipse's eccentric anomaly, a spiric's tube angle. That
/// function carries the derivations and the reason an anchored read
/// needs no choice of turn; the midpoint is this site's anchor because
/// the parameter wanted is the one INSIDE the stored span, and within a
/// period the copy nearest the midpoint is exactly that one. Where
/// an interval enclosure of it is too wide to place `t` strictly inside
/// the span, `split_edge`'s own interiority trilean escalates.
///
/// On an ellipse the eccentric anomaly is that of `p`'s unit-coordinate
/// image, not of its foot: for a point `ε` off the carrier it names a
/// point up to `(1 + a/b)·ε` from `p`. The children certify against `p`
/// itself, so such a parameter refuses typed (`ResidualExceeded` at the
/// child's end) and never mints a child that misses its vertex
/// (`spline_face_rows::a_split_of_a_thin_ellipse_lands_where_it_was_read_or_refuses`).
///
/// On a circle, `p` must lie ON the carrier for the azimuth to name the
/// event. One foot ([`geom::Curve3::foot`]) answers both: the carrier's
/// own reading at it decides that `p` is on the circle
/// ([`geom::Foot::on_carrier`]), and its azimuth is the parameter, as
/// every other carrier's is [`point_param`]. Either is then read on the
/// turn about the span's middle
/// ([`geom_brep::curve_pair::Span::turn_about_middle`]), the naming of a point's
/// parameter in the span for every kind. The angular half of "on the ARC" is not repeated here: `split_edge`'s
/// interiority gate is exactly that question, metered in metres at the
/// radius.
///
/// A `Nurbs` carrier has no parameter of a point in closed form, so the
/// reading that placed `p` on the edge names it: `near` is the parameter it
/// placed the point at ([`OnEdgeAt::near`]), and the split is at the foot
/// found from there, read on the carrier as a circle's is. Nothing looks
/// for the point along the edge again, and one that no reading names a
/// parameter for refuses [`BooleanError::PointSplitCarrierUnsupported`],
/// its own variant because this precondition is NOT the operand gate's.
///
/// `held` is the parameter a meeting reading certified for `p` on this
/// edge ([`super::carrier_cross::Held`]): the split is made there, on any
/// carrier, and nothing above is read again. Against the carrier's
/// read-back of `p` it may move the children's stored interval at the
/// last bit (the vertex is `p` either way). The held one is the right
/// one: it is the reading that put `p` on this edge, and the read-back is
/// a second reading of the same point, which on a point within the band
/// of the carrier names a neighbouring parameter. A parameter read on
/// another edge is a broken invariant and refuses
/// ([`held_param`]).
#[allow(clippy::too_many_arguments)]
fn split_other_at_point<T: Decide + crate::props::AtRestPolicy>(
    y: &mut Body<T>,
    y_is: Operand,
    edge: EdgeKey,
    (p, held, near): (
        Point3<T>,
        Option<super::carrier_cross::Held<T>>,
        Option<f64>,
    ),
    by: super::Cell,
    band: Band,
    tol: Tol,
    contacts: &mut ContactAcc,
) -> Result<VertexKey, BooleanError> {
    if let Some(t) = held_param(held, edge)? {
        return split_logged(y, y_is, edge, t, Some(p), by, tol, contacts);
    }
    let curve = certified(y.edge(edge).ok_or(BooleanError::ClassificationInvariant {
        what: "an operand edge of a finished body does not resolve",
    })?)?
    .clone();
    // Where the foot is looked for: at the reading's own parameter where it
    // named one, and anywhere on a circle, whose foot is in closed form.
    let seed = match curve.carrier() {
        geom::Curve3::Circle(_) => {
            let (t0, t1) = curve.params();
            Some(geom::mid_param(t0, t1))
        }
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
        // place: the seed of a search whose answer is checked.
        _ => near.map(T::from_f64),
    };
    let t = if let Some(seed) = seed {
        match curve.carrier().on_carrier(p, seed, band) {
            Ok(geom::OnCarrier::On { t, .. }) => t.recorded(),
            // The caller placed the event ON this edge; a point
            // definitely off its carrier means two readings disagree,
            // which is a broken invariant, not a frontier.
            Ok(geom::OnCarrier::Off) => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "split point definitely off the carrier it was placed on",
                });
            }
            Err(refusal) => {
                return Err(match AskedReading::of_split_point(refusal) {
                    Some(asked) => asked.raise(),
                    // The walk that a spline alone takes could not run.
                    None => no_split_parameter(y, y_is, edge)?,
                });
            }
        }
    } else {
        point_param(y, y_is, edge, &curve, p)?
    };
    // The edge's turn, which its mint decided, is never over one
    // ([`geom_brep::SpanTurn`]), so the turn about the span's
    // middle is the one inside it.
    let t = geom_brep::curve_pair::Span::new(curve.carrier(), curve.params()).turn_about_middle(t);
    split_logged(y, y_is, edge, t, Some(p), by, tol, contacts)
}

/// **A held parameter on `edge`**: its parameter, where it was read on
/// `edge`.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where it was read on another
/// edge: the pass that minted it ([`super::carrier_cross::held_on`])
/// keeps it only for the edge the event names, so a mismatch is a caller
/// that carried it to the wrong edge, never a pose.
fn held_param<T: Copy>(
    held: Option<super::carrier_cross::Held<T>>,
    edge: EdgeKey,
) -> Result<Option<T>, BooleanError> {
    held.map(|h| {
        h.on(edge).ok_or(BooleanError::ClassificationInvariant {
            what: "a held split parameter carried to an edge it was not read on",
        })
    })
    .transpose()
}

/// **The parameter of `p` on `edge`'s curve**: its carrier's
/// [`geom::Curve3::param_near`] anchored at the span's midpoint, which
/// [`split_other_at_point`] reads on the branch inside the stored span.
/// `p` must lie on the carrier.
///
/// # Errors
///
/// [`BooleanError::PointSplitCarrierUnsupported`] on a spline carrier,
/// which has no point parameter; [`BooleanError::SplitLineage`] where
/// the edge's split root does not resolve while naming it.
fn point_param<T: Decide>(
    body: &Body<T>,
    operand: Operand,
    edge: EdgeKey,
    curve: &geom_brep::EdgeCurve<T>,
    p: Point3<T>,
) -> Result<T, BooleanError> {
    let (t0, t1) = curve.params();
    match curve.carrier().param_near(p, geom::mid_param(t0, t1)) {
        Some(t) => Ok(t),
        None => Err(no_split_parameter(body, operand, edge)?),
    }
}

/// The refusal of a point placed on `edge` whose parameter there no
/// reading gives.
///
/// # Errors
///
/// [`BooleanError::SplitLineage`] where the edge's split root does not
/// resolve while naming it.
fn no_split_parameter<T: Decide>(
    body: &Body<T>,
    operand: Operand,
    edge: EdgeKey,
) -> Result<BooleanError, BooleanError> {
    Ok(BooleanError::PointSplitCarrierUnsupported {
        operand,
        edge: body
            .split_root(edge, |_| false)
            .map_err(BooleanError::SplitLineage)?,
    })
}

/// An edge the sweep has yet to read, from face index `start` on.
/// `lying_in` holds the faces before `start` that an arm read the edge
/// lying in by its ends only ([`LyingIn`]): a split of the edge reads
/// the vertex it mints against them ([`read_then_requeue`]), whichever
/// lane splits it.
struct Pending {
    edge: EdgeKey,
    start: usize,
    lying_in: Vec<Lying>,
}

/// A face an edge lies in, read at the edge's ends only, and the rule a
/// vertex a later split mints on the edge is read against it under.
///
/// A conic or a spline lying in a face's plane (the pose's `Lies` on a plane) is not
/// recorded: reading a later split's vertex against that face turns
/// operations that build sound into refusals
/// (`a_rim_in_a_face_beside_a_resting_ridge_answers_every_op_as_before`,
/// `work/tang/a-vertex-minted-on-an-edge-lying-on-a-curved-face-is-unread.md`).
#[derive(Debug, Clone, Copy)]
enum LyingIn {
    /// A planar face the line lane's coplanar arm read the edge in: the
    /// vertex takes the planar side-then-[`vertex_on_face`] read.
    Plane(FaceKey),
    /// A curved face [`curved_face_arm`] read the edge on by its ends
    /// ([`CurvedEvent::Lies`]): the vertex is placed by
    /// [`vertex_on_curved_face`] and read under the arm's own rule.
    Curved(FaceKey, OnCurved),
    /// A spline face [`spline_face`] read the edge lying along the
    /// boundary of ([`CurvedEvent::Along`]): the vertex is placed on that
    /// boundary ([`along_boundary`]).
    Along(FaceKey),
}

/// A face an edge lies in, under the place of the pair that read it
/// ([`REDUCE_EDGE_FACES`]).
type Lying = ([usize; 2], LyingIn);

/// How [`curved_face_arm`] read an edge against a curved face by its
/// ends only, which a vertex a later split mints on the edge is read
/// under too ([`read_lying_in`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct OnCurved {
    rule: MintedRule,
    /// The reading the arm decides an end's side under.
    side: VertexFaceRead,
}

/// The rule an arm combined an edge's end placements under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MintedRule {
    /// The covered arms ([`Placement::declared`]): a line with both ends
    /// on the carrier, and an arc whose clearance is zero (on the carrier,
    /// or touching it with its ends off on the side the cover admits).
    /// `interior_clear` is whether the arm certified the edge's interior
    /// clear of the face's boundary, which every piece of the edge
    /// inherits.
    Declared { interior_clear: bool },
    /// [`lying_on`]'s rule for an arc or a ruling lying on the carrier,
    /// whose interior meets the face's boundary nowhere: where its ends
    /// placed it.
    LiesOn(LyingEnds),
    /// [`riding`]'s: the edge bounds a face glued one carrier with this
    /// one, so the vertex is on the carrier by the glue's record and no
    /// side is asked of it; the arm certified the edge's interior clear of
    /// the face's boundary.
    Rides,
}

/// Where [`lying_on`] placed an edge lying on the carrier, from its
/// ends, once its interior was certified clear of the boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LyingEnds {
    /// Every end certified outside the face: the edge lies wholly
    /// outside it.
    Outside,
    /// Every end recorded in the face, none paired with a vertex of the
    /// face's body: the edge lies wholly inside it.
    Inside,
    /// An end paired with a vertex of the face's body, which the
    /// inside/outside argument does not reach.
    Paired,
}

/// Why a minted vertex's read refuses ([`MintedRule::side`],
/// [`MintedRule::agrees`]).
#[derive(Debug, Clone, Copy, PartialEq)]
enum MintedRefusal {
    /// Its side against the carrier is in the band: the arm's own
    /// coincidence refusal ([`OnCurved::side`]).
    InBand(geom_core::Escalation<VertexFaceRead>),
    /// Its reading contradicts how the arm read the edge: the arm's
    /// frontier.
    Contradicts,
}

impl MintedRule {
    /// What a minted vertex's side against the carrier, `decided`, asks
    /// of its read: place it (`Some`, with the margin that put it on the
    /// carrier), or not (`None`), or refuse. Off the carrier it is no
    /// incidence under a cover, on the side the cover admits
    /// (`admitted`), as the arm takes an end there; on the other side, or
    /// on an edge [`lying_on`] took, which lies on the carrier, it
    /// contradicts the arm.
    fn side(
        self,
        decided: Result<geom_core::Decided, geom_core::Escalation<VertexFaceRead>>,
        admitted: impl Fn(Sign) -> bool,
    ) -> Result<Option<MarginDiag>, MintedRefusal> {
        let on = decided.map_err(MintedRefusal::InBand)?;
        match (on.sign, self) {
            (Sign::Zero, _) => Ok(Some(on.margin)),
            (side, Self::Declared { .. }) if admitted(side) => Ok(None),
            _ => Err(MintedRefusal::Contradicts),
        }
    }

    /// Whether a minted vertex placed `placed` on the face (`paired` when
    /// the record paired it with a vertex of the face's body) agrees with
    /// how the arm placed the edge. A minted vertex lies inside the edge,
    /// so under [`Self::LiesOn`] it lies where the edge does, but for a
    /// pairing, which the argument does not reach: placed elsewhere on an
    /// edge recorded wholly inside, or recorded unpaired on one wholly
    /// outside, is two certified answers contradicting.
    fn agrees(self, placed: Placement, paired: bool) -> bool {
        match self {
            Self::Declared { interior_clear } => {
                Placement::declared::<f64>([Some(placed), None], interior_clear).is_some()
            }
            Self::Rides => placed != Placement::Undecided,
            Self::LiesOn(ends) => match (ends, placed) {
                (_, Placement::Undecided) => false,
                (LyingEnds::Paired, _) | (LyingEnds::Outside, Placement::Elsewhere) => true,
                (LyingEnds::Inside, Placement::Recorded | Placement::FaceFree { .. }) => true,
                (LyingEnds::Outside, Placement::Recorded | Placement::FaceFree { .. }) => paired,
                (LyingEnds::Inside, Placement::Elsewhere) => false,
            },
        }
    }
}

/// Reads vertex `w` of `x`, at `p`, against planar `face` of `y`, `x`'s
/// slit tips at rest `tips` ([`vertex_on_plane`]): on the plane, it goes
/// to [`vertex_on_face`]. Returns whether it
/// recorded a contact; a side the band cannot decide refuses with the
/// pair's declaration `read` ahead of the question that refused.
#[allow(clippy::too_many_arguments)]
fn read_on_plane<T: Decide + crate::props::AtRestPolicy>(
    (x, x_is, tips): (&Body<T>, Operand, &SlitTips),
    y: &mut Body<T>,
    (w, p): End<T>,
    (face, plane): (FaceKey, &PlaneDesc<T>),
    declared: &super::GluedPairs<T>,
    read: &dyn Fn(Coincide) -> DeclarationRead,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<bool, BooleanError> {
    let (sign, on) = vertex_on_plane(
        (x, x_is, tips),
        (w, p),
        (y, face, plane),
        (plane.origin, plane.normal),
        declared,
        read,
        band,
    )?;
    if sign != Sign::Zero {
        return Ok(false);
    }
    let held = held_by(p, on);
    vertex_on_face(x_is, y, w, held, face, contacts, band, tol)
}

/// The swept solid `x`, its slit tips at rest, which operand it is, and
/// an edge of it with its key.
type XEdge<'a, T> = (
    &'a Body<T>,
    &'a SlitTips,
    Operand,
    EdgeKey,
    &'a crate::entity::Edge,
);

/// Reads `w`, a vertex a split minted on `edge` of `x`, against each
/// face of `lying_in` as the edge's ends were read, then requeues the
/// edge's two pieces from face index `next_face`, carrying `lying_in`
/// on. Every split goes on through here, so none skips the read.
#[allow(clippy::too_many_arguments)]
fn read_then_requeue<T: Decide + crate::props::AtRestPolicy>(
    worklist: &mut std::collections::VecDeque<Pending>,
    (x, tips, x_is, parent, edge): XEdge<'_, T>,
    y: &mut Body<T>,
    w: VertexKey,
    next_face: usize,
    lying_in: &[Lying],
    declared: &super::GluedPairs<T>,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<(), BooleanError> {
    read_lying_in(
        (x, tips, x_is, parent, edge),
        y,
        w,
        lying_in,
        declared,
        contacts,
        band,
        tol,
    )?;
    requeue(worklist, x, parent, w, next_face, lying_in)
}

/// The contact half of [`read_then_requeue`]: `w` of `x`, minted on
/// `edge` (`edge_key`), against each face of `y` in `lying_in`, under
/// the read each entry names ([`LyingIn`]).
///
/// # Errors
///
/// A side the band cannot decide refuses as the arm's own ends do; a
/// curved reading that contradicts the arm's ([`MintedRule`]) keeps its
/// frontier ([`BooleanError::CurvedPierceUnsupported`]).
#[allow(clippy::too_many_arguments)]
fn read_lying_in<T: Decide + crate::props::AtRestPolicy>(
    (x, tips, x_is, edge_key, edge): XEdge<'_, T>,
    y: &mut Body<T>,
    w: VertexKey,
    lying_in: &[Lying],
    declared: &super::GluedPairs<T>,
    contacts: &mut ContactAcc,
    band: Band,
    tol: Tol,
) -> Result<(), BooleanError> {
    let p = x.resolve_vertex_point(w, crate::live::Proven);
    mark_search(REDUCE_LYING_IN);
    for &(place, lies) in lying_in {
        // Whether the face holds the vertex, as the ends were asked.
        let mut examine = || match lies {
            LyingIn::Plane(face) => {
                let plane = crate::face_normal::face_plane(y, face).ok_or(
                    BooleanError::ClassificationInvariant {
                        what: "a face an edge lies in lost its plane",
                    },
                )?;
                let read = |which| edge_face_read(x, x_is, edge, face, declared, which);
                let on = read_on_plane(
                    (x, x_is, tips),
                    y,
                    (w, p),
                    (face, &plane),
                    declared,
                    &read,
                    contacts,
                    band,
                    tol,
                )?;
                if on {
                    contacts.line_lying((x_is, edge_key), face);
                }
                Ok(on)
            }
            // The vertex lies inside the edge, so on the boundary run the
            // edge lies along. Placing it may split `y`'s boundary edge,
            // as the curved arm's placement below may: a split of `y`
            // mints a vertex at a point of its own edge, which no reading
            // of `y` made before it in this sweep depends on.
            LyingIn::Along(face) => {
                along_boundary(x_is, y, (w, p), face, contacts, band, tol).map(|()| true)
            }
            LyingIn::Curved(face, on_curved) => {
                let surface = y.proven_face(face).expect_described();
                let frontier = BooleanError::CurvedPierceUnsupported {
                    operand: x_is,
                    face,
                    edge: edge_key,
                    band,
                    trim: None,
                };
                let off = geom_brep::implicit_residual(surface, p);
                let on = if on_curved.rule == MintedRule::Rides {
                    OnFace::Glue(quoted(on_curved.side, off, band))
                } else {
                    // The arm's own end side question, asked of the minted
                    // vertex.
                    let decided =
                        geom_core::k_stats::decide_reported(on_curved.side, Margin::of(off), band);
                    let covers = edge_covers(x, x_is, edge, face, declared);
                    let admitted = |sign| covers.iter().any(|c| c.admits(sign));
                    match on_curved.rule.side(decided, admitted) {
                        Ok(Some(margin)) => OnFace::Read(margin),
                        Ok(None) => return Ok(false),
                        Err(MintedRefusal::InBand(undecided)) => {
                            return Err(BooleanError::reading(undecided, |which| {
                                edge_face_read(x, x_is, edge, face, declared, which)
                            }));
                        }
                        Err(MintedRefusal::Contradicts) => return Err(frontier),
                    }
                };
                let (placed, paired) = vertex_on_curved_face_at(
                    x_is,
                    y,
                    w,
                    held_by(p, on),
                    face,
                    contacts,
                    band,
                    tol,
                )?;
                if !on_curved.rule.agrees(placed, paired.is_some()) {
                    return Err(frontier);
                }
                Ok(placed == Placement::Recorded)
            }
        };
        try_candidate(REDUCE_LYING_IN, place, || {
            examine().map(|on| (CandidateRead::of(on), ()))
        })?;
    }
    Ok(())
}

/// Requeues both children of a just-split edge (parent keeps the
/// leading span and its key; `w` is the minted vertex whose emanating
/// half-edge names the trailing child), from face index `next_face`,
/// each carrying `lying_in`.
fn requeue<T: Decide>(
    worklist: &mut std::collections::VecDeque<Pending>,
    x: &Body<T>,
    parent: EdgeKey,
    w: VertexKey,
    next_face: usize,
    lying_in: &[Lying],
) -> Result<(), BooleanError> {
    let emanating =
        x.get_vertex(w)
            .and_then(|v| v.emanating)
            .ok_or(BooleanError::ClassificationInvariant {
                what: "split vertex without emanating half-edge",
            })?;
    let child = x.get_half_edge(emanating).map(|h| h.edge).ok_or(
        BooleanError::ClassificationInvariant {
            what: "split child edge unresolvable",
        },
    )?;
    for edge in [parent, child] {
        worklist.push_back(Pending {
            edge,
            start: next_face,
            lying_in: lying_in.to_vec(),
        });
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod minted_rule_rows {
    //! **A vertex minted on an edge lying on a curved face reads under
    //! the arm's own rule** ([`MintedRule`]). Each row pins a refusal arm
    //! against the rule it would read under if the rules were swapped.
    use super::{LyingEnds, MintedRefusal, MintedRule, Placement};
    use geom_core::{Band, Margin, Sign, Tol};

    const CLEAR: MintedRule = MintedRule::Declared {
        interior_clear: true,
    };
    const UNCLEAR: MintedRule = MintedRule::Declared {
        interior_clear: false,
    };
    const INSIDE: MintedRule = MintedRule::LiesOn(LyingEnds::Inside);
    const OUTSIDE: MintedRule = MintedRule::LiesOn(LyingEnds::Outside);
    const PAIRED: MintedRule = MintedRule::LiesOn(LyingEnds::Paired);

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The side `residual` reads at the run's band.
    fn side(rule: MintedRule, residual: f64) -> Result<bool, MintedRefusal> {
        let band = band();
        let decided = geom_core::k_stats::decide_reported(
            crate::boolean::reduce::VertexFaceRead::Covered,
            Margin::of(residual),
            band,
        );
        rule.side(decided, |s| s == Sign::Positive)
            .map(|placed| placed.is_some())
    }

    /// An edge `lying_on` recorded wholly inside the face does not have a
    /// vertex outside it, nor one wholly outside a vertex recorded inside
    /// it, unpaired: two certified answers contradicting. A covered edge
    /// with its interior clear reads either as its own placement.
    #[test]
    fn a_vertex_placed_against_where_the_edge_lies_contradicts_it() {
        assert!(
            !INSIDE.agrees(Placement::Elsewhere, false),
            "inside, elsewhere"
        );
        assert!(
            CLEAR.agrees(Placement::Elsewhere, false),
            "covered, elsewhere"
        );
        assert!(
            !OUTSIDE.agrees(Placement::Recorded, false),
            "outside, recorded"
        );
        assert!(
            CLEAR.agrees(Placement::Recorded, false),
            "covered, recorded"
        );
        assert!(
            OUTSIDE.agrees(Placement::Recorded, true),
            "a pairing is its answer"
        );
        assert!(
            INSIDE.agrees(Placement::Recorded, false),
            "inside, recorded"
        );
        assert!(
            OUTSIDE.agrees(Placement::Elsewhere, false),
            "outside, elsewhere"
        );
        assert!(
            PAIRED.agrees(Placement::Elsewhere, false),
            "paired, elsewhere"
        );
    }

    /// Without the interior certificate a covered edge's vertex placed
    /// elsewhere keeps the door, where the certificate reads it outside.
    #[test]
    fn an_uncertified_interior_keeps_the_door_on_a_vertex_elsewhere() {
        assert!(!UNCLEAR.agrees(Placement::Elsewhere, false));
        assert!(UNCLEAR.agrees(Placement::Recorded, false));
    }

    /// No rule reads an undecided placement.
    #[test]
    fn an_undecided_placement_refuses_under_every_rule() {
        for rule in [CLEAR, UNCLEAR, INSIDE, OUTSIDE, PAIRED] {
            assert!(!rule.agrees(Placement::Undecided, false), "{rule:?}");
        }
    }

    /// Off the carrier on the side the cover admits, a covered edge's
    /// vertex is no incidence; an edge `lying_on` took lies on the
    /// carrier, so its vertex there contradicts it.
    #[test]
    fn a_vertex_off_on_the_admitted_side_is_no_incidence_only_under_a_cover() {
        assert_eq!(side(CLEAR, 1.0), Ok(false), "covered");
        assert_eq!(side(UNCLEAR, 1.0), Ok(false), "covered, uncertified");
        for rule in [INSIDE, OUTSIDE, PAIRED] {
            assert_eq!(side(rule, 1.0), Err(MintedRefusal::Contradicts), "{rule:?}");
        }
    }

    /// Off on the side no cover admits contradicts every rule.
    #[test]
    fn a_vertex_off_on_the_other_side_contradicts_every_rule() {
        for rule in [CLEAR, UNCLEAR, INSIDE, OUTSIDE, PAIRED] {
            assert_eq!(
                side(rule, -1.0),
                Err(MintedRefusal::Contradicts),
                "{rule:?}"
            );
            assert_eq!(
                side(rule, 0.0),
                Ok(true),
                "{rule:?}: on the carrier, placed"
            );
        }
    }

    /// In band refuses as the arm's ends do, under every rule: never no
    /// incidence and never the frontier.
    #[test]
    fn a_side_in_band_refuses_in_band_under_every_rule() {
        // Between the band's zero and escalate thresholds.
        let in_band = (band().zero() * band().escalate()).sqrt();
        for rule in [CLEAR, UNCLEAR, INSIDE, OUTSIDE, PAIRED] {
            assert!(
                matches!(side(rule, in_band), Err(MintedRefusal::InBand(_))),
                "{rule:?}: {:?}",
                side(rule, in_band)
            );
        }
    }
}

#[cfg(test)]
mod undeclared_rule_rows {
    //! **The undeclared `NoInterior` rule, over every placement pair.**
    //! Both undeclared arms — the mixed-sign span and the `(Zero, Zero)`
    //! span — call [`Placement::undeclared_no_interior`], so these rows
    //! hold the rule for both. The row a public fixture cannot reach is
    //! the `Undecided` one: an end on a face whose trim the chart door
    //! declines (a ringed face, a non-rectangular outline) is minted by
    //! no public fixture, so it is held here.
    #![allow(clippy::panic)]

    use super::{CurvedEvent, Placement};

    /// An end at a vertex of another face, certified off this one.
    const OFF: Placement = Placement::FaceFree { off: true };
    /// An end at a vertex, with no verdict from this face's trim.
    const UNREAD: Placement = Placement::FaceFree { off: false };

    fn rule(ends: [Option<Placement>; 2]) -> &'static str {
        match Placement::undeclared_no_interior::<f64>(ends) {
            Some(CurvedEvent::Recorded) => "record",
            Some(CurvedEvent::FaceFree { clear: true }) => "clear",
            Some(CurvedEvent::FaceFree { clear: false }) => "unread",
            Some(CurvedEvent::None) => "none",
            Some(
                CurvedEvent::Pierce { .. }
                | CurvedEvent::Deferred
                | CurvedEvent::Lies { .. }
                | CurvedEvent::Along { .. },
            ) => {
                panic!("the rule never pierces or holds")
            }
            None => "door",
        }
    }

    #[test]
    fn an_undecided_end_keeps_the_door_unless_the_other_end_recorded() {
        use Placement::{Elsewhere as E, Recorded as R, Undecided as U};
        let rows = [
            ([Some(R), Some(R)], "record"),
            ([Some(R), Some(E)], "record"),
            ([Some(R), Some(U)], "record"),
            ([Some(E), Some(E)], "none"),
            ([Some(E), Some(U)], "door"),
            ([Some(U), Some(E)], "door"),
            ([Some(U), Some(U)], "door"),
            // The mixed-sign span: one ON end.
            ([Some(R), None], "record"),
            ([None, Some(E)], "none"),
            ([Some(U), None], "door"),
            // An end that another face holds: this one is clear where each end
            // on the carrier is certified off it.
            ([Some(OFF), None], "clear"),
            ([Some(OFF), Some(E)], "clear"),
            ([Some(OFF), Some(R)], "record"),
            ([Some(OFF), Some(U)], "unread"),
            ([Some(UNREAD), Some(E)], "unread"),
        ];
        for (ends, want) in rows {
            assert_eq!(rule(ends), want, "{ends:?}");
        }
    }

    /// **The declared rule**: an `Undecided` end always keeps the door,
    /// an all-`Elsewhere` pair is no event only beside a certified clear
    /// interior, and an edge with no end on the carrier and no
    /// certificate waits for its fragments.
    #[test]
    fn the_declared_rule_reads_all_elsewhere_by_the_interior_certificate() {
        use Placement::{Elsewhere as E, Recorded as R, Undecided as U};
        let declared =
            |ends: [Option<Placement>; 2], clear| match Placement::declared::<f64>(ends, clear) {
                Some(CurvedEvent::Recorded) => "record",
                Some(CurvedEvent::FaceFree { clear: true }) => "clear",
                Some(CurvedEvent::FaceFree { clear: false }) => "unread",
                Some(CurvedEvent::None) => "none",
                Some(CurvedEvent::Deferred) => "defer",
                Some(
                    CurvedEvent::Pierce { .. }
                    | CurvedEvent::Lies { .. }
                    | CurvedEvent::Along { .. },
                ) => {
                    panic!("the rule never pierces or holds")
                }
                None => "door",
            };
        let rows = [
            ([Some(R), Some(E)], "record", "record"),
            ([Some(R), Some(U)], "door", "door"),
            ([Some(E), Some(E)], "door", "none"),
            ([Some(E), Some(U)], "door", "door"),
            ([Some(R), None], "record", "record"),
            ([None, Some(E)], "door", "none"),
            ([None, None], "defer", "none"),
            ([Some(OFF), None], "unread", "clear"),
            ([Some(OFF), Some(E)], "unread", "clear"),
            ([Some(OFF), Some(R)], "record", "record"),
            ([Some(OFF), Some(U)], "door", "door"),
            ([Some(UNREAD), None], "unread", "unread"),
        ];
        for (ends, unseen, clear) in rows {
            assert_eq!(declared(ends, false), unseen, "{ends:?}, interior unseen");
            assert_eq!(declared(ends, true), clear, "{ends:?}, interior clear");
        }
    }
}

#[path = "factored_crossing.rs"]
pub(super) mod factored_crossing;

#[cfg(test)]
#[path = "coplanar_conic_rows.rs"]
pub(super) mod coplanar_conic_rows;

#[cfg(test)]
#[path = "in_plane_rows.rs"]
mod in_plane_rows;

#[cfg(test)]
#[path = "inside_touch_rows.rs"]
mod inside_touch_rows;

#[cfg(test)]
#[path = "crossed_end_rows.rs"]
mod crossed_end_rows;
#[cfg(test)]
#[path = "curved_lane_spline_rows.rs"]
mod curved_lane_spline_rows;
#[cfg(test)]
#[path = "gap_end_lever_rows.rs"]
mod gap_end_lever_rows;
#[cfg(test)]
#[path = "off_face_crossing_rows.rs"]
mod off_face_crossing_rows;
#[cfg(test)]
#[path = "planar_lane_carrier_rows.rs"]
mod planar_lane_carrier_rows;
#[cfg(test)]
#[path = "planar_lane_rows.rs"]
mod planar_lane_rows;
#[cfg(test)]
#[path = "stored_meeting_rows.rs"]
mod stored_meeting_rows;

/// **A curved face's escalations read no declaration ahead of them, and
/// offer none**, on the review's executed raises (its
/// `probe_wall_roots_in_band_with_and_without_declaration`, adopted
/// here): an edge in the side face of a prism against a unit cylinder
/// wall, run through `curved_face_arm` with that side face undeclared,
/// declared `Tangent`, and declared `Rest`.
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod declaration_order_rows {
    use super::{ContactAcc, CurvedEvent, curved_face_arm};
    use crate::boolean::{
        BooleanDecision, BooleanError, Coincide, DeclarationRead, Glue, GluedPair, GluedPairs,
        Operand,
    };
    use crate::contact::GlueClass;
    use crate::test_support::finished;
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, prism_z};
    use geom_core::{Band, Point3, Tol};

    /// Whether the declaration door verifies the side face through the
    /// edge of [`run`]'s prism as `class` against the wall, along the
    /// vertical line `x = profile[3].0`.
    fn door_verifies(class: GlueClass, profile: [(f64, f64); 4], z0: f64) -> bool {
        let tol = Tol::witness();
        let prism = prism_z::<f64>(&profile, z0, z0 + 0.5, tol);
        let mut y: crate::body::Body<f64> = crate::body::Body::new();
        let wall = cyl_wall_sheet(
            &mut y,
            CylFrame::canonical(1.0),
            (-0.5, 0.5),
            (0.0, 1.0),
            tol,
        );
        let witness = geom::Curve3::line(
            Point3::new(profile[3].0, 0.0, 0.0),
            geom::stated_direction(geom_core::Vec3::new(0.0, 0.0, 1.0)),
        );
        contact_door(
            (&prism.body, prism.side_faces[3]),
            (&y, wall),
            class,
            Some((&witness, z0, z0 + 0.5)),
            Band::linear(tol).expect("the witness band"),
        )
    }

    /// Whether the contact door verifies `x`'s face against `y`'s as
    /// `class`: a `Tangent` pair along `witness`.
    fn contact_door(
        (x, xw): (&crate::body::Body<f64>, crate::entity::FaceKey),
        (y, yw): (&crate::body::Body<f64>, crate::entity::FaceKey),
        class: GlueClass,
        witness: Option<(&geom::Curve3<f64>, f64, f64)>,
        band: Band,
    ) -> bool {
        match class {
            GlueClass::Rest => matches!(
                crate::boolean::rest_pair_verdict(x, xw, y, yw, band),
                Ok(crate::contact::RestVerdict::Rest(_))
            ),
            GlueClass::Tangent => witness.is_some_and(|(carrier, t0, t1)| {
                matches!(
                    crate::boolean::tangent_pair_relation(x, xw, y, yw, carrier, t0, t1, band),
                    Ok(crate::contact::TangentVerdict::Touch(_))
                )
            }),
            GlueClass::Continuation => unreachable!("a continuation is no contact"),
            GlueClass::Junction => unreachable!("a line witness is no rim junction"),
        }
    }

    /// The edge from `profile[3]` to `profile[0]` at height `z0` of a
    /// prism over `profile`, against a canonical unit cylinder wall, the
    /// prism's side face through that edge declared against the wall as
    /// `class`; what `curved_face_arm` answers (the review's `run`).
    fn run(
        class: Option<GlueClass>,
        profile: [(f64, f64); 4],
        z0: f64,
    ) -> Result<(), BooleanError> {
        let tol = Tol::witness();
        let b = Band::linear(tol).expect("the witness band");
        let prism = prism_z::<f64>(&profile, z0, z0 + 0.5, tol);
        let x = prism.body;
        let (u, v) = (prism.bottom[3], prism.bottom[0]);
        let (edge_key, _) = x
            .edges()
            .find(|&(k, _)| {
                let ends = crate::query::edge_ends(&x, k);
                ends == (u, v) || ends == (v, u)
            })
            .map(|(k, e)| (k, e.clone()))
            .expect("the bottom edge");
        let mut y: crate::body::Body<f64> = crate::body::Body::new();
        let wall = cyl_wall_sheet(
            &mut y,
            CylFrame::canonical(1.0),
            (-0.5, 0.5),
            (0.0, 1.0),
            tol,
        );
        // The face holds the patch it bounds (`cyl_wall_sheet` leaves the
        // sense `mef` put, which holds the rest of the turn).
        crate::test_support_fixtures::set_sheet_sense(
            &mut y,
            wall,
            geom_brep::FaceSense::ALONG,
            tol,
        );
        let decls = Glue {
            pairs: class
                .map(|class| vec![GluedPair::new(prism.side_faces[3], wall, class)])
                .unwrap_or_default(),
            ..Glue::none()
        };
        let declared = GluedPairs::<f64>::of_one_carrier(&decls, Default::default());
        let mut acc = ContactAcc::default();
        curved_face_arm(
            &x,
            &mut y,
            Operand::A,
            x.proven_edge(edge_key),
            wall,
            &declared,
            &mut acc,
            b,
            tol,
        )
        .map(|_: CurvedEvent<f64>| ())
    }

    /// The one refusal every declaration posture gives: the coincidence
    /// `which`, with what the lookup read of the pair (nothing, or the
    /// declared class spent), and the same sentence, which offers no
    /// declaration.
    fn same_refusal_without_declare(
        runs: &[(Option<GlueClass>, Result<(), BooleanError>)],
        which: Coincide,
        subject: &str,
    ) {
        for (class, got) in runs {
            let Err(err) = got else {
                panic!("{class:?}: the in-band arm refuses");
            };
            let Some((decision, _)) = err.escalated() else {
                panic!("{class:?}: an escalation: {err:?}");
            };
            assert_eq!(
                decision,
                BooleanDecision::Coincidence(
                    which,
                    class.map_or(DeclarationRead::Moot, DeclarationRead::Spent)
                ),
                "{class:?}"
            );
            let text = err.render(geom_brep::recourse::Reading::Build);
            assert!(
                text.starts_with(&format!("{subject} is undecided: ")) && !text.contains("declare"),
                "{class:?}: no declaration settles the question, so none is offered: {text}"
            );
            assert_eq!(
                text,
                runs[0]
                    .1
                    .as_ref()
                    .expect_err("the undeclared run refuses")
                    .render(geom_brep::recourse::Reading::Build),
                "{class:?}: a declaration changes nothing here"
            );
        }
    }

    /// **The `(Positive, Positive)` line arm**: a line clear of the wall
    /// by an in-band distance, both ends definitely outside, so the
    /// crossing reading's discriminant escalates (`WallRoots`, the
    /// graze's own question: crosses, grazes or misses) before any
    /// declaration is read. The declaration door takes none at this pose
    /// (a plane an in-band gap off the wall escalates `Tangent`, and
    /// `Rest` names two kinds of surface), so the declared run is built
    /// past the door and shows only that the arm reads none. Before the
    /// review's fix it offered "declare the coincidence".
    #[test]
    fn an_in_band_line_clearance_offers_no_declaration() {
        let b = Band::linear(Tol::witness()).expect("the witness band");
        let x0 = 1.0 + (b.zero() + b.escalate()) / 2.0;
        let profile = [(x0, -0.01), (x0 + 1.0, -0.01), (x0 + 1.0, 0.01), (x0, 0.01)];
        assert!(
            !door_verifies(GlueClass::Tangent, profile, 0.25),
            "no door takes the in-band plane's Tangent"
        );
        let runs: Vec<_> = [None, Some(GlueClass::Tangent)]
            .into_iter()
            .map(|class| (class, run(class, profile, 0.25)))
            .collect();
        for (class, got) in &runs {
            let Err(err @ BooleanError::CurvedPierceEscalated { asked, .. }) = got else {
                panic!("{class:?}: the in-band arm escalates: {got:?}");
            };
            assert_eq!(
                asked.decision(),
                BooleanDecision::WallRoots(crate::boolean::WallRung::Discriminant),
                "{class:?}"
            );
            let text = err.render(geom_brep::recourse::Reading::Build);
            assert!(
                text.contains("whether an edge crosses a cylinder wall, grazes it or misses it")
                    && !text.contains("declare"),
                "{class:?}: no declaration settles the question, so none is offered: {text}"
            );
            assert_eq!(
                text,
                runs[0]
                    .1
                    .as_ref()
                    .expect_err("the undeclared run refuses")
                    .render(geom_brep::recourse::Reading::Build),
                "{class:?}: a declaration changes nothing here"
            );
        }
    }

    /// **The curved arm's endpoint side**: a line in the plane `x = 1`
    /// that touches the wall exactly, one end off the tangency by the
    /// distance whose residual `y²/2` lies in the band. The endpoint's
    /// side escalates ahead of the declared-cover rungs, so a `Tangent`
    /// declaration of that plane, which the door verifies definite
    /// (`rest_pair_verdict`), changes nothing. Before the review's fix
    /// it offered "declare the coincidence".
    #[test]
    fn an_in_band_endpoint_on_a_curved_face_offers_no_declaration() {
        let b = Band::linear(Tol::witness()).expect("the witness band");
        let y0 = (b.zero() + b.escalate()).sqrt();
        let profile = [(1.0, y0), (2.0, y0), (2.0, 2.0), (1.0, 2.0)];
        assert!(
            door_verifies(GlueClass::Tangent, profile, 0.25),
            "the tangent plane's declaration is one the door takes"
        );
        let runs: Vec<_> = [None, Some(GlueClass::Tangent)]
            .into_iter()
            .map(|class| (class, run(class, profile, 0.25)))
            .collect();
        same_refusal_without_declare(
            &runs,
            Coincide::VertexOnCurvedFace,
            "whether a vertex of one solid lies on a face of the other",
        );
    }

    /// The decision `err` escalated on, or a panic naming `label`.
    fn decision_of<E: core::fmt::Debug>(
        label: &str,
        got: &Result<E, BooleanError>,
    ) -> BooleanDecision {
        match got {
            Err(BooleanError::Escalated(asked)) => asked.decision(),
            other => panic!("{label}: an escalation: {other:?}"),
        }
    }

    /// Each circle edge of a sheet of the cylinder `frame` over
    /// `angles` (heights 0.25 to 0.5), its sense reversed, through
    /// `curved_face_arm` against the canonical unit wall over angles
    /// (0, 3), the sheet offered to the door against the wall as `class`
    /// and glued only where the door verifies it; with what the door
    /// answers `class` on the pair.
    ///
    /// Adopted from the review of PR 3513's fix pass
    /// (`zz_coincfr_rows.rs`, its `run`).
    fn circle_run(
        frame: CylFrame,
        angles: (f64, f64),
        class: Option<GlueClass>,
    ) -> (Option<bool>, Vec<Result<CurvedEvent<f64>, BooleanError>>) {
        let tol = Tol::witness();
        let b = Band::linear(tol).expect("the witness band");
        let mut x: crate::body::Body<f64> = crate::body::Body::new();
        let xw = cyl_wall_sheet(&mut x, frame, angles, (0.25, 0.5), tol);
        let sense = x.get_face(xw).expect("the sheet's wall").sense;
        x.set_face_sense(xw, !sense).expect("a live face");
        let mut y: crate::body::Body<f64> = crate::body::Body::new();
        let yw = cyl_wall_sheet(
            &mut y,
            CylFrame::canonical(1.0),
            (0.0, 3.0),
            (0.0, 1.0),
            tol,
        );
        crate::test_support_fixtures::set_sheet_sense(&mut y, yw, geom_brep::FaceSense::ALONG, tol);
        let door = class.map(|class| contact_door((&x, xw), (&y, yw), class, None, b));
        // The index holds what the door glued, and nothing it refused.
        let glued = class.filter(|_| door == Some(true));
        let decls = Glue {
            pairs: glued
                .map(|class| vec![GluedPair::new(xw, yw, class)])
                .unwrap_or_default(),
            ..Glue::none()
        };
        let one = glued
            .filter(|class| class.is_one_carrier())
            .map(|_| (xw, yw))
            .into_iter()
            .collect();
        let declared = GluedPairs::<f64>::of_one_carrier(&decls, one);
        let edges: Vec<_> = x.edges().map(|(k, e)| (k, e.clone())).collect();
        let mut out = Vec::new();
        for (edge_key, edge) in edges {
            let Some(crate::null::CurveGeom::Certified(c)) = x.get_curve_geom(edge.curve).cloned()
            else {
                continue;
            };
            if !matches!(c.carrier(), geom::Curve3::Circle(..)) {
                continue;
            }
            let mut acc = ContactAcc::default();
            out.push(curved_face_arm(
                &x,
                &mut y,
                Operand::A,
                x.proven_edge(edge_key),
                yw,
                &declared,
                &mut acc,
                b,
                tol,
            ));
        }
        assert_eq!(out.len(), 2, "the sheet's two rim circles");
        (door, out)
    }

    /// **The uncovered circle's clearance offers no declaration**, on
    /// the review's executed raise: a sheet of radius `1 + mid` against
    /// the unit wall. The escalated clearance hands the arc to the root
    /// lane as a sphere's or a torus's does, and the endpoint sides that
    /// guard it read the same in-band pose. The door reads the pair in
    /// band and glues neither `Rest` nor `Tangent`, so whatever the pair
    /// is offered as, the circle is uncovered and its clearance refuses as
    /// the unoffered one's does. No posture passes, so no refusal offers a
    /// declaration, and each states what its door read.
    #[test]
    fn an_uncovered_circle_clearance_offers_no_declaration() {
        let b = Band::linear(Tol::witness()).expect("the witness band");
        let frame = CylFrame::canonical(1.0 + (b.zero() + b.escalate()) / 2.0);
        for class in [None, Some(GlueClass::Rest), Some(GlueClass::Tangent)] {
            let label = format!("{class:?}");
            let (verdict, runs) = circle_run(frame, (0.5, 1.0), class);
            assert_eq!(
                verdict,
                class.map(|_| false),
                "{label}: the door glues nothing in band"
            );
            for got in &runs {
                assert_eq!(
                    decision_of(&label, got),
                    BooleanDecision::Coincidence(
                        Coincide::VertexOnCurvedFace,
                        DeclarationRead::Moot
                    ),
                    "{label}"
                );
                let text = got
                    .as_ref()
                    .expect_err("it refuses")
                    .render(geom_brep::recourse::Reading::Build);
                assert!(!text.contains("declare"), "{label}: {text}");
            }
        }
    }

    /// **The circle rung's decided arms, under each declaration**:
    /// its `Zero` arm, a sheet of radius `1 + zero/2`, refuses at the
    /// frontier undeclared and is recorded once a `Rest` declaration the
    /// door verifies calls the two one carrier; its `Negative` arm, a
    /// rim that crosses the wall (a sheet whose axis is offset by 0.3), takes no
    /// declaration either: the door refuses `Rest` (the axes are apart).
    /// Undeclared it is the circle × cylinder root lane's pierce, at the
    /// two unit circles' meeting point `(0.15, √(1 − 0.15²))`, and so it
    /// is under a `Rest` or `Tangent` the door does not verify, which it
    /// leaves unglued.
    #[test]
    fn the_circle_rungs_zero_arm_takes_a_declaration_and_its_crossing_arm_takes_none() {
        let b = Band::linear(Tol::witness()).expect("the witness band");
        let frontier = |label: &str, got: &Result<CurvedEvent<f64>, BooleanError>| {
            assert!(
                matches!(got, Err(BooleanError::CurvedPierceUnsupported { .. })),
                "{label}: the frontier: {got:?}"
            );
        };
        let zero = CylFrame::canonical(1.0 + 0.5 * b.zero());
        for got in circle_run(zero, (0.5, 1.0), None).1 {
            frontier("zero arm, undeclared", &got);
        }
        let (door, runs) = circle_run(zero, (0.5, 1.0), Some(GlueClass::Rest));
        assert_eq!(door, Some(true), "the door takes the zero arm's Rest");
        for got in runs {
            assert!(got.is_ok(), "zero arm, declared Rest: recorded: {got:?}");
        }
        let crossing = CylFrame {
            origin: Point3::new(0.3, 0.0, 0.0),
            ..CylFrame::canonical(1.0)
        };
        for class in [None, Some(GlueClass::Rest), Some(GlueClass::Tangent)] {
            let (door, runs) = circle_run(crossing, (1.5, 2.5), class);
            assert_ne!(
                door,
                Some(true),
                "{class:?}: the door takes no declaration here"
            );
            let mut heights = Vec::new();
            for got in &runs {
                let Ok(CurvedEvent::Pierce { p, at, .. }) = got else {
                    panic!("crossing arm, {class:?}: a pierce, got {got:?}");
                };
                assert!(
                    matches!(at, super::StandsOn::In(super::MintedBy::Crossing)),
                    "{class:?}: through the wall, inside its trim: {at:?}"
                );
                let off = (p.x - 0.15).hypot(p.y - (1.0_f64 - 0.15 * 0.15).sqrt());
                assert!(off < 1e-12, "{class:?}: the pierce {p:?} is {off} off");
                heights.push(p.z);
            }
            heights.sort_by(f64::total_cmp);
            assert!(
                heights.len() == 2
                    && (heights[0] - 0.25).abs() < 1e-12
                    && (heights[1] - 0.5).abs() < 1e-12,
                "{class:?}: one pierce per rim, got heights {heights:?}"
            );
        }
    }

    /// **The circle × torus lane escalates as its own decision, and no
    /// declaration settles it, on the geometry of its raise.** An arc
    /// of a level circle an in-band depth under the top of a torus's
    /// tube (a parallel of a torus sheet whose centre stands 0.3 off the
    /// other's axis), with both ends
    /// definitely outside the tube and its middle over the tube's top:
    /// through `curved_face_arm` the clearance does not decide, the ends
    /// do, and the root lane asked of the arc escalates on its plane
    /// height. The lane's rungs pass on different sets and units, and the
    /// escalation names its predicate only, so it ends on its lever alone.
    /// The door takes neither class for that face pair: `Rest` meets two
    /// tori whose centres are apart, and `Tangent` has no witness for a
    /// torus and no shared rim.
    #[test]
    fn the_circle_torus_lane_escalates_as_its_own_decision_and_no_declaration_settles_it() {
        use crate::boxes::tests::torus_wall;
        let tol = Tol::witness();
        let b = Band::linear(tol).expect("the witness band");
        let mid = (b.zero() + b.escalate()) / 2.0;
        let (axis, u_ref) = (
            geom_core::Vec3::new(0.0, 0.0, 1.0),
            geom_core::Vec3::new(1.0, 0.0, 0.0),
        );
        // The parallel at tube angle `asin(1 − 2·mid)` stands `mid`
        // under the top of a tube of radius ½, just inside the tube's
        // crown, where the sheet still certifies.
        let (x, xw) = torus_wall(
            Point3::new(0.3, 0.0, 0.0),
            axis,
            u_ref,
            2.0,
            0.5,
            (1.2, 2.1),
            (0.0, (1.0 - 2.0 * mid).asin()),
        );
        let (mut y, yw) = torus_wall(
            Point3::new(0.0, 0.0, 0.0),
            axis,
            u_ref,
            2.0,
            0.5,
            (0.0, 3.0),
            (0.0, 2.0),
        );
        for class in [GlueClass::Rest, GlueClass::Tangent] {
            let door = match class {
                GlueClass::Tangent => crate::boolean::glue::decided_glue(
                    &crate::face_boxes::Indexed::fresh(&x, b),
                    &crate::face_boxes::Indexed::fresh(&y, b),
                    &crate::boolean::Glue::none(),
                    b,
                )
                .expect("the door reads every pair")
                .pairs
                .iter()
                .any(|p| (p.a, p.b) == (xw, yw) && p.class() == GlueClass::Tangent),
                _ => contact_door((&x, xw), (&y, yw), class, None, b),
            };
            assert!(
                !door,
                "{class:?}: the door takes no declaration of this pair"
            );
        }
        let (edge_key, _) = x
            .edges()
            .find(|(_, e)| {
                matches!(
                    x.get_curve_geom(e.curve),
                    Some(crate::null::CurveGeom::Certified(g))
                        if matches!(
                            g.carrier(),
                            geom::Curve3::Circle(circle @ geom::Circle { .. })
                                if circle.frame().axis().z.abs() > 0.9
                                    && circle.frame().origin().z > 0.1
                        )
                )
            })
            .map(|(k, e)| (k, e.clone()))
            .expect("the sheet's top parallel");
        let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        let mut acc = ContactAcc::default();
        let got = curved_face_arm(
            &x,
            &mut y,
            Operand::A,
            x.proven_edge(edge_key),
            yw,
            &declared,
            &mut acc,
            b,
            tol,
        )
        .map(|_: CurvedEvent<f64>| ())
        .expect_err("the arc over the tube's top escalates");
        let BooleanError::CurvedPierceEscalated {
            operand: Operand::A,
            face,
            edge: at,
            asked,
        } = &got
        else {
            panic!("an escalation, located: {got:?}");
        };
        assert_eq!((*face, *at), (yw, edge_key), "at the arc and the tube");
        assert_eq!(
            asked.decision(),
            BooleanDecision::ArcTorusRoots,
            "the lane's own decision"
        );
        assert_eq!(
            asked.predicate,
            geom_brep::EdgeFacePose::TorusPlaneHeight.erased()
        );
        let text = got.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.starts_with(
                "at an edge of the first operand against a curved face of the other, how \
                 many times an arc crosses a torus is undecided: "
            ) && text.ends_with(
                "Recourse: move the parts so the arc clearly crosses the torus or clearly \
                     misses it"
            ),
            "{text}"
        );
    }

    /// **A coplanar sector of a pair the glue door did not glue refuses
    /// on its own bounds**, on a union: a parallelepiped cornered at a
    /// point of a block's top face by a 5° wedge angle, its face there
    /// tilted by an in-band angle about the wedge's one edge, so the
    /// wedge's two edges read on that face. Two poses: standing on the
    /// block, its bottom face opposed to the block's top; and sunk into
    /// it, its top face flush with the block's top and aligned with it.
    /// Either way the corner refuses on the steeper bound's tie, naming no
    /// class (carrier identity is the glue door's alone), and its
    /// recourse is the geometry or the tolerance, where that lies above
    /// `EPS_MIN` (D4 ¶4).
    #[test]
    fn a_coplanar_sectors_in_band_parallelism_refuses_on_the_sector() {
        use crate::test_support_fixtures::{brick, mapped_cube};
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let theta = (band.zero() + band.escalate()) / 2.0;
        let phi = 5.0_f64.to_radians();
        let (ea, eb) = (
            geom_core::Vec3::new(1.0, 0.0, 0.0),
            geom_core::Vec3::new(phi.cos(), phi.sin(), theta * phi.sin()),
        );
        let p = Point3::new(0.5, 0.2, 1.0);
        let block = finished(
            "block",
            brick::<f64>((0.0, 3.0), (-2.0, 2.5), (0.0, 1.0), tol),
            tol,
        );
        let poses: [(&'static str, crate::body::Body<f64>); 2] = [
            (
                "standing on the block",
                mapped_cube::<f64>(
                    move |u, v, w| p + ea * u + eb * v + geom_core::Vec3::new(0.0, 0.0, w),
                    tol,
                ),
            ),
            (
                "sunk into the block",
                mapped_cube::<f64>(
                    move |u, v, w| {
                        p + ea * u + eb * v + geom_core::Vec3::new(0.0, 0.0, 0.5 * (w - 1.0))
                    },
                    tol,
                ),
            ),
        ];
        for (label, wedge) in poses {
            let wedge = finished(label, wedge, tol);
            let got = crate::boolean::union(&block, &wedge, tol).map(|_| ());
            assert!(
                matches!(
                    decision_of(label, &got),
                    BooleanDecision::Coincidence(Coincide::CornerBound, DeclarationRead::Moot)
                ),
                "{label}: the corner refuses on its own bound: {got:?}"
            );
            let Err(BooleanError::Escalated(diag)) = &got else {
                panic!("{label}: an escalation: {got:?}");
            };
            let m = diag
                .margin
                .diagnostic_f64_for_error_text()
                .value()
                .expect("a point margin");
            let offers = band.offer_deciding(m).is_some();
            let text = got
                .expect_err("it refuses")
                .render(geom_brep::recourse::Reading::Build);
            assert!(
                text.starts_with(
                    "whether a corner of one solid lying on a face of the other leaves its plane \
                     is "
                ) && text.contains(
                    "Recourse: move the parts so the corner's edges clearly leave the other \
                     face's plane"
                ) && text.contains(", or, if this rise is intended, tighten the tolerance below ")
                    == offers
                    && !text.contains("declare"),
                "{label}: offered exactly above EPS_MIN ({offers}): {text}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod wall_root_tests {
    use super::{BooleanDecision, BooleanError, crossing_mapped};
    use crate::boolean::WallRung;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// **The line × wall root lane escalates as its own decision, on a
    /// real raise**: a line across the axis of a unit cylinder, at the
    /// distance from it that puts the discriminant's depth `(r² − d²)/2r`
    /// in the band. The refusal names the rung's question and the one
    /// lever that reaches it, no tolerance (the arms that read it pass on
    /// different sets) and no declaration: no face pair says where an
    /// edge crosses a wall.
    #[test]
    fn the_wall_root_lane_escalates_as_its_own_decision() {
        let b = Band::linear(Tol::witness()).expect("the witness band");
        let mid = (b.zero() + b.escalate()) / 2.0;
        let d = (1.0 - 2.0 * mid).sqrt();
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let got = crossing_mapped(
            &geom::Curve3::Line(geom::Line {
                origin: Point3::new(d, -2.0, 0.5),
                dir: geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
            }),
            (0.0, 4.0),
            &wall,
            b,
        );
        let Err(err) = got else {
            panic!("an in-band discriminant escalates");
        };
        let Some((decision, diag)) = err.escalated() else {
            panic!("the lane escalates: {err:?}");
        };
        assert_eq!(decision, BooleanDecision::WallRoots(WallRung::Discriminant));
        assert_eq!(diag.predicate, geom_brep::EdgeFacePose::Disc.erased());
        let text =
            BooleanError::escalated_on(decision, diag).render(geom_brep::recourse::Reading::Build);
        assert_eq!(test_utils::refusal::recourse_markers(&text), 1, "{text}");
        assert_eq!(
            text,
            format!(
                "whether an edge crosses a cylinder wall, grazes it or misses it is undecided: \
                 {}. Recourse: move the parts so the edge clearly crosses the wall or clearly \
                 misses it",
                diag.payload()
            )
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod edge_span_tests {
    use super::{SpanVerdict, wall_crossing};
    use crate::{Body, entity::FaceKey};
    use geom_core::{Band, Point3, Tol, Vec3};

    /// **The axis-parallel rung is levered by the edge's own span.** A
    /// line beside a unit wall, its nearest point to the axis at its datum,
    /// leaning along the wall by `δ` per unit of its parameter, over two
    /// runs. Over `[−2, 2]`, `4δ` is past the band: half a gap past the band
    /// off the wall, too near for the run's bound to show it clear however it
    /// leans, the method finds no root. Over `[100, 101]`, `δ` is inside
    /// the zero band, so the residual is one value over the run, and zero:
    /// the run lies on the wall. A lever of `1` reads the first in band; a
    /// lever of the far end, or of the run's distance from the line's
    /// origin, reads the second past it.
    #[test]
    fn the_axis_parallel_rung_reads_the_edges_own_span() {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let y = Body::<f64>::new();
        let crossing = |off: f64, delta: f64, (t0, t1): (f64, f64)| {
            let line = geom::Curve3::line(
                Point3::new(1.0 + off, 0.0, 0.0),
                geom_core::UnitVec3::along(Vec3::new(0.0, delta, 1.0)),
            );
            wall_crossing(
                &y,
                FaceKey::default(),
                crate::boolean::Operand::B,
                &wall,
                &line,
                t0,
                t1,
                super::EdgeEnds::unnamed(),
                band,
                &super::door_escalates,
            )
        };
        let gap = band.escalate();
        let long = crossing(1.5 * gap, 0.4 * gap, (-2.0, 2.0));
        assert!(
            matches!(long, Ok(SpanVerdict::NoInterior | SpanVerdict::Miss)),
            "drifting past the band over [−2, 2], no root is found: {long:?}"
        );
        let far = crossing(0.0, 0.5 * band.zero(), (100.0, 101.0));
        assert!(
            matches!(far, Ok(SpanVerdict::LiesOn)),
            "drifting inside the band over [100, 101], the line lies on the wall: {far:?}"
        );
    }
    /// **A root's distance from an end is metered at the carrier's speed
    /// THERE.** An ellipse of semi-axes 1 and 0.05 is crossed square by a
    /// wall at `θ = π/2 − 2e-8`, 2e-8 m of arc short of the span's end
    /// `π/2` of the span `[π/2 − 0.1, π/2]` (the wall's other crossings lie
    /// outside it), where the carrier runs at 1 m/rad — past the escalation
    /// threshold, so the root is interior and goes on to the trim, a
    /// half-wall sheet holding it: a pierce. Metered at the
    /// semi-minor axis, the least speed, the same gap reads 1e-9 m, inside
    /// the zero band: the root read as the end's own incidence, and the
    /// span `NoInterior`.
    #[test]
    fn a_root_near_an_end_is_metered_at_the_ends_speed() {
        let band = Band::new(1e-9, 1e-8).expect("a band");
        let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(0.05),
        ));
        let root = core::f64::consts::FRAC_PI_2 - 2e-8;
        let p = ellipse.eval(root);
        let mut y = Body::<f64>::new();
        let face = crate::test_support_fixtures::cyl_wall_sheet(
            &mut y,
            crate::test_support_fixtures::CylFrame {
                origin: Point3::new(p.x + 0.3, p.y, 0.0),
                axis: Vec3::unit_z(),
                radius: 0.3,
                u_ref: Vec3::unit_x(),
            },
            (
                core::f64::consts::FRAC_PI_2,
                3.0 * core::f64::consts::FRAC_PI_2,
            ),
            (-1.0, 1.0),
            Tol::witness(),
        );
        crate::test_support_fixtures::set_sheet_sense(
            &mut y,
            face,
            geom_brep::FaceSense::ALONG,
            Tol::witness(),
        );
        let wall = y.proven_face(face).expect_described().clone();
        let got = wall_crossing(
            &y,
            face,
            crate::boolean::Operand::B,
            &wall,
            &ellipse,
            core::f64::consts::FRAC_PI_2 - 0.1,
            core::f64::consts::FRAC_PI_2,
            super::EdgeEnds::unnamed(),
            band,
            &super::door_escalates,
        );
        assert!(
            matches!(got, Ok(SpanVerdict::Pierce { .. })),
            "the root is interior, and the half-wall's trim holds it: {got:?}"
        );
    }

    /// **A spline span with no root lane is localized against the face,
    /// not refused.** The quadratic in the plane `z = 1/2` through the
    /// unit cylinder's point at azimuth `−1/2`, with offset
    /// `(2s − 1)²/10` along its normal, touches the wall there from
    /// outside, past the quarter sheet over azimuths `[0, π/2]`: no root
    /// door reads a spline, so the touch is the carrier-touch door's,
    /// and it lies off the face.
    #[test]
    fn a_spline_touch_past_the_face_is_off_it() {
        use geom_core::spline::{KnotVector, Knots};
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let mut y = Body::<f64>::new();
        let frame = crate::test_support_fixtures::CylFrame::canonical(1.0);
        let face = crate::test_support_fixtures::cyl_wall_sheet(
            &mut y,
            frame,
            (0.0, core::f64::consts::FRAC_PI_2),
            (0.0, 1.0),
            Tol::witness(),
        );
        crate::test_support_fixtures::set_sheet_sense(
            &mut y,
            face,
            geom_brep::FaceSense::ALONG,
            Tol::witness(),
        );
        let (sin, cos) = (-0.5_f64).sin_cos();
        let (p, n, t) = (
            Point3::new(cos, sin, 0.5),
            Vec3::new(cos, sin, 0.0),
            Vec3::new(-sin, cos, 0.0),
        );
        let knots =
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("clamped knots");
        let spline = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                Knots::from(knots),
                vec![p + n * 0.1 - t * 0.3, p - n * 0.1, p + n * 0.1 + t * 0.3],
                vec![1.0; 3],
            )
            .expect("a quadratic Bézier"),
        ));
        let got = wall_crossing(
            &y,
            face,
            crate::boolean::Operand::B,
            &frame.surface(geom_core::Tol::witness()),
            &spline,
            0.0,
            1.0,
            super::EdgeEnds::unnamed(),
            band,
            &super::door_escalates,
        );
        assert!(
            matches!(got, Ok(SpanVerdict::OffFace)),
            "the touch lies past the sheet: {got:?}"
        );
    }
}

#[cfg(test)]
mod no_pierce_tests {
    use super::{SpanVerdict, no_pierce_verdict};

    /// **A straddle with no root in the span keeps the door.** Only an
    /// interior root placed off this face, with no root at an end,
    /// accounts for a straddle's crossing; every other combination is
    /// `NoInterior`, which the straddle arm refuses on.
    #[test]
    fn only_an_interior_root_off_the_face_is_elsewhere() {
        for (crossed, at_end, want_elsewhere) in [
            (true, false, true),
            (false, false, false),
            (true, true, false),
            (false, true, false),
        ] {
            let got = no_pierce_verdict::<f64>(crossed, at_end);
            assert_eq!(
                matches!(got, SpanVerdict::Elsewhere),
                want_elsewhere,
                "crossed_elsewhere {crossed}, at_end {at_end}: {got:?}"
            );
        }
    }
}

/// **The two certificates of [`lying_on`], held on their predicates.**
/// Each row poses one boundary shape the end-to-end fixtures never
/// reach: a body that would reach it builds no differently whichever
/// way the certificate answers, or no public door mints it. The faces
/// are a unit cylinder sheet (arcs at its ends, rulings at its sides)
/// and the `y = 0` side of a unit prism (four lines); the predicate
/// reads only the face's boundary, never its carrier.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod lying_on_rows {
    use super::{
        arc_chain_reaches, boundary_meets_circle_only_at, parents_distinct_from,
        split_other_at_point,
    };
    use crate::body::Body;
    use crate::boolean::Operand;
    use crate::entity::{EdgeKey, FaceKey, VertexKey};
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, prism_z};
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
    use geom_core::{Band, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band")
    }

    /// A unit-radius sheet about `+z` over azimuth `[0, u1]`, `z ∈ [0, 1]`.
    fn sheet(u1: f64) -> (Body<f64>, FaceKey) {
        let mut y = Body::new();
        let face = cyl_wall_sheet(
            &mut y,
            CylFrame::canonical(1.0),
            (0.0, u1),
            (0.0, 1.0),
            Tol::witness(),
        );
        (y, face)
    }

    /// The unit prism's `y = 0` side face, and its vertices `(0,0,0)`,
    /// `(1,0,0)`, `(1,0,1)`, `(0,0,1)`.
    fn side() -> (Body<f64>, FaceKey, [VertexKey; 4]) {
        let p = prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            Tol::witness(),
        );
        let v = [p.bottom[0], p.bottom[1], p.top[1], p.top[0]];
        (p.body, p.side_faces[0], v)
    }

    fn vertex_at(y: &Body<f64>, p: Point3<f64>) -> VertexKey {
        y.vertex_points()
            .find(|(_, q)| (*q - p).norm() < 1e-12)
            .map(|(k, _)| k)
            .unwrap_or_else(|| panic!("a vertex at {p:?}"))
    }

    fn edge_between(y: &Body<f64>, a: VertexKey, b: VertexKey) -> EdgeKey {
        y.edges()
            .map(|(k, _)| k)
            .find(|&k| {
                let ends = crate::query::edge_ends(y, k);
                ends == (a, b) || ends == (b, a)
            })
            .expect("an edge between the two vertices")
    }

    /// The circle about unit `axis` through `center` of `radius`.
    fn circle((center, axis, radius): (Point3<f64>, Vec3<f64>, f64)) -> geom::Circle<f64> {
        let across = if axis.x.abs() < 0.9 {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        };
        geom::Circle::new(
            geom::Frame::new(center, axis, axis.cross(across).normalize()),
            geom_core::Size::fixture(radius),
        )
    }

    fn meets(
        y: &Body<f64>,
        face: FaceKey,
        c: (Point3<f64>, Vec3<f64>, f64),
        at: &[VertexKey],
    ) -> bool {
        boundary_meets_circle_only_at(y, face, &circle(c), at, band()).expect("a walkable boundary")
    }

    /// A conic edge crossing the circle's plane ON the circle meets it
    /// there; the same crossing off the circle does not. The half sheet's
    /// arcs cross `x = 0` at `(0, 1, 0)` and `(0, 1, 1)`, both on the
    /// circle of radius `1/2` about `(0, 1, 1/2)`.
    #[test]
    fn a_conic_crossing_on_the_circle_is_a_meeting() {
        let (y, face) = sheet(PI);
        let on = (Point3::new(0.0, 1.0, 0.5), Vec3::unit_x(), 0.5);
        let off = (Point3::new(0.0, 1.0, 0.5), Vec3::unit_x(), 0.25);
        assert!(
            !meets(&y, face, on, &[]),
            "the arcs cross the plane on the circle"
        );
        assert!(
            meets(&y, face, off, &[]),
            "and the same crossings off it are clear"
        );
    }

    /// A conic lying along the circle does not certify, even between two
    /// of `at`: the sheet's bottom arc is the circle itself, every other
    /// meeting at one of `at`, so only the shared run refuses it. Conics
    /// in parallel planes meet it nowhere.
    #[test]
    fn a_conic_along_the_circle_does_not_certify() {
        let (y, face) = sheet(FRAC_PI_2);
        let at = [
            vertex_at(&y, Point3::new(1.0, 0.0, 0.0)),
            vertex_at(&y, Point3::new(0.0, 1.0, 0.0)),
        ];
        let circle = (Point3::origin(), Vec3::unit_z(), 1.0);
        assert!(
            !meets(&y, face, circle, &at),
            "the bottom arc lies on the circle"
        );
        let lifted = (Point3::new(0.0, 0.0, 0.5), Vec3::unit_z(), 2.0);
        assert!(
            meets(&y, face, lifted, &[]),
            "a parallel plane between the arcs, its circle off the rulings, is clear"
        );
    }

    /// A line lying in the circle's plane certifies only where it meets
    /// the circle at its ends, both of `at`. The prism side's edge `x = 1`
    /// lies in the plane `x = 1`; the circles are in that plane.
    #[test]
    fn a_line_in_the_plane_certifies_only_as_a_chord_between_two_of_at() {
        let (y, face, v) = side();
        let crossed = (Point3::new(1.0, 0.0, 0.5), Vec3::unit_x(), 0.2);
        assert!(
            !meets(&y, face, crossed, &[]),
            "the edge crosses the circle twice"
        );
        let grazed = (Point3::new(1.0, 0.3, 0.5), Vec3::unit_x(), 0.3);
        assert!(
            !meets(&y, face, grazed, &[v[1], v[2]]),
            "between two of `at`, but touching the circle at its midpoint"
        );
        let chord = (Point3::new(1.0, 0.0, 0.5), Vec3::unit_x(), 0.5);
        assert!(
            meets(&y, face, chord, &[v[1], v[2]]),
            "a chord of the circle is clear"
        );
        assert!(
            !meets(&y, face, chord, &[v[1]]),
            "and not where one of its ends is not one of `at`"
        );
    }

    /// Where the boundary lies against the circle's plane plays no part:
    /// a corner within the band of a tilted plane whose circle is far
    /// from the face certifies, and a corner within the band of the
    /// circle itself does not.
    #[test]
    fn only_the_circle_decides_not_its_plane() {
        let (y, face, v) = side();
        let b = band();
        let n = Vec3::new(1.0, 0.0, 0.1).normalize();
        let h = (b.zero() + b.escalate()) / 2.0;
        let corner = Point3::new(1.0, 0.0, 0.0);
        let far = (corner + n * h, n, 5.0);
        assert!(
            meets(&y, face, far, &[]),
            "a corner in band of the plane, the circle 5 m off"
        );
        // A circle through the corner, its centre off the face's plane.
        let through = |miss: f64| {
            let toward = Vec3::new(0.0, 1.0, 0.0);
            (
                corner + toward * (0.5 + miss),
                n.cross(toward).normalize(),
                0.5,
            )
        };
        assert!(
            !meets(&y, face, through(0.0), &[]),
            "a corner on the circle, not one of `at`"
        );
        assert!(
            meets(&y, face, through(0.0), &[v[1]]),
            "the same corner, one of `at`"
        );
        assert!(
            !meets(&y, face, through(h), &[]),
            "a corner in band of the circle"
        );
    }

    /// A lone vertex of the boundary is a meeting where it lies on the
    /// circle, which certifies only when it is one of `at`. The prism
    /// side carries a lone vertex at `(1/2, 0, 1/2)` (a strut from a
    /// corner, its edge killed); the circle in the plane `x = 1/2`
    /// touches the face's plane there and meets no edge.
    #[test]
    fn a_lone_vertex_on_the_circle_certifies_only_as_one_of_at() {
        let (mut y, face, v) = side();
        let tol = Tol::witness();
        let corner = y
            .half_edges()
            .find(|(_, h)| h.start == v[0] && y.get_loop(h.parent_loop).unwrap().face == face)
            .map(|(k, _)| k)
            .expect("the corner's half-edge in the face");
        let lone_at = Point3::new(0.5, 0.0, 0.5);
        let strut = y
            .mev_line(
                crate::construction::MevSite::Fan {
                    he1: corner,
                    he2: corner,
                },
                lone_at,
                tol,
            )
            .unwrap();
        let ring = y.kemr(strut.he_plus, strut.he_minus).unwrap().ring;
        assert_eq!(
            y.get_loop(ring).unwrap().boundary,
            crate::entity::LoopBoundary::Empty {
                vertex: strut.vertex
            },
            "the strut's far vertex is stranded as a ring of the face"
        );
        let through = (Point3::new(0.5, 0.3, 0.5), Vec3::unit_x(), 0.3);
        assert!(
            !meets(&y, face, through, &[]),
            "the lone vertex on the circle, not one of `at`"
        );
        assert!(
            meets(&y, face, through, &[strut.vertex]),
            "the lone vertex, one of `at`"
        );
        let past = (Point3::new(0.5, 0.3, 0.5), Vec3::unit_x(), 0.2);
        assert!(meets(&y, face, past, &[]), "a circle clear of it");
    }

    /// A boundary edge on a NURBS carrier is read by the meeting
    /// reading's walk: the prism side's top edge re-described as a
    /// degree-1 NURBS line, against a circle crossing it and one clear
    /// of it.
    #[test]
    fn a_nurbs_boundary_edge_is_read_by_the_walk() {
        let (mut y, face, v) = side();
        let top = edge_between(&y, v[2], v[3]);
        let (p0, p1) = (Point3::new(1.0, 0.0, 1.0), Point3::new(0.0, 0.0, 1.0));
        let plus_start = y
            .get_half_edge(y.get_edge(top).unwrap().he_plus)
            .unwrap()
            .start;
        let (p0, p1) = if plus_start == v[2] {
            (p0, p1)
        } else {
            (p1, p0)
        };
        let (s1, s2) = crate::readback::edge_sides(&y, top).unwrap().surfaces();
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(kv, vec![p0, p1], vec![1.0, 1.0]).unwrap(),
        ));
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(p0.lerp(p1, 0.5)),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: 0.0,
            param_end: 1.0,
        };
        y.set_edge_curve(top, spec, Tol::witness())
            .expect("the NURBS line attaches");
        let clear = (Point3::new(0.5, 0.0, 0.5), Vec3::unit_y(), 0.75);
        assert!(
            meets(&y, face, clear, &[]),
            "a circle in the face's plane round every edge"
        );
        let crossing = (Point3::new(0.5, 0.0, 1.0), Vec3::unit_y(), 0.25);
        assert!(
            !meets(&y, face, crossing, &[]),
            "a circle crossing the NURBS top edge twice"
        );
    }

    /// An arc's parents count as distinct from a face's carrier only on
    /// a definite ladder `Distinct`. The sheet's bottom arc lies on a
    /// second unit sheet's cylinder, its own parent's carrier: undeclared,
    /// that is no decision. Against a radius-2 sheet it is `Distinct`.
    /// (Through the boolean, the glue door glues a same-carrier pair as a
    /// continuation before the crossing layer, so only this row holds the
    /// guard.)
    #[test]
    fn only_a_decided_distinct_parent_licenses_the_arc() {
        let (x, _) = sheet(FRAC_PI_2);
        let bottom = edge_between(
            &x,
            vertex_at(&x, Point3::new(1.0, 0.0, 0.0)),
            vertex_at(&x, Point3::new(0.0, 1.0, 0.0)),
        );
        let edge = x.get_edge(bottom).unwrap();
        let (same, same_face) = sheet(FRAC_PI_2);
        assert!(
            !parents_distinct_from(&x, edge, &same, same_face, band()),
            "one carrier, undeclared: no decision"
        );
        let mut wide = Body::new();
        let wide_face = cyl_wall_sheet(
            &mut wide,
            CylFrame::canonical(2.0),
            (0.0, FRAC_PI_2),
            (0.0, 1.0),
            Tol::witness(),
        );
        assert!(
            parents_distinct_from(&x, edge, &wide, wide_face, band()),
            "a radius-2 wall is decided distinct"
        );
    }

    /// A chain of circle arcs leaving along the tangent reaches its end
    /// only through vertices decided on the circle. The quarter sheet's
    /// bottom arc, split at 45°, leaves `(1, 0, 0)` along `+y`, as the
    /// circle of radius 2 about `(−1, 0, 0)` does; its middle vertex is
    /// off that circle, and on the sheet's own.
    #[test]
    fn a_chain_vertex_off_the_circle_breaks_the_chain() {
        let (mut y, _) = sheet(FRAC_PI_2);
        let (from, to) = (
            vertex_at(&y, Point3::new(1.0, 0.0, 0.0)),
            vertex_at(&y, Point3::new(0.0, 1.0, 0.0)),
        );
        let bottom = edge_between(&y, from, to);
        let mid = Point3::new(FRAC_PI_4.cos(), FRAC_PI_4.sin(), 0.0);
        // The splitting operand: an eighth sheet, whose corner stands at
        // the split.
        let (x, _) = sheet(FRAC_PI_4);
        split_other_at_point(
            &mut y,
            Operand::B,
            bottom,
            (mid, None, None),
            crate::boolean::Cell::Vertex(vertex_at(&x, mid)),
            band(),
            Tol::witness(),
            &mut super::ContactAcc::default(),
        )
        .expect("the arc splits");
        let reach = |c| {
            arc_chain_reaches(
                &y,
                from,
                to,
                Vec3::unit_y(),
                &geom::Curve3::Circle(circle(c)),
                band(),
            )
            .expect("no escalation")
        };
        assert!(
            !reach((Point3::new(-1.0, 0.0, 0.0), Vec3::unit_z(), 2.0)),
            "the middle vertex is off the tangent circle"
        );
        assert!(
            reach((Point3::origin(), Vec3::unit_z(), 1.0)),
            "and on the sheet's own circle the chain runs through"
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod neighbour_extent_rows {
    use super::gate_maximal_faces;
    use crate::boolean::{BooleanError, Operand};
    use crate::entity::{EntityId, GeomRef};
    use crate::test_support_fixtures::{plant_disc_face, plant_ring_face, prism_z};
    use geom_core::{Band, Point3, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band")
    }

    /// The prism `[0, 4]² × [0, 1]`, its top face and the first
    /// half-edge of that face's outer loop.
    fn top() -> (crate::Body<f64>, crate::FaceKey, crate::HalfEdgeKey) {
        let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
        let p = prism_z::<f64>(&square, 0.0, 1.0, Tol::witness());
        let outer = p.body.get_face(p.top_face).expect("the top").outer;
        let crate::LoopBoundary::Cycle { first } =
            p.body.get_loop(outer).expect("its loop").boundary
        else {
            panic!("the top face's outer loop is a cycle");
        };
        (p.body, p.top_face, first)
    }

    /// **The gate levers a pair over both its faces, not over the edge
    /// they share**: a unit triangle planted in the top on a key of its
    /// own holding the top's plane, its corners then drawn in to sides in
    /// the middle of the run's ambiguity band. No public door builds it,
    /// since an edge that short does not certify. The pair is read over
    /// the ball enclosing the triangle and the top, as the merge reads it,
    /// so the one plane the two faces share is decided there, and the
    /// triangle is a non-maximal face. Levered at the shared edge's chord
    /// (`s`, inside the band) the orientation would stay undecided.
    #[test]
    fn a_shrunk_face_is_levered_at_its_pairs_reach() {
        let tol = Tol::witness();
        let (mut body, top, at) = top();
        let unit = [
            Point3::new(1.0, 1.0, 1.0),
            Point3::new(2.0, 1.0, 1.0),
            Point3::new(1.5, 2.0, 1.0),
        ];
        let ring = plant_ring_face(&mut body, at, &unit, tol);
        let host = body.get_face(top).expect("the top").clone();
        let plane = body.get_surface(host.surface).expect("its plane").clone();
        // Lifts RechartStrandsDescriptions: the triangle's sides are the row, not their descriptions.
        body.set_face_surface_unvouched_for_tests(
            ring.membrane.face,
            crate::euler::FaceSurface::New {
                surface: plane,
                sense: host.sense,
            },
        )
        .expect("the triangle takes a key of its own");
        let s = (band().zero() + band().escalate()) / 2.0;
        let outer = body.faces[ring.membrane.face].outer;
        let crate::LoopBoundary::Cycle { first } = body.loops[outer].boundary else {
            panic!("the triangle's loop is a cycle");
        };
        let small = [(0.0, 0.0), (s, 0.0), (s / 2.0, s)];
        for he in body.loop_cycle(first).expect("the triangle's loop walks") {
            let key = body.vertices[body.half_edges[he].start].point;
            let i = unit
                .iter()
                .position(|&c| c.equals_exactly(body.points[key]))
                .expect("a corner of the unit triangle");
            body.points[key] = Point3::new(1.0 + small[i].0, 1.0 + small[i].1, 1.0);
        }
        let err = gate_maximal_faces(&body, Operand::A, band(), geom_core::Tol::witness())
            .expect_err("the triangle shares the top's plane");
        assert!(
            matches!(
                err,
                BooleanError::NonMaximalFaces {
                    operand: Operand::A,
                    ..
                }
            ),
            "the one plane is decided at the pair's reach: {err:?}"
        );
    }

    /// **A curve lookup that fails is a kernel bug, never read as a
    /// length**: a disc planted in the top, its circle's curve entry
    /// then removed, panics naming the edge and the curve key (D2 row 4).
    #[test]
    fn a_dangling_curve_panics_naming_the_edge() {
        let (mut body, _, at) = top();
        let disc = plant_disc_face(
            &mut body,
            at,
            Point3::new(2.0, 2.0, 1.0),
            1.0,
            Tol::witness(),
        );
        let curve = body.edges[disc.edge].curve;
        body.curves.remove(curve).expect("the circle's entry");
        let report = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
            let _ = gate_maximal_faces(&body, Operand::A, band(), geom_core::Tol::witness());
        }));
        let want = format!(
            "{}'s curve names {}, which does not resolve",
            EntityId::Edge(disc.edge),
            GeomRef::Curve(curve)
        );
        assert!(report.contains(&want), "{report}");
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod esc_tests {
    use super::{BooleanError, ContactAcc, Operand, esc, vertex_on_face};
    use crate::Body;
    use crate::contain::ContainError;
    use crate::entity::{FaceKey, LoopKey, VertexKey};
    use crate::solid_contain::PointInSolidError;
    use geom_core::{Band, Point3, Tol};

    /// **The reduction answers `ContainError`'s refusals typed on a
    /// working copy.** Mid-operation the gate's at-rest verdict does not
    /// bind, so every refusal the face door owns — the lone-vertex loop
    /// included — is carried whole with the face and its operand.
    #[test]
    fn esc_carries_the_face_doors_refusal_whole() {
        let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
        let (face, lk) = (FaceKey::from(key(7)), LoopKey::from(key(9)));
        for e in [
            ContainError::EmptyLoop(lk),
            ContainError::LoopUnreadable(lk),
            ContainError::RayExhausted(lk),
            ContainError::Curved(PointInSolidError::CorruptFace { face }),
        ] {
            let got = esc(e.clone(), Operand::B, face);
            assert!(
                matches!(
                    &got,
                    BooleanError::PointInFaceRefused { operand: Operand::B, face: f, refusal }
                        if *f == face && *refusal == e
                ),
                "{e:?} answered {got:?}"
            );
        }
    }

    /// **`vertex_on_face` names the operand that owns the face**, not
    /// the vertex's: a vertex of A read against a face of B whose loop
    /// is a lone vertex (the `mvfs` seed) refuses on B.
    #[test]
    fn vertex_on_face_refuses_on_the_faces_operand() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let at = Point3::new(0.0, 0.0, 0.0);
        let mut y = Body::<f64>::new();
        let seed = y
            .mvfs(at, geom_brep::FaceSense::ALONG)
            .expect("the seed state");
        for (x_is, face_is) in [(Operand::A, Operand::B), (Operand::B, Operand::A)] {
            let got = vertex_on_face(
                x_is,
                &mut y,
                VertexKey::default(),
                crate::held::Held::decided(
                    Point3::new(1.0, 0.0, 0.0),
                    geom_core::MarginDiag::value(0.0),
                ),
                seed.face,
                &mut ContactAcc::default(),
                band,
                tol,
            );
            assert!(
                matches!(
                    &got,
                    Err(BooleanError::PointInFaceRefused {
                        operand,
                        face,
                        refusal: ContainError::EmptyLoop(lk),
                    }) if *operand == face_is && *face == seed.face && *lk == seed.r#loop
                ),
                "a vertex of {x_is:?} answered {got:?}"
            );
        }
    }
}

/// **`boundary_meets_circle_only_at`: a stale face refuses typed; a torn
/// ring link or curve past one that resolves panics**, where the ring
/// was stepped over and the curve read as one the certificate cannot
/// place, answering `Ok(false)`.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torn_hop_rows {
    use super::*;
    use crate::entity::{EntityId, GeomRef};
    use crate::live::OPERATORS_KEEP_LINKS;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};
    use geom_core::{Tol, Vec3};

    #[test]
    fn a_stale_face_refuses_and_a_torn_curve_panics() {
        let band = Band::linear(Tol::witness()).unwrap();
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let face = body.faces().next().map(|(k, _)| k).unwrap();
        // A circle far from every edge of the cube.
        let circle = geom::Circle::new(
            geom::Frame::new(Point3::new(0.5, 0.5, 10.0), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(0.25),
        );
        let circle = &circle;
        assert!(
            boundary_meets_circle_only_at(&body, face, circle, &[], band).unwrap(),
            "the sound boundary meets the far circle nowhere"
        );
        let mut stale = body.clone();
        stale.faces.remove(face);
        assert!(
            matches!(
                boundary_meets_circle_only_at(&stale, face, circle, &[], band),
                Err(BooleanError::ClassificationInvariant { .. })
            ),
            "a face the caller carries that does not resolve refuses typed"
        );
        let mut torn = body.clone();
        let named = crate::review_d18::tear_ring(&mut torn, face);
        assert_torn_op_panics(
            "boundary_meets_circle_only_at (ring)",
            &mut torn,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| boundary_meets_circle_only_at(b, face, circle, &[], band),
        );
        let outer = body.get_face(face).unwrap().outer;
        let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
        else {
            panic!("a cube face's loop is a cycle");
        };
        let edge = body.get_half_edge(first).unwrap().edge;
        let curve = body.get_edge(edge).unwrap().curve;
        body.curves.remove(curve);
        let named = format!(
            "{}'s curve names {}",
            EntityId::Edge(edge),
            GeomRef::Curve(curve)
        );
        assert_torn_op_panics(
            "boundary_meets_circle_only_at",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| boundary_meets_circle_only_at(b, face, circle, &[], band),
        );
    }
}

/// **The accumulator keeps each record once, by key**: what lets a
/// caller place an endpoint again after a split without minting a
/// second record ([`lying_on`]'s `Pierce`).
#[cfg(test)]
mod contact_acc_rows {
    #![allow(clippy::unwrap_used)]

    use super::ContactAcc;
    use crate::boolean::{Operand, VfContact, VvContact};
    use crate::test_support_fixtures::prism_z;
    use geom_core::Tol;

    /// A pair reached twice is one record citing its one decision.
    #[test]
    fn a_record_pushed_twice_is_kept_once() {
        let p = prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)],
            0.0,
            1.0,
            Tol::witness(),
        );
        let (a, b, face) = (p.bottom[0], p.top[0], p.bottom_face);
        let mut acc = ContactAcc::default();
        let row = |x, y| super::PendingRow::on(x, y, Some(geom_core::MarginDiag::value(0.0)));
        let (va, vb) = (super::super::Cell::Vertex(a), super::super::Cell::Vertex(b));
        let f = super::super::Cell::Face(face);
        for _ in 0..2 {
            acc.vv(VvContact { a, b }, row((Operand::A, va), (Operand::B, vb)));
            acc.vf(
                Operand::A,
                VfContact { vertex: a, face },
                row((Operand::A, va), (Operand::B, f)),
            );
            acc.vf(
                Operand::B,
                VfContact { vertex: b, face },
                row((Operand::B, vb), (Operand::A, f)),
            );
        }
        let (r, pending) = acc.finish().unwrap();
        assert_eq!(
            (
                r.vv().count(),
                r.on(crate::boolean::Operand::A).count(),
                r.on(crate::boolean::Operand::B).count()
            ),
            (1, 1, 1),
            "one record of each kind"
        );
        assert_eq!(pending.len(), 3, "a question asked twice is one decision");
        let cited: Vec<Vec<crate::Backing>> = r.rows().map(|(_, c)| c.iter().collect()).collect();
        assert_eq!(
            cited,
            [0, 1, 2].map(|k| vec![crate::Backing::Decided(k)]).to_vec(),
            "each record cites its decision"
        );
    }
}

/// **What [`settle_in_face`] records of a line edge whose two ends rest in
/// a cylinder's wall.**
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod settle_in_face_rows {
    use super::{ContactAcc, InFace, PendingRow, settle_in_face};
    use crate::boolean::{Cell, Operand, VfContact};
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
    use geom_core::k_stats::{Bracket, CandidateRead, Mark};
    use geom_core::{Band, Point3, Tol, Vec3};

    /// The edge–face records the settling leaves of the line from `from`
    /// to `to`, each given as its angle and height on the unit wall over
    /// angles `(0, 3)` and heights `(0, 1)`, its ends recorded inside it;
    /// and what the search names the pair.
    fn recorded(from: (f64, f64), to: (f64, f64)) -> (usize, Option<CandidateRead>) {
        let tol = Tol::witness();
        let mut y = crate::body::Body::<f64>::new();
        let face = cyl_wall_sheet(
            &mut y,
            CylFrame::canonical(1.0),
            (0.0, 3.0),
            (0.0, 1.0),
            tol,
        );
        let at = |(a, z): (f64, f64)| Point3::new(a.cos(), a.sin(), z);
        settled((&y, face), &[[at(from), at(to)]])
    }

    /// [`recorded`] against `y`'s `face` of a fragment whose pieces are the
    /// `lines`, each from its first point to its second. They are read one at
    /// a time, so they need not follow one another.
    fn settled(
        (y, face): (&crate::body::Body<f64>, crate::entity::FaceKey),
        lines: &[[Point3<f64>; 2]],
    ) -> (usize, Option<CandidateRead>) {
        let tol = Tol::witness();
        let mut x = crate::body::Body::<f64>::new();
        let pieces: Vec<_> = lines
            .iter()
            .map(|&[from, to]| {
                let seed = x.mvfs(from, geom_brep::FaceSense::ALONG).unwrap();
                let site = crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                };
                let line = x.mev_line(site, to, tol).unwrap();
                (line.edge, [seed.vertex, line.vertex])
            })
            .collect();
        let mut acc = ContactAcc::default();
        for vertex in pieces.iter().flat_map(|p| p.1) {
            let on = Some(geom_core::MarginDiag::value(0.0));
            let cells = [
                (Operand::A, Cell::Vertex(vertex)),
                (Operand::B, Cell::Face(face)),
            ];
            acc.vf(
                Operand::A,
                VfContact { vertex, face },
                PendingRow::on(cells[0], cells[1], on),
            );
        }
        let mark = acc.splits.mark(Operand::A);
        acc.in_face.push(InFace {
            place: [0, 0],
            x_is: Operand::A,
            fragment: pieces[0].0,
            mark,
            face,
        });
        for &(child, [vertex, _]) in &pieces[1..] {
            let split = crate::boolean::EdgeSplit {
                operand: Operand::A,
                parent: pieces[0].0,
                vertex,
                child,
                by: Cell::Face(face),
            };
            acc.splits.push(split).unwrap();
        }
        let bracket = Bracket::open();
        settle_in_face([&x, y], &mut acc, Band::linear(tol).unwrap()).unwrap();
        let record = bracket.finish();
        assert!(record.escalations.is_empty(), "the name alone says it");
        let named = record.marks.iter().find_map(Mark::candidate);
        let rows = acc.finish().unwrap().0.rows().count() - 2 * lines.len();
        (rows, named.map(|(read, _)| read))
    }

    /// A ruling lies in the wall; a chord of it has both ends there too and
    /// lies in no face.
    #[test]
    fn a_ruling_is_recorded_and_a_chord_is_not() {
        let stands = Some(CandidateRead::Stands);
        assert_eq!(recorded((1.0, 0.25), (1.0, 0.75)), (1, stands), "a ruling");
        assert_eq!(recorded((0.5, 0.25), (2.0, 0.25)), (0, None), "a chord");
    }

    /// **A piece whose carrier is not read against the face is unread**, and
    /// is not passed by as one off it: a line past a cone's apex, a thousandth
    /// of a radian off a ruling, whose two roots spread there past the band
    /// (`PoseRefusal::Meter`). It leaves no escalation, so its name is all
    /// that keeps a leaf from certifying past it. A piece beside it that the
    /// face holds is recorded, and does not speak for it. Red where the search
    /// answers the pair clear, or lets the held piece name it.
    #[test]
    fn a_piece_no_reading_places_is_unread() {
        let half = core::f64::consts::FRAC_PI_4;
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(half),
        ));
        let (y, face) = super::spline_face_rows::sheet_on(cone, (0.2, 1.4));
        let beside = 0.9 * Band::linear(Tol::witness()).unwrap().zero();
        let at = |turn: f64, off: f64, s: f64| {
            let (sin, cos) = (half + turn).sin_cos();
            Point3::new(s * sin + off * cos, 0.0, s * cos - off * sin)
        };
        let ruling = [at(0.0, 0.0, 0.25), at(0.0, 0.0, 0.75)];
        let off = [at(1e-3, beside, 0.0), at(1e-3, beside, 1.0)];
        let settled = |lines: &[_]| settled((&y, face), lines);
        assert_eq!(
            settled(&[ruling]),
            (1, Some(CandidateRead::Stands)),
            "a ruling"
        );
        let unread = Some(CandidateRead::Unread);
        assert_eq!(settled(&[off]), (0, unread), "off it");
        assert_eq!(settled(&[ruling, off]), (1, unread), "one of each");
        assert_eq!(settled(&[off, ruling]), (1, unread), "in either order");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod arc_end_rows {
    use super::wall_crossing;
    use crate::test_support_fixtures::half_disc_cap;
    use geom_core::{Band, Tol, Vec3};

    /// **A wall root beside an arc's end is read by how near its line
    /// passes the end's corner.** A line from a sphere's centre crosses it
    /// beside the half-disc cap's arc end. Where the line passes within
    /// the zero band of the corner, the root and the corner are one
    /// meeting, though the root's own point stands `≈ 1.34·zero` from it,
    /// past the band `(ε, 1.25ε)`. Where the line passes the corner inside
    /// the band's gap, the root escalates.
    #[test]
    fn a_root_beside_an_arc_end_is_read_by_how_near_its_line_passes_the_corner() {
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        let (body, cap, end) = half_disc_cap(0.0, tol);
        let narrow = Band::new(zero, 1.25 * zero).unwrap();
        let read = |x: f64, y: f64| {
            let q = end + Vec3::new(x * zero, y * zero, 0.0);
            let reach = (q - geom_core::Point3::origin()).norm();
            let sphere = geom::Surface::Sphere {
                frame: geom::Frame::new(
                    geom_core::Point3::origin(),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(reach, tol),
            };
            let line = geom::Curve3::line(
                geom_core::Point3::origin(),
                geom_core::UnitVec3::chord(q - geom_core::Point3::origin()).0,
            );
            wall_crossing(
                &body,
                cap,
                crate::boolean::Operand::B,
                &sphere,
                &line,
                0.5 * reach,
                1.5 * reach,
                super::EdgeEnds::unnamed(),
                narrow,
                &super::door_escalates,
            )
        };
        let got = read(-0.95, 0.95);
        let Ok(super::SpanVerdict::Pierce {
            p,
            at: super::StandsOn::OnVertex(corner, _),
            ..
        }) = &got
        else {
            panic!("the line meets the corner: {got:?}");
        };
        assert!((*p - end).norm() <= zero, "split off the corner: {p:?}");
        let (_, stored) = body.vertex_points().find(|(v, _)| v == corner).unwrap();
        assert!((stored - end).norm() <= zero, "another corner: {stored:?}");
        let got = read(-0.3, 1.12);
        assert!(
            matches!(&got, Err(crate::boolean::BooleanError::Escalated(..))),
            "the line passes the corner in the band's gap: {got:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_face_rows {
    //! [`super::spline_face`], [`super::twin_edge`] and the boundary
    //! placement [`super::along_boundary`], on a cylinder wall sheet
    //! re-labelled onto a spline surface: the boundary pass reads only
    //! the face's boundary edges, and the surface it carries is read only
    //! where the boundary leaves a span undecided
    //! ([`super::spline_interior`]); then on a twisted spline sheet whose
    //! trim lies on its chart, where it is read.
    use super::{ContactAcc, CurvedEvent, LyingIn, curved_face_arm, read_lying_in, twin_edge};
    use crate::body::Body;
    use crate::boolean::{BooleanError, Glue, GluedPair, GluedPairs, Operand};
    use crate::entity::{EdgeKey, FaceKey};
    use crate::null::CurveGeom;
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, prism};
    use geom::{Curve3, Surface};
    use geom_brep::curve_pair::Span;
    use geom_core::{Band, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A unit cylinder wall sheet over azimuth `(u0, u1)` and height
    /// `[0, 1]`, its face re-labelled onto a bilinear spline patch.
    fn spline_sheet(u: (f64, f64)) -> (Body<f64>, FaceKey) {
        use geom::surfaces::nurbs::NurbsSurface;
        use geom_core::spline::KnotVector;
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::new(1).unwrap());
        let control = vec![
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 1.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 1.0),
        ];
        let patch = NurbsSurface::new(kv.clone(), kv, control, vec![1.0; 4]).unwrap();
        sheet_on(Surface::Nurbs(std::sync::Arc::new(patch)), u)
    }

    /// That sheet, its face re-labelled onto `surface`.
    pub(super) fn sheet_on(surface: Surface<f64>, u: (f64, f64)) -> (Body<f64>, FaceKey) {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let face = cyl_wall_sheet(&mut body, CylFrame::canonical(1.0), u, (0.0, 1.0), tol);
        body.lifting_rechart_refusals_for_tests(|body| {
            body.set_face_surfaces_describing(
                vec![crate::construction::Rechart::new(
                    surface,
                    face,
                    geom_brep::FaceSense::ALONG,
                )],
                &[],
                tol,
            )
        })
        .unwrap();
        (body, face)
    }

    /// **What each event says that the pair holds** (`separating::NotShownApart`),
    /// by what the event means: a point of the edge on the face, no such point,
    /// or a question still to come. Red where an end that another face holds
    /// counts as a point of this one, and where an edge that lies in or a touch
    /// deferred, both read again after a split, counts as an answer.
    #[test]
    fn an_event_says_what_its_pair_holds() {
        use crate::separating::PairHolds::{Clear, SharesAPoint, Unanswered};
        let on = super::OnCurved {
            rule: super::MintedRule::LiesOn(super::LyingEnds::Outside),
            side: super::VertexFaceRead::Curved,
        };
        let pierce = CurvedEvent::Pierce {
            t: 0.5,
            p: Point3::new(1.0, 0.0, 0.5),
            at: super::StandsOn::In(super::MintedBy::Crossing),
            plane: None,
            chart: None,
            on_edge: None,
            node: None,
        };
        let on_the_face = [
            pierce,
            CurvedEvent::Recorded,
            CurvedEvent::Lies { recorded: true, on },
            CurvedEvent::Along { recorded: true },
        ];
        let off_it = [CurvedEvent::None, CurvedEvent::FaceFree { clear: true }];
        let still_to_come = [
            CurvedEvent::Deferred,
            CurvedEvent::Lies {
                recorded: false,
                on,
            },
            CurvedEvent::Along { recorded: false },
            // The end is another face's, and the rest of the edge was not read.
            CurvedEvent::FaceFree { clear: false },
        ];
        let says = |events: &[CurvedEvent<f64>], holds| {
            for event in events {
                assert_eq!(event.holds(), holds, "{event:?}");
            }
        };
        says(&on_the_face, SharesAPoint);
        says(&off_it, Clear);
        says(&still_to_come, Unanswered);
    }

    /// **What the search makes of each event**: a pair with no answer is unread,
    /// but for an edge that lies on the face, which is asked again. Red where an
    /// edge off the face at another face's vertex, and not read clear of it, goes
    /// as clear.
    #[test]
    fn a_pair_with_no_answer_is_unread_but_for_an_edge_that_lies() {
        use crate::boolean::reduce::{Examined, MintedRule, OnCurved, VertexFaceRead};
        use geom_core::k_stats::CandidateRead::{Clear, Stands, Unread};
        let on = || OnCurved {
            rule: MintedRule::Declared {
                interior_clear: false,
            },
            side: VertexFaceRead::Curved,
        };
        let lies = |recorded| CurvedEvent::Lies { on: on(), recorded };
        let along = |recorded| CurvedEvent::Along { recorded };
        let rows: [(CurvedEvent<f64>, _); 9] = [
            (CurvedEvent::None, Clear),
            (CurvedEvent::FaceFree { clear: true }, Clear),
            (CurvedEvent::FaceFree { clear: false }, Unread),
            (CurvedEvent::Deferred, Unread),
            (CurvedEvent::Recorded, Stands),
            (lies(true), Stands),
            (lies(false), Clear),
            (along(true), Stands),
            (along(false), Clear),
        ];
        for (event, read) in rows {
            assert_eq!(Examined::of_event(&event).read(), read, "{event:?}");
        }
    }

    /// **An edge from a vertex of the next wall on the cylinder is clear of this
    /// one**, where the rest of it is read clear: it leaves the vertex as a chord,
    /// and its other crossing of the cylinder is `past` the wall's side. Where that
    /// crossing is in the band's gap off the side the pair is not answered. Red
    /// where the vertex that the next wall holds counts as a point of this one,
    /// and where a crossing in the gap is read clear.
    #[test]
    fn an_edge_from_the_next_walls_vertex_is_clear_of_this_one() {
        use crate::separating::PairHolds;
        let tol = Tol::witness();
        let at = |u: f64| Point3::new(u.cos(), u.sin(), 0.5);
        let from = 1.5_f64;
        let holds = |past: f64| {
            let mut y = Body::<f64>::new();
            let round = CylFrame::canonical(1.0);
            let near = cyl_wall_sheet(&mut y, round, (0.0, 1.0), (0.0, 1.0), tol);
            cyl_wall_sheet(&mut y, round, (from, 2.0), (0.5, 1.5), tol);
            let outward = geom_brep::FaceSense::ALONG;
            crate::test_support_fixtures::set_sheet_sense(&mut y, near, outward, tol);
            let (p, q) = (at(from), at(1.0 + past));
            let along = (q - p).normalize();
            let end = p + along;
            // Which way round the triangle runs is the prism's to have, not the edge's.
            let out = p + (p - Point3::new(0.0, 0.0, 0.5)) * 2.0;
            let (e, o) = (end - p, out - p);
            let mut corners = [(p.x, p.y), (end.x, end.y), (out.x, out.y)];
            if e.x * o.y - e.y * o.x < 0.0 {
                corners.swap(1, 2);
            }
            let x = crate::test_support_fixtures::prism_z::<f64>(&corners, 0.5, 1.0, tol).body;
            let chord = |ek: &EdgeKey| {
                let curve = x.edge(*ek).unwrap().certified().unwrap();
                let (t0, t1) = curve.params();
                let ends = [t0, t1].map(|t| curve.carrier().eval(t));
                let is = |a: Point3<f64>, b: Point3<f64>| (a - b).norm() < 1e-12;
                (is(ends[0], p) && is(ends[1], end)) || (is(ends[1], p) && is(ends[0], end))
            };
            let ek = x.edges().map(|(k, _)| k).find(chord).unwrap();
            let event = arm(&x, ek, &mut y, near, &mut ContactAcc::default());
            let holds = event
                .as_ref()
                .map_or(PairHolds::Unanswered, CurvedEvent::holds);
            (holds, format!("{event:?}"))
        };
        let (clear, event) = holds(1e-3);
        assert_eq!(clear, PairHolds::Clear, "{event}");
        assert!(event.contains("FaceFree"), "{event}");
        // The chord meets the cylinder at half the turn between its ends, so
        // it passes the wall's side that much nearer than where it crosses.
        let gap = 0.5 * (band().zero() + band().escalate());
        let (unread, event) = holds(gap / (0.5 * (from - 1.0)).sin());
        assert_eq!(unread, PairHolds::Unanswered, "{event}");
    }

    /// **An edge of a kind that no arm reads still rests on the separating test in
    /// front of it**: a sheet with a spiric edge, its plane `v` past the pads
    /// beside a unit wall. The arm refuses the edge at every `v`, with nothing read
    /// of where it lies. The members with the sheet off the wall are clear by the
    /// test, so over a box where `v` turns sign the test is left open, though the
    /// refusal leaves nothing. Red where a refusal counts as the pair's answer.
    #[test]
    fn an_edge_no_arm_reads_leaves_the_test_open() {
        use geom_core::{Bounds, Decide, Interval, ParamSymbol, RigidMotion, Sym, SymBudget};
        // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls sweep_direction, which
        // carries the bound; reads no bracket of its own
        fn swept<T: Decide + Bounds + crate::props::AtRestPolicy>(v: T) -> (bool, Vec<String>) {
            let tol = Tol::witness();
            let mut wall = Body::<T>::new();
            let round = CylFrame::canonical(1.0);
            cyl_wall_sheet(&mut wall, round, (-1.0, 1.0), (0.0, 1.0), tol);
            // The sheet stands in the plane `x = 1`, before the middle of the wall.
            let ring = (2.0, 0.5, 1.0);
            let (sheet, _, _) =
                crate::test_support_fixtures::spiric_cap_in::<T>(ring, (-1.0, 1.0), &[], tol);
            let off = v + T::from_f64(2.0 * crate::boxes::sweep_pad(band()));
            let by = Vec3::new(off, T::from_f64(-2.15), T::from_f64(0.5));
            let by = RigidMotion::translation(by).unwrap();
            let mut sheet = crate::transform::transform_rigid(&sheet, &by).unwrap();
            let tips = crate::sector_shape::SlitTips::of(&sheet);
            let bracket = geom_core::k_stats::Bracket::open();
            let swept = crate::boolean::reduce::sweep_direction(
                (&mut sheet, &tips),
                &mut wall,
                Operand::A,
                &GluedPairs::default(),
                &mut ContactAcc::default(),
                band(),
                crate::boolean::reduce::SweepStrategy::Realized,
                &crate::boolean::reduce::SweepKnobs::default(),
                None,
                &mut Vec::new(),
                &crate::separating::OperandAxes::new(),
                tol,
            );
            let refused = match swept {
                Ok(()) => false,
                Err(BooleanError::EdgeCarrierUnsupported { .. }) => true,
                Err(other) => panic!("no arm reads a spiric edge here: {other:?}"),
            };
            let left = bracket.finish().escalations;
            let names = left.iter().map(|e| e.predicate().to_string());
            (refused, names.collect())
        }
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let (lo, hi) = (-1e-3, 1e-3);
        let over = || {
            let v = ParamSymbol::new(test_utils::symbol_id("off"));
            swept(Sym::param_over(v, Interval::from_bounds(lo, hi), lo, hi))
        };
        let (boxed, _) = geom_core::sym::with_session(budget, over);
        let apart = vec!["topo::SeparatingRead::Apart".to_string()];
        assert_eq!(boxed, (true, apart), "over the box");
        assert_eq!(swept(hi), (false, Vec::new()), "off the wall");
        assert_eq!(swept(lo), (true, Vec::new()), "across the wall");
    }

    /// The edge of `body` whose carrier is a circle at height `z`.
    fn rim(body: &Body<f64>, z: f64) -> EdgeKey {
        body.edges()
            .find(|(_, e)| {
                let Some(CurveGeom::Certified(c)) = body.get_curve_geom(e.curve) else {
                    return false;
                };
                matches!(c.carrier(), Curve3::Circle(circle @ geom::Circle { .. }) if (circle.frame().origin().z - z).abs() < 1e-12)
            })
            .map(|(k, _)| k)
            .expect("the rim")
    }

    /// `curved_face_arm` of `x`'s edge `ek` against `y`'s `face`.
    fn arm(
        x: &Body<f64>,
        ek: EdgeKey,
        y: &mut Body<f64>,
        face: FaceKey,
        acc: &mut ContactAcc,
    ) -> Result<CurvedEvent<f64>, BooleanError> {
        let none = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        arm_under(x, ek, y, face, &none, acc)
    }

    /// The record that a face `ek` bounds is glued one carrier with `face`.
    fn glued_along(x: &Body<f64>, ek: EdgeKey, face: FaceKey) -> GluedPairs<f64> {
        let edge = x.get_edge(ek).unwrap();
        let bounds = x.face_of_half_edge(edge.he_plus).unwrap();
        let pair = GluedPair::new(bounds, face, crate::contact::GlueClass::Rest);
        let glue = Glue {
            pairs: vec![pair],
            ..Glue::none()
        };
        GluedPairs::of_one_carrier(&glue, [(bounds, face)].into_iter().collect())
    }

    /// [`arm`] under the glue `declared`.
    fn arm_under(
        x: &Body<f64>,
        ek: EdgeKey,
        y: &mut Body<f64>,
        face: FaceKey,
        declared: &GluedPairs<f64>,
        acc: &mut ContactAcc,
    ) -> Result<CurvedEvent<f64>, BooleanError> {
        curved_face_arm(
            x,
            y,
            Operand::A,
            x.proven_edge(ek),
            face,
            declared,
            acc,
            band(),
            Tol::witness(),
        )
    }

    /// **A spline edge that bounds a face glued to a cylinder wall is read
    /// on it by the record**: one along a ruling of the wall, inside the
    /// trim, has its two ends recorded in the face and no crossing searched
    /// for. With no record the search meets the wall along the whole edge
    /// and refuses. The edge stands off the wall by less than the zero band,
    /// and the row of each end quotes that offset.
    #[test]
    fn a_spline_edge_of_a_glued_face_lies_on_a_wall_by_the_record() {
        let tol = Tol::witness();
        let off = 0.5 * band().zero();
        // The edge runs from `(1, 1, 0)` to `(1, 1, 1)`.
        let (x, [ek, _]) = crate::test_support_fixtures::two_cubes_on_one_spline_edge(tol);
        let read = |glued: bool| {
            let mut y = Body::<f64>::new();
            let frame = CylFrame {
                origin: Point3::new(-off, 1.0, 0.0),
                ..CylFrame::canonical(1.0)
            };
            let face = cyl_wall_sheet(&mut y, frame, (-0.5, 0.5), (-1.0, 2.0), tol);
            let sense = geom_brep::FaceSense::ALONG;
            crate::test_support_fixtures::set_sheet_sense(&mut y, face, sense, tol);
            let mut acc = ContactAcc::default();
            let event = if glued {
                arm_under(&x, ek, &mut y, face, &glued_along(&x, ek, face), &mut acc)
            } else {
                arm(&x, ek, &mut y, face, &mut acc)
            };
            let (contacts, rows) = acc.finish().unwrap();
            (event, contacts.on(Operand::A).count(), quotes(&rows))
        };
        let (event, recorded, quoted) = read(true);
        assert!(
            matches!(event, Ok(CurvedEvent::Lies { recorded: true, .. })),
            "{event:?}"
        );
        assert_eq!(recorded, 2, "both ends are in the face");
        assert_eq!(quoted.len(), 2, "{quoted:?}");
        for margin in quoted {
            assert!((margin - off).abs() < 1e-2 * off, "{margin} for {off}");
        }
        let (event, ..) = read(false);
        assert!(event.is_err(), "{event:?}");
    }

    /// The offset each of `rows` quotes.
    fn quotes(rows: &[super::PendingRow]) -> Vec<f64> {
        rows.iter()
            .map(
                |row| match row.margin.map(|m| m.diagnostic_f64_for_error_text()) {
                    Some(geom_core::ErrorTextReading::Value(off)) => off,
                    other => panic!("a row quotes its vertex's offset: {other:?}"),
                },
            )
            .collect()
    }

    /// **An edge that bounds a face glued to a spline face is read on it by
    /// the record**: a line lying in a flat spline top, inside its trim, has
    /// its two ends recorded there. With no record the search for a meeting
    /// of the line and the chart finds no box clear and refuses.
    #[test]
    fn an_edge_of_a_glued_face_lies_on_a_spline_face_by_the_record() {
        let tol = Tol::witness();
        let base = [(0.3, 0.3), (0.6, 0.35), (0.4, 0.7)];
        let x = crate::test_support_fixtures::prism_z::<f64>(&base, 1.0, 2.0, tol).body;
        let on_top = |v| {
            let p = x.get_point(x.get_vertex(v).unwrap().point).unwrap();
            p.z == 1.0
        };
        let (ek, _) = x
            .edges()
            .find(|&(k, _)| {
                x.edge_vertices(k)
                    .is_some_and(|(u, v)| on_top(u) && on_top(v))
            })
            .unwrap();
        let read = |glued: bool| {
            let top = crate::test_support_fixtures::raised_top(0.0);
            let (mut y, face) = crate::test_support_fixtures::cube_topped_by(top);
            let mut acc = ContactAcc::default();
            let event = if glued {
                arm_under(&x, ek, &mut y, face, &glued_along(&x, ek, face), &mut acc)
            } else {
                arm(&x, ek, &mut y, face, &mut acc)
            };
            (event, acc.records.on(Operand::A).count())
        };
        let (event, recorded) = read(true);
        assert!(matches!(event, Ok(CurvedEvent::Recorded)), "{event:?}");
        assert_eq!(recorded, 2, "both ends are in the face");
        let (event, _) = read(false);
        assert!(event.is_err(), "{event:?}");
    }

    /// **A quoted offset is a margin whatever it reads**: on the face, in
    /// band, past it, and one that cannot be read. None of them refuses,
    /// and none leaves a verdict or an escalation on the log.
    #[test]
    fn a_quoted_offset_answers_in_band_past_it_and_unread() {
        use geom_core::MarginKind;
        let zero = band().zero();
        let bracket = geom_core::k_stats::Bracket::open();
        let kinds = [0.0, 5.0 * zero, 1e6 * zero, f64::NAN]
            .map(|off| super::quoted(super::VertexFaceRead::Plane, off, band()).kind());
        let logged = bracket.finish();
        assert_eq!(
            kinds,
            [
                MarginKind::Value,
                MarginKind::Value,
                MarginKind::Value,
                MarginKind::Invalid
            ]
        );
        assert!(
            logged.verdicts.is_empty() && logged.escalations.is_empty(),
            "nothing is logged"
        );
    }

    /// **A vertex minted on an edge that rides a wall is on it by the
    /// record** ([`MintedRule::Rides`]): a cut of a rim standing five zero
    /// bands off the wall, in band, is placed inside the wall's trim and no
    /// side is asked of it. The rule of an edge the arm measured refuses the
    /// same vertex.
    #[test]
    fn a_vertex_minted_on_a_riding_edge_is_placed_with_no_side_asked() {
        use super::{MintedRule, OnCurved};
        let tol = Tol::witness();
        let sheet = |r: f64, u, v| {
            let mut body = Body::<f64>::new();
            let face = cyl_wall_sheet(&mut body, CylFrame::canonical(r), u, v, tol);
            // The face's loop as its sense has it: the face is the window.
            let sense = geom_brep::FaceSense::ALONG;
            crate::test_support_fixtures::set_sheet_sense(&mut body, face, sense, tol);
            (body, face)
        };
        let read = |rule| {
            let (mut y, face) = sheet(1.0, (0.2, 1.4), (0.0, 1.0));
            let (mut x, _) = sheet(1.0 + 5.0 * band().zero(), (0.4, 0.8), (0.5, 0.75));
            let ek = rim(&x, 0.5);
            let edge = x.get_edge(ek).unwrap().clone();
            let w = x.split_edge(ek, 0.5, tol).unwrap().vertex;
            let on = OnCurved {
                rule,
                side: super::VertexFaceRead::Curved,
            };
            let mut acc = ContactAcc::default();
            read_lying_in(
                (
                    &x,
                    &crate::sector_shape::SlitTips::of(&x),
                    Operand::A,
                    ek,
                    &edge,
                ),
                &mut y,
                w,
                &[([0, 0], LyingIn::Curved(face, on))],
                &GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default()),
                &mut acc,
                band(),
                tol,
            )
            .and_then(|()| acc.finish())
            .map(|(contacts, rows)| {
                let recorded = contacts
                    .on(Operand::A)
                    .filter(|c| c.record.face == face && c.record.vertex == w)
                    .count();
                (recorded, quotes(&rows))
            })
        };
        let (recorded, quoted) = read(MintedRule::Rides).unwrap();
        assert_eq!(recorded, 1, "recorded in the face");
        // The offset it stands at, in band, is quoted and not decided.
        let off = 5.0 * band().zero();
        assert!(
            matches!(quoted[..], [margin] if (margin - off).abs() < 1e-2 * off),
            "{quoted:?} for {off}"
        );
        let measured = read(MintedRule::Declared {
            interior_clear: true,
        });
        assert!(
            matches!(measured, Err(BooleanError::Escalated { .. })),
            "{measured:?}"
        );
    }

    /// **A rim along part of a spline face's rim lies along it**: its
    /// shared end is recorded at the face's vertex, its other end splits
    /// the face's rim and is recorded at the vertex the split mints; a
    /// vertex a later split mints on the rim is placed on the face's rim
    /// the same way ([`LyingIn::Along`]).
    #[test]
    fn a_rim_along_part_of_a_spline_faces_rim_splits_it_at_its_end() {
        let tol = Tol::witness();
        let (mut y, face) = spline_sheet((0.2, 1.4));
        let (mut x, _) = spline_sheet((0.2, 0.8));
        let ek = rim(&x, 0.0);
        let before = y.vertices().count();
        let mut acc = ContactAcc::default();
        match arm(&x, ek, &mut y, face, &mut acc) {
            Ok(CurvedEvent::Along { recorded: true }) => {}
            other => panic!("the rim lies along the face's rim: {other:?}"),
        }
        assert_eq!(acc.records.vv().count(), 2, "both ends recorded");
        assert_eq!(
            y.vertices().count(),
            before + 1,
            "the face's rim split at the far end"
        );
        // A vertex minted on the rim afterwards, at its middle.
        let edge = x.get_edge(ek).unwrap().clone();
        let w = x.split_edge(ek, 0.5, tol).unwrap().vertex;
        read_lying_in(
            (
                &x,
                &crate::sector_shape::SlitTips::of(&x),
                Operand::A,
                ek,
                &edge,
            ),
            &mut y,
            w,
            &[([0, 0], LyingIn::Along(face))],
            &GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default()),
            &mut acc,
            band(),
            tol,
        )
        .unwrap();
        assert_eq!(acc.records.vv().count(), 3, "the minted vertex recorded");
        assert_eq!(
            y.vertices().count(),
            before + 2,
            "the face's rim split there"
        );
    }

    /// **An edge joining two vertices of the face's body that is no edge
    /// of it records its ends**: a chord across the sheet, from one corner
    /// to the opposite one, ends on the face's boundary, meets it nowhere
    /// else, and is no edge of `y`, so its interior is the interior door's,
    /// which finds the chord clear of the patch (it stays on the side
    /// `x + y > 1` of the patch's plane), and each end is recorded at the
    /// corner vertex it lands on.
    #[test]
    fn a_chord_between_two_corners_of_a_spline_face_records_its_ends() {
        let tol = Tol::witness();
        let (mut y, face) = spline_sheet((0.2, 1.4));
        let at = |a: f64, z: f64| Point3::new(a.cos(), a.sin(), z);
        let mut x = Body::<f64>::new();
        let seed = x.mvfs(at(0.2, 0.0), geom_brep::FaceSense::ALONG).unwrap();
        let chord = x
            .mev_line(
                crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                at(1.4, 1.0),
                tol,
            )
            .unwrap();
        let mut acc = ContactAcc::default();
        match arm(&x, chord.edge, &mut y, face, &mut acc) {
            Ok(CurvedEvent::Recorded) => {}
            other => panic!("the chord's interior is clear, its ends recorded: {other:?}"),
        }
        assert_eq!(acc.records.vv().count(), 2, "both ends at corners");
    }

    /// A flat spline patch in `z = 0` bounded by the parabola
    /// `(2s, 4s(1−s), 0)` on `s ∈ [0, 1]`, a quadratic NURBS edge, and its
    /// chord along the `x` axis from `(2, 0, 0)` back to the origin. The
    /// sheet, its face, the parabola and the chord.
    fn parabola_sheet() -> (Body<f64>, FaceKey, EdgeKey, EdgeKey) {
        use geom::surfaces::nurbs::NurbsSurface;
        use geom_core::spline::KnotVector;
        let tol = Tol::witness();
        let (mut y, face, arc) = super::curved_lane_spline_rows::spline_sheet(
            [
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 2.0, 0.0),
                Point3::new(2.0, 0.0, 0.0),
            ],
            [1.0; 3],
            Vec3::unit_z(),
        );
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::new(1).unwrap());
        let control = vec![
            Point3::new(-1.0, -1.0, 0.0),
            Point3::new(-1.0, 3.0, 0.0),
            Point3::new(3.0, -1.0, 0.0),
            Point3::new(3.0, 3.0, 0.0),
        ];
        let patch = NurbsSurface::new(kv.clone(), kv, control, vec![1.0; 4]).unwrap();
        y.lifting_rechart_refusals_for_tests(|body| {
            body.set_face_surfaces_describing(
                vec![crate::construction::Rechart::new(
                    Surface::Nurbs(std::sync::Arc::new(patch)),
                    face,
                    geom_brep::FaceSense::ALONG,
                )],
                &[],
                tol,
            )
        })
        .unwrap();
        let chord = y
            .edges()
            .map(|(k, _)| k)
            .find(|&k| k != arc)
            .expect("the chord");
        (y, face, arc, chord)
    }

    /// A body holding the one line edge from `a` to `b`, in `z = 0`.
    fn line_in_plane(a: [f64; 2], b: [f64; 2]) -> (Body<f64>, EdgeKey) {
        let mut x = Body::<f64>::new();
        let seed = x
            .mvfs(Point3::new(a[0], a[1], 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let ek = x
            .mev_line(
                crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::new(b[0], b[1], 0.0),
                Tol::witness(),
            )
            .unwrap()
            .edge;
        (x, ek)
    }

    /// The parameters of the certified edges at `w`.
    fn spans_at(y: &Body<f64>, w: crate::entity::VertexKey) -> Vec<(f64, f64)> {
        y.edges_of_vertex(w)
            .unwrap()
            .into_iter()
            .map(|e| {
                let e = y.get_edge(e).unwrap();
                match y.get_curve_geom(e.curve) {
                    Some(CurveGeom::Certified(c)) => c.params(),
                    other => panic!("a certified child: {other:?}"),
                }
            })
            .collect()
    }

    /// **A meeting on a spline boundary edge splits it where the meeting
    /// reading put the point** ([`parabola_sheet`]): a line in the patch's
    /// plane from `(1, ¼)` across the parabola's apex `(1, 1)`, which it
    /// reaches at `t = ¾` and the parabola at `s = ½`. The pierce lands on
    /// the parabola carrying `½`, the split there leaves two children
    /// meeting at `½`, and the same split without the carried parameter
    /// is the spline's typed refusal, since its carrier has no point
    /// parameter to read back. The held parameter is the parabola's own:
    /// carried to the chord, the split refuses.
    #[test]
    fn a_meeting_on_a_spline_boundary_edge_splits_it_at_the_meetings_parameter() {
        let tol = Tol::witness();
        let (mut y, face, arc, chord) = parabola_sheet();
        let (x, ek) = line_in_plane([1.0, 0.25], [1.0, 1.25]);
        let mut acc = ContactAcc::default();
        let (p, on_edge) = match arm(&x, ek, &mut y, face, &mut acc) {
            Ok(CurvedEvent::Pierce {
                t,
                p,
                at: super::StandsOn::OnEdge(e, _),
                on_edge,
                ..
            }) => {
                assert_eq!(e, arc, "the pierce lands on the spline edge");
                assert!(
                    (t - 0.75).abs() < 1e-9,
                    "three quarters along the line: {t}"
                );
                assert!(
                    (p - Point3::new(1.0, 1.0, 0.0)).norm() < 1e-9,
                    "at the apex: {p:?}"
                );
                (p, on_edge)
            }
            other => panic!("a pierce on the spline edge: {other:?}"),
        };
        let by = crate::boolean::Cell::Edge(ek);
        let split = |y: &mut Body<f64>, edge, held| {
            super::split_other_at_point(
                y,
                Operand::B,
                edge,
                (p, held, None),
                by,
                band(),
                tol,
                &mut ContactAcc::default(),
            )
        };
        match split(&mut y.clone(), arc, None) {
            Err(BooleanError::PointSplitCarrierUnsupported {
                operand: Operand::B,
                edge,
            }) => assert_eq!(edge, arc, "the spline edge's own refusal"),
            other => panic!("read back on a spline carrier: {other:?}"),
        }
        match split(&mut y.clone(), chord, on_edge) {
            Err(BooleanError::ClassificationInvariant { what }) => {
                assert!(what.contains("not read on"), "{what}");
            }
            other => panic!("the parabola's parameter carried to the chord: {other:?}"),
        }
        let w =
            split(&mut y, arc, on_edge).expect("the spline edge splits at the carried parameter");
        let spans = spans_at(&y, w);
        assert_eq!(spans.len(), 2, "two children: {spans:?}");
        for (s0, s1) in spans {
            let at = if (s0 - 0.5).abs() < (s1 - 0.5).abs() {
                s0
            } else {
                s1
            };
            assert!(
                (at - 0.5).abs() < 1e-9,
                "a child ends at the arc's apex: ({s0}, {s1})"
            );
        }
    }

    /// **A point the boundary reading places on a spline edge splits it at
    /// the point's foot** ([`super::OnEdgeAt::near`]), on the curve or half
    /// the band's zero to either side of it. The edge has a knot at `0.4`,
    /// the joint of its two first pieces, and is halved towards it from
    /// both, so there no piece's middle is the point's parameter and one on
    /// either side holds the point.
    #[test]
    fn a_point_placed_on_a_spline_edge_splits_it_at_its_foot() {
        let tol = Tol::witness();
        let z = band().zero();
        let control = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.6, 1.0, 0.0),
            Point3::new(1.5, 1.1, 0.0),
            Point3::new(2.0, 0.0, 0.0),
        ];
        let (sheet, face, arc) = super::curved_lane_spline_rows::spline_sheet_on(
            &[0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0],
            &control,
            &[1.0; 4],
            Vec3::unit_z(),
        );
        let carrier = super::certified(sheet.proven_edge(arc))
            .unwrap()
            .carrier()
            .clone();
        // Beside an end: its vertex to the zero, no answer in the band, and
        // past it a split, below, that refuses typed where
        // the piece it leaves there is itself in the band.
        let place = |t: f64| {
            let p = carrier.eval(t);
            crate::contain::contfp_decided(&sheet, face, Vec3::unit_z(), p, band())
        };
        let past = |zeros: f64| zeros * z / carrier.ders1(0.0).1.norm();
        for t in [past(0.5), 1.0 - past(0.5)] {
            let (placed, on) = place(t).unwrap();
            assert!(
                matches!(placed, crate::contain::FaceContainment::OnVertex(_)),
                "{t}: {placed:?}"
            );
            assert_eq!(on.and_then(|on| on.near), None, "{t}");
        }
        assert!(matches!(
            place(past(3.0)),
            Err(crate::contain::ContainError::Escalated { .. })
        ));
        for t in [past(30.0), past(100.0), 0.07, 0.2, 0.4, 0.55, 0.7, 0.93] {
            let (at, d) = carrier.ders1(t);
            for off in [0.0, 0.5 * z, -0.5 * z] {
                let p = at + Vec3::unit_z().cross(d).normalize() * off;
                let (placed, on) =
                    crate::contain::contfp_decided(&sheet, face, Vec3::unit_z(), p, band())
                        .unwrap();
                assert_eq!(
                    placed,
                    crate::contain::FaceContainment::OnEdge(arc),
                    "{t}, {off:e}"
                );
                let near = on.and_then(|on| on.near).expect("the reading names it");
                assert!((carrier.eval(near) - p).norm() <= z, "{t}, {off:e}: {near}");
                if t == 0.4 {
                    assert!(near != t, "no piece's middle is the joint");
                    let mirrored = carrier.eval(2.0 * t - near);
                    assert!((mirrored - p).norm() <= z, "held from both sides");
                }
                let mut y = sheet.clone();
                let split = super::split_other_at_point(
                    &mut y,
                    Operand::B,
                    arc,
                    (p, None, Some(near)),
                    crate::boolean::Cell::Face(face),
                    band(),
                    tol,
                    &mut ContactAcc::default(),
                );
                if t == past(30.0) {
                    // The piece left before the point is read in the band.
                    assert!(
                        matches!(split, Err(BooleanError::CrossingInsertion { .. })),
                        "{off:e}: {split:?}"
                    );
                    continue;
                }
                let w = split.unwrap_or_else(|e| panic!("{t}, {off:e}: {e:?}"));
                let spans = spans_at(&y, w);
                assert_eq!(spans.len(), 2, "{t}, {off:e}: {spans:?}");
                for (s0, s1) in spans {
                    let cut = if (s0 - t).abs() < (s1 - t).abs() {
                        s0
                    } else {
                        s1
                    };
                    assert!((cut - t).abs() < 1e-11, "{t}, {off:e}: cut at {cut}");
                }
            }
        }
    }

    /// **A meeting on a spline face's line edge carries the line's own
    /// parameter**, the one the carrier's read-back names to the meeting's
    /// certificate ([`parabola_sheet`]'s chord, crossed by lines from
    /// inside the face, one near each end). An analytic boundary edge
    /// takes the held parameter too.
    #[test]
    fn a_meeting_on_a_spline_faces_line_edge_holds_the_read_back_parameter() {
        let (y, face, _, chord) = parabola_sheet();
        let cases: &[([f64; 2], [f64; 2])] = &[
            ([0.7, 0.5], [0.7, -0.5]),
            ([0.3, 0.6], [1.1, -0.4]),
            ([0.123456789, 0.31], [1.7654321, -0.27]),
            ([1.9, 0.05], [1.95, -0.05]),
            ([0.05, 0.05], [0.0999, -0.05]),
        ];
        for &(a, b) in cases {
            let (x, ek) = line_in_plane(a, b);
            let mut y = y.clone();
            let (p, held) = match arm(&x, ek, &mut y, face, &mut ContactAcc::default()) {
                Ok(CurvedEvent::Pierce {
                    p,
                    at: super::StandsOn::OnEdge(e, _),
                    on_edge,
                    ..
                }) if e == chord => (p, on_edge),
                other => panic!("{a:?} → {b:?}: a pierce on the chord: {other:?}"),
            };
            let s = super::held_param(held, chord)
                .unwrap()
                .unwrap_or_else(|| panic!("{a:?} → {b:?}: the chord holds no parameter"));
            let curve = super::certified(y.proven_edge(chord)).unwrap().clone();
            let back = super::point_param(&y, Operand::B, chord, &curve, p).unwrap();
            assert!(
                (s - back).abs() <= 1e-12,
                "{a:?} → {b:?}: held {s} against read-back {back}"
            );
        }
    }

    /// **A meeting `δ = c·ε` from a boundary edge's end either refuses
    /// typed or splits the edge at its held parameter**: a line from
    /// `(δ, δ)` across [`parabola_sheet`]'s chord at `(δ, 0)`, the chord's
    /// parameter `2 − δ`, by ε rows. Within the band of the end the
    /// interior walk floors; to ten bands out a reading of the meeting
    /// escalates; past that the pierce lands inside the chord with its
    /// parameter, and the split there succeeds. No outcome carries a
    /// parameter to an end of the edge.
    #[test]
    fn a_meeting_eps_from_a_boundary_edges_end_refuses_or_splits_at_its_parameter() {
        let tol = Tol::witness();
        let eps = tol.eps();
        let (y, face, _, chord) = parabola_sheet();
        for c in [
            0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 10.0, 30.0, 100.0, 1e3, 1e4,
        ] {
            let d = c * eps;
            let (x, ek) = line_in_plane([d, d], [d, -0.1]);
            let mut y = y.clone();
            match arm(&x, ek, &mut y, face, &mut ContactAcc::default()) {
                Err(BooleanError::SplineCrossingUnsettled {
                    why: geom_brep::roots::Unsettled::Floor,
                    ..
                }) if c <= 0.5 => {}
                Err(BooleanError::Escalated(asked))
                    if matches!(
                        asked.decision(),
                        crate::boolean::BooleanDecision::Crossing(
                            crate::boolean::CrossingDecision::OnEdge,
                        )
                    ) && (1.0..=5.0).contains(&c) => {}
                Err(BooleanError::CurvedPierceEscalated { .. }) if c == 10.0 => {}
                Ok(CurvedEvent::Pierce {
                    p,
                    at: super::StandsOn::OnEdge(e, _),
                    on_edge,
                    ..
                }) if c >= 30.0 => {
                    assert_eq!(e, chord, "c {c}: on the chord");
                    let s = super::held_param(on_edge, chord)
                        .unwrap()
                        .unwrap_or_else(|| panic!("c {c}: the chord holds no parameter"));
                    assert!((s - (2.0 - d)).abs() <= 1e-12, "c {c}: held {s}");
                    super::split_other_at_point(
                        &mut y,
                        Operand::B,
                        chord,
                        (p, on_edge, None),
                        crate::boolean::Cell::Edge(ek),
                        band(),
                        tol,
                        &mut ContactAcc::default(),
                    )
                    .unwrap_or_else(|e| panic!("c {c}: the chord splits at {s}: {e:?}"));
                }
                other => panic!("ε {eps:e}, c {c}: {other:?}"),
            }
        }
    }

    /// The twisted sheet `(u, v, 0.6·u·v)` over `[¼, ¾]²`, and a body
    /// holding the one line edge from `p` to `q`.
    fn twisted_and_a_line(
        p: Point3<f64>,
        q: Point3<f64>,
    ) -> (Body<f64>, FaceKey, Body<f64>, EdgeKey) {
        use crate::spline_region::rows::{rect, sheet, twisted};
        let tol = Tol::witness();
        let chart = twisted(0.6);
        let (y, face) = sheet(&chart, &rect((0.25, 0.75), (0.25, 0.75)));
        let mut x = Body::<f64>::new();
        let seed = x.mvfs(p, geom_brep::FaceSense::ALONG).unwrap();
        let edge = x
            .mev_line(
                crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                q,
                tol,
            )
            .unwrap()
            .edge;
        (y, face, x, edge)
    }

    /// **A meeting is placed on its own sheet** (`spline_chart_placement`
    /// in [`super::spline_interior`]): a chart whose third segment, the
    /// plane `y = d` with `d` half the band's zero, passes within the band
    /// of the line's crossing of its first, the plane `z = 0`, outside the
    /// face. The face lies on the third segment alone, which the line
    /// crosses at a shallow slope `s`, `10·escalate` further on. Read in
    /// space, the first meeting would be in the face through the third
    /// segment's foot; read at its own chart point it is out, and the
    /// pierce is the second.
    #[test]
    fn a_meeting_is_placed_on_the_sheet_it_was_found_on() {
        use crate::spline_region::rows::{rect, ruled, sheet};
        let tol = Tol::witness();
        let b = band();
        let d = 0.5 * b.zero();
        let chart = ruled(&[(-1.0, 0.0), (1.0, 0.0), (d, -1.0), (d, 1.0)]);
        let (mut y, face) = sheet(&chart, &rect((0.1, 0.9), (0.7, 0.95)));
        let s = d / (10.0 * b.escalate());
        let dir = Vec3::new(0.0, s, 1.0).normalize();
        let mut x = Body::<f64>::new();
        let seed = x
            .mvfs(Point3::origin() - dir * 0.5, geom_brep::FaceSense::ALONG)
            .unwrap();
        let edge = x
            .mev_line(
                crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::origin() + dir * 0.5,
                tol,
            )
            .unwrap()
            .edge;
        let mut acc = ContactAcc::default();
        match arm(&x, edge, &mut y, face, &mut acc) {
            Ok(CurvedEvent::Pierce {
                p,
                at: super::StandsOn::In(super::MintedBy::Crossing),
                ..
            }) => assert!(
                (p.y - d).abs() <= b.zero() && p.z > 5.0 * b.escalate(),
                "the pierce is the third segment's, not the first's: {p:?}"
            ),
            other => panic!("the line pierces the face at its second meeting: {other:?}"),
        }
    }

    /// **A line through a spline face's interior pierces it there**, at the
    /// meeting the interior arm found, placed in by the trim; one through
    /// the chart past the trim is no event of the face, its ends off the
    /// carrier recording nothing.
    #[test]
    fn a_line_pierces_a_spline_face_inside_its_trim_and_passes_it_outside() {
        let up = |x: f64, y: f64| (Point3::new(x, y, -1.0), Point3::new(x, y, 1.0));
        let (p, q) = up(0.5, 0.5);
        let (mut y, face, x, ek) = twisted_and_a_line(p, q);
        let mut acc = ContactAcc::default();
        match arm(&x, ek, &mut y, face, &mut acc) {
            Ok(CurvedEvent::Pierce {
                p,
                at: super::StandsOn::In(super::MintedBy::Crossing),
                ..
            }) => assert!(
                (p - Point3::new(0.5, 0.5, 0.15)).norm() < 1e-9,
                "at the sheet's point over (½, ½): {p:?}"
            ),
            other => panic!("the line pierces the face inside its trim: {other:?}"),
        }
        let (p, q) = up(0.9, 0.4);
        let (mut y, face, x, ek) = twisted_and_a_line(p, q);
        let mut acc = ContactAcc::default();
        match arm(&x, ek, &mut y, face, &mut acc) {
            Ok(CurvedEvent::None) => {}
            other => panic!("a meeting past the trim is no event of the face: {other:?}"),
        }
        assert!(
            acc.records.vv().next().is_none()
                && acc.records.on(crate::boolean::Operand::A).next().is_none(),
            "nothing recorded"
        );
    }

    /// **A pierce at a spline face's meeting carries the chart point it
    /// was found at** (`CurvedEvent::Pierce { chart }`): the line up
    /// through `(½, ½)` meets the twisted sheet at `S(½, ½)`, and the
    /// recorded chart point is that one, `S` there within the band of the
    /// pierce point. The pierce pass reads the face's normal there.
    #[test]
    fn a_pierce_at_a_spline_meeting_carries_its_chart_point() {
        let (p, q) = (Point3::new(0.5, 0.5, -1.0), Point3::new(0.5, 0.5, 1.0));
        let (mut y, face, x, ek) = twisted_and_a_line(p, q);
        let chart = crate::spline_region::rows::twisted(0.6);
        let mut acc = ContactAcc::default();
        match arm(&x, ek, &mut y, face, &mut acc) {
            Ok(CurvedEvent::Pierce {
                p,
                at: super::StandsOn::In(super::MintedBy::Crossing),
                chart: Some(uv),
                ..
            }) => {
                let on = (chart.eval(uv.0, uv.1) - p).norm();
                assert!(
                    on <= band().zero() && (uv.0 - 0.5).abs() < 1e-9 && (uv.1 - 0.5).abs() < 1e-9,
                    "the chart point {uv:?} is the meeting's, S there {on:e} from the pierce"
                );
            }
            other => panic!("the pierce carries its meeting's chart point: {other:?}"),
        }
    }

    /// **A vertex placed inside a spline face records the chart point its
    /// placement was decided at** (`ContactAcc::charts`): the line's upper
    /// end is `S(½, ½)` on the twisted sheet, which the end placement reads
    /// `In` at an in-trim foot, and that foot is recorded for the end and
    /// the face, `S` there within the band of the end.
    #[test]
    fn a_vertex_placed_in_a_spline_face_records_its_chart_point() {
        let chart = crate::spline_region::rows::twisted(0.6);
        let end = chart.eval(0.5, 0.5);
        let (mut y, face, x, ek) = twisted_and_a_line(Point3::new(0.5, 0.5, -1.0), end);
        let mut acc = ContactAcc::default();
        let got = arm(&x, ek, &mut y, face, &mut acc);
        assert!(matches!(got, Ok(CurvedEvent::Recorded)), "{got:?}");
        let w = x
            .vertices()
            .find(|(_, v)| x.get_point(v.point).unwrap().equals_exactly(end))
            .map(|(k, _)| k)
            .expect("the line's upper end");
        let uv = *acc
            .charts
            .get(&(Operand::A, w, face))
            .expect("the end's chart point is recorded");
        let on = (chart.eval(uv.0, uv.1) - end).norm();
        assert!(
            on <= band().zero() && (uv.0 - 0.5).abs() < 1e-6 && (uv.1 - 0.5).abs() < 1e-6,
            "the recorded chart point {uv:?} is the end's foot, S there {on:e} from it"
        );
    }

    /// **A vertex the endpoint treatment places inside a spline face
    /// records its chart point** ([`vertex_on_curved_face`], the declared
    /// cosurface rung's door): `S(½, ½)` on the twisted sheet is placed
    /// `In`, and the in-trim foot it was decided at is recorded for the
    /// vertex and the face, `S` there within the band of the vertex.
    #[test]
    fn the_endpoint_treatment_records_a_spline_faces_chart_point() {
        let chart = crate::spline_region::rows::twisted(0.6);
        let at = chart.eval(0.5, 0.5);
        let (mut y, face, x, _) = twisted_and_a_line(at, Point3::new(0.5, 0.5, 1.0));
        let w = x
            .vertices()
            .find(|(_, v)| x.get_point(v.point).unwrap().equals_exactly(at))
            .map(|(k, _)| k)
            .unwrap();
        let mut acc = ContactAcc::default();
        let placed = super::vertex_on_curved_face(
            Operand::A,
            &mut y,
            w,
            at,
            face,
            geom_core::MarginDiag::value(0.0),
            &mut acc,
            band(),
            Tol::witness(),
        );
        assert!(
            matches!(placed, Ok(super::Placement::Recorded)),
            "{placed:?}"
        );
        let uv = *acc
            .charts
            .get(&(Operand::A, w, face))
            .expect("the vertex's chart point is recorded");
        let on = (chart.eval(uv.0, uv.1) - at).norm();
        assert!(
            on <= band().zero() && (uv.0 - 0.5).abs() < 1e-6 && (uv.1 - 0.5).abs() < 1e-6,
            "the recorded chart point {uv:?} is the vertex's foot, S there {on:e} from it"
        );
    }

    /// **review r2 (PR 5826): a meeting outside the trim does not hide one
    /// inside it after it.** The diagonal line meets the twisted sheet at
    /// `S(0.9, 0.9)`, past the trim, then at `S(½, ½)`, inside it.
    #[test]
    fn review_r2_a_meeting_past_the_trim_then_one_inside_it_pierces_at_the_second() {
        let at = |s: f64| {
            let x = 0.9 - 0.4 * s;
            Point3::new(x, x, 0.486 - 0.336 * s)
        };
        let (mut y, face, x, ek) = twisted_and_a_line(at(-0.2), at(1.5));
        let mut acc = ContactAcc::default();
        match arm(&x, ek, &mut y, face, &mut acc) {
            Ok(CurvedEvent::Pierce {
                p,
                at: super::StandsOn::In(super::MintedBy::Crossing),
                ..
            }) => assert!(
                (p - Point3::new(0.5, 0.5, 0.15)).norm() < 1e-9,
                "at the sheet's point over (½, ½): {p:?}"
            ),
            other => panic!("the line pierces the face inside its trim: {other:?}"),
        }
    }

    /// The twisted sheet over `[¼, ¾]²`, and a body holding one quadratic
    /// NURBS edge from `p` to `q`, its middle control point `bow` off the
    /// chord's middle along `+x`, stated in the plane through the chord
    /// and `x̂`, its chord along `+z`.
    fn twisted_and_a_spline(
        p: Point3<f64>,
        q: Point3<f64>,
        bow: f64,
    ) -> (Body<f64>, FaceKey, Body<f64>, EdgeKey) {
        use crate::spline_region::rows::{rect, sheet, twisted};
        let tol = Tol::witness();
        let (y, face) = sheet(&twisted(0.6), &rect((0.25, 0.75), (0.25, 0.75)));
        let mut x = Body::<f64>::new();
        let seed = x.mvfs(p, geom_brep::FaceSense::ALONG).unwrap();
        let x_hat = Vec3::unit_x();
        let key = x
            .set_face_surface(
                seed.face,
                crate::construction::FaceSurface::New {
                    surface: Surface::Plane {
                        frame: geom::Frame::new(p, (q - p).cross(x_hat).normalize(), x_hat),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        let kv = || {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
        };
        let mid = p.lerp(q, 0.5) + x_hat * bow;
        let carrier = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(kv(), vec![p, mid, q], vec![1.0; 3]).unwrap(),
        ));
        // The plane's chart is `p + u·x̂ + v·(n × x̂)`, `n × x̂ = −ẑ` here.
        let half = 0.5 * (q - p).norm();
        let image = geom_brep::Pcurve::General(std::sync::Arc::new(
            geom::NurbsCurve2::new(
                kv(),
                vec![
                    geom_core::Point2::new(0.0, 0.0),
                    geom_core::Point2::new(bow, -half),
                    geom_core::Point2::new(0.0, -2.0 * half),
                ],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::chart_image(key, image),
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: 0.0,
            param_end: 1.0,
        };
        let edge = x
            .mev(
                crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                q,
                spec,
                tol,
            )
            .unwrap()
            .edge;
        (y, face, x, edge)
    }

    /// **A NURBS edge through a spline face's interior pierces it there**,
    /// at the meeting the spline span arm found, placed in by the trim at
    /// its chart point; one through the chart past the trim is no event of
    /// the face.
    #[test]
    fn a_nurbs_edge_pierces_a_spline_face_inside_its_trim_and_passes_it_outside() {
        let up = |x: f64, y: f64| (Point3::new(x, y, -1.0), Point3::new(x, y, 1.0));
        let (p, q) = up(0.5, 0.5);
        let (mut y, face, x, ek) = twisted_and_a_spline(p, q, 0.1);
        let mut acc = ContactAcc::default();
        match arm(&x, ek, &mut y, face, &mut acc) {
            Ok(CurvedEvent::Pierce {
                p,
                at: super::StandsOn::In(super::MintedBy::Crossing),
                ..
            }) => assert!(
                (p.z - 0.6 * p.x * p.y).abs() < 1e-9 && p.x > 0.5 && p.x < 0.55,
                "on the sheet, on the bowed edge: {p:?}"
            ),
            other => panic!("the NURBS edge pierces the face inside its trim: {other:?}"),
        }
        let (p, q) = up(0.9, 0.4);
        let (mut y, face, x, ek) = twisted_and_a_spline(p, q, 0.05);
        let mut acc = ContactAcc::default();
        match arm(&x, ek, &mut y, face, &mut acc) {
            Ok(CurvedEvent::None) => {}
            other => panic!("a meeting past the trim is no event of the face: {other:?}"),
        }
        assert!(
            acc.records.vv().next().is_none()
                && acc.records.on(crate::boolean::Operand::A).next().is_none(),
            "nothing recorded"
        );
    }

    /// **A point split out of a thin ellipse lands where it was read, or
    /// refuses.** The boundary placement splits the face's edge at a
    /// point the pre-pass put on it ([`super::split_other_at_point`]),
    /// whose parameter is the carrier's `param_near`: on an ellipse the
    /// eccentric anomaly of the point's unit-coordinate image, which for
    /// a point `ε` off the carrier lands up to `(1 + a/b)·ε` from it. The
    /// split's children certify against the point itself, so a parameter
    /// read that far off cannot mint a child whose end is not the
    /// point's: each split here either holds, the new vertex at the
    /// point and both children reaching it, or refuses typed.
    #[test]
    fn a_split_of_a_thin_ellipse_lands_where_it_was_read_or_refuses() {
        let tol = Tol::witness();
        let z = band().zero();
        for phi in [1.56, 1.569_796] {
            let (y, _, _) = crate::test_support_fixtures::oblique_rim_wall(phi);
            let ek = y.edges().map(|(k, _)| k).next().expect("the rim");
            let Some(CurveGeom::Certified(curve)) = y.get_curve_geom(y.get_edge(ek).unwrap().curve)
            else {
                panic!("a certified rim")
            };
            let carrier = curve.carrier().clone();
            let Curve3::Ellipse(the_ellipse @ geom::Ellipse { .. }) = carrier else {
                panic!("an ellipse")
            };
            let frame = the_ellipse.frame();
            let axis = frame.axis();
            for t in [0.4, 1.3, 2.9] {
                let (p, d) = carrier.ders1(t);
                let p = p + axis.cross(d).normalize() * (0.5 * z);
                let mut y = y.clone();
                let mut acc = ContactAcc::default();
                // The splitting operand: a block whose corner stands at
                // the point.
                let x = crate::test_support_fixtures::brick::<f64>(
                    (p.x, p.x + 1.0),
                    (p.y, p.y + 1.0),
                    (p.z, p.z + 1.0),
                    tol,
                );
                let corner = x
                    .vertices()
                    .map(|(v, _)| v)
                    .find(|&v| {
                        x.resolve_vertex_point(v, crate::live::Proven)
                            .equals_exactly(p)
                    })
                    .expect("the block's corner at the point");
                match super::split_other_at_point(
                    &mut y,
                    Operand::B,
                    ek,
                    (p, None, None),
                    crate::boolean::Cell::Vertex(corner),
                    band(),
                    tol,
                    &mut acc,
                ) {
                    Ok(w) => {
                        let at = y.resolve_vertex_point(w, crate::live::Proven);
                        assert!(
                            at.equals_exactly(p),
                            "{phi} at {t}: the vertex is the point"
                        );
                        for e in y.edges_of_vertex(w).unwrap() {
                            let e = y.get_edge(e).unwrap();
                            let Some(CurveGeom::Certified(c)) = y.get_curve_geom(e.curve) else {
                                panic!("a certified child")
                            };
                            let (c0, c1) = c.params();
                            let reach = (c.carrier().eval(c0) - p)
                                .norm()
                                .min((c.carrier().eval(c1) - p).norm());
                            assert!(reach <= band().escalate(), "{phi} at {t}: {reach:e}");
                        }
                    }
                    Err(BooleanError::CrossingInsertion { .. }) => {}
                    Err(other) => panic!("{phi} at {t}: {other:?}"),
                }
            }
        }
    }

    /// **[`twin_edge`] finds an edge of the body, and nothing else**: a
    /// prism's bottom edge read against its top face is the edge; the
    /// bottom face's diagonal joins two of its vertices and is no edge;
    /// and the rest of a sheet's rim circle shares the rim's two ends and
    /// no run.
    #[test]
    fn twin_edge_finds_the_edge_and_no_other_span() {
        let tol = Tol::witness();
        let p = prism::<f64>(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 1.0, tol);
        let pt = |k| p.body.resolve_vertex_point(k, crate::live::Proven);
        let line =
            |a: Point3<f64>, b: Point3<f64>| Curve3::line(a, geom_core::UnitVec3::along(b - a));
        let (a, b, c) = (pt(p.bottom[0]), pt(p.bottom[1]), pt(p.bottom[2]));
        let ends = |q, r| [(p.bottom[0], q), (p.bottom[0], r)];
        let edge = line(a, b);
        let span = Span::new(&edge, (0.0, (b - a).norm()));
        assert!(
            twin_edge(
                &p.body,
                (Operand::A, p.top_face, EdgeKey::default()),
                &span,
                ends(a, b),
                band()
            )
            .unwrap(),
            "the bottom edge"
        );
        let diagonal = line(a, c);
        let span = Span::new(&diagonal, (0.0, (c - a).norm()));
        assert!(
            !twin_edge(
                &p.body,
                (Operand::A, p.top_face, EdgeKey::default()),
                &span,
                ends(a, c),
                band()
            )
            .unwrap(),
            "the diagonal"
        );
        let (y, face) = spline_sheet((0.2, 1.4));
        let rim = rim(&y, 0.0);
        let Some(CurveGeom::Certified(curve)) = y.get_curve_geom(y.get_edge(rim).unwrap().curve)
        else {
            panic!("a certified rim")
        };
        let (t0, t1) = curve.params();
        let rest = Span::new(curve.carrier(), (t1, t0 + core::f64::consts::TAU));
        let (q, r) = (curve.carrier().eval(t1), curve.carrier().eval(t0));
        let ends = [(p.bottom[0], q), (p.bottom[0], r)];
        assert!(
            !twin_edge(
                &y,
                (Operand::A, face, EdgeKey::default()),
                &rest,
                ends,
                band()
            )
            .unwrap(),
            "the rest of the rim's circle"
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod line_root_lane_tests {
    //! Each arm of the line × quadric door escalates as its own
    //! decision (`cross`'s refusal through [`super::crossing_mapped`]).

    use super::{BooleanDecision, BooleanError, crossing_mapped};
    use geom_brep::curve_face::line_quadric::fixtures::{
        THIN_TUBE, oblique_through_the_tube, torus_about_y,
    };
    use geom_core::{Band, Point3, Tol, Vec3};

    /// The decision `line`'s run `span` against `surface` escalates as.
    fn escalated_as(
        line: geom::Line<f64>,
        span: (f64, f64),
        surface: &geom::Surface<f64>,
        band: Band,
    ) -> BooleanDecision {
        let got = crossing_mapped(&geom::Curve3::Line(line), span, surface, band);
        let Err(BooleanError::Escalated(asked)) = got else {
            panic!("the lane escalates: {got:?}");
        };
        asked.decision()
    }

    /// A margin in the band's gap, between its zero and its escalation.
    fn in_the_gap(band: Band) -> f64 {
        (band.zero() + band.escalate()) / 2.0
    }

    /// **The torus arm**: the door's thin-tube pose ([`THIN_TUBE`]),
    /// whose quartic count is in band at `ε = 10⁻⁶`.
    #[test]
    fn the_torus_root_lane_escalates_as_its_own_decision() {
        let (rr, rm) = THIN_TUBE;
        let band = Band::new(1e-6, 1e-5).expect("the band");
        assert_eq!(
            escalated_as(
                oblique_through_the_tube(rr, rm),
                (-1.0, 1.0),
                &torus_about_y(rr, rm, geom_core::Tol::witness()),
                band
            ),
            BooleanDecision::TorusRoots
        );
    }

    /// **The sphere arm**: a line passing the unit sphere's centre at
    /// the distance that puts the discriminant's depth `(r² − d²)/2r` in
    /// the band's gap.
    #[test]
    fn the_sphere_root_lane_escalates_as_its_own_decision() {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let d = (1.0 - 2.0 * in_the_gap(band)).sqrt();
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let line = geom::Line {
            origin: Point3::new(d, -2.0, 0.0),
            dir: geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
        };
        assert_eq!(
            escalated_as(line, (0.0, 4.0), &sphere, band),
            BooleanDecision::SphereRoots
        );
    }

    /// **The spheroid arm**: a line parallel to the axis, off the wall by a
    /// distance in the gap.
    #[test]
    fn the_spheroid_root_lane_escalates_as_its_own_decision() {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let spheroid = geom::Surface::Spheroid {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radii: geom::SpheroidRadii::fixture(1.0, 1.5, Tol::witness()),
        };
        let line = geom::Line {
            origin: Point3::new(1.0 + in_the_gap(band), 0.0, -2.0),
            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        };
        assert_eq!(
            escalated_as(line, (0.0, 4.0), &spheroid, band),
            BooleanDecision::SpheroidRoots
        );
    }

    /// **The cone arm**: a segment passing the apex at a distance in the
    /// band's gap, where the apex rung escalates.
    #[test]
    fn the_cone_root_lane_escalates_as_its_own_decision() {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        let line = geom::Line {
            origin: Point3::new(in_the_gap(band), -1.0, 0.0),
            dir: geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
        };
        assert_eq!(
            escalated_as(line, (0.0, 2.0), &cone, band),
            BooleanDecision::ConeRoots
        );
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod conic_root_lane_tests {
    //! Each surface arm of the conic × quadric door escalates as its own
    //! decision (`cross`'s refusal through [`super::crossing_mapped`]): a circle
    //! coaxial with the surface, whose residual is a constant the band
    //! reads in its gap at its extremes (`geom_brep::EdgeFacePose::Extreme`).

    use super::{BooleanDecision, BooleanError, crossing_mapped};
    use geom_core::{Band, Point3, Tol, Vec3};

    /// The decision the circle of `radius` about the `z` axis at height
    /// `z` escalates as against `surface`, and the row it escalated on.
    fn escalated_as(
        radius: f64,
        z: f64,
        surface: &geom::Surface<f64>,
    ) -> (BooleanDecision, geom_core::Predicate) {
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("{e:?}"));
        let circle = geom::Curve3::circle(
            Point3::new(0.0, 0.0, z),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(radius),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let got = crossing_mapped(&circle, (0.0, 1.0), surface, band);
        let Err(BooleanError::Escalated(asked)) = got else {
            panic!("the lane escalates: {got:?}");
        };
        (asked.decision(), asked.predicate)
    }

    /// A residual in the witness band's gap, between its zero and its
    /// escalation.
    fn in_the_gap() -> f64 {
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("{e:?}"));
        (band.zero() + band.escalate()) / 2.0
    }

    /// **The sphere arm**: a circle on the unit sphere's equator plane
    /// whose residual `(ρ² − 1)/2` is in the gap.
    #[test]
    fn the_sphere_arc_lane_escalates_as_its_own_decision() {
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let rho = (1.0 + 2.0 * in_the_gap()).sqrt();
        assert_eq!(
            escalated_as(rho, 0.0, &sphere),
            (
                BooleanDecision::ArcSphereRoots,
                geom_brep::EdgeFacePose::Constant.erased()
            )
        );
    }

    /// **The cylinder arm**: the same circle about the unit wall's axis.
    #[test]
    fn the_cylinder_arc_lane_escalates_as_its_own_decision() {
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let rho = (1.0 + 2.0 * in_the_gap()).sqrt();
        assert_eq!(
            escalated_as(rho, 0.0, &wall),
            (
                BooleanDecision::ArcCylinderRoots,
                geom_brep::EdgeFacePose::Constant.erased()
            )
        );
    }

    /// **The elliptic wall is the cylinder arm's too**: a circle about its
    /// axis, off the ends of its longer semi-axis by a distance in the gap.
    ///
    /// Mutant: the wall left to the last arm, which names a cone.
    #[test]
    fn the_elliptic_wall_arc_lane_escalates_as_the_cylinders() {
        let tol = geom_core::Tol::witness();
        let wall = geom::Surface::EllipticCylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            section: geom::SectionAxes::fixture(1.0, 0.5, tol),
        };
        assert_eq!(
            escalated_as(1.0 + in_the_gap(), 0.0, &wall),
            (
                BooleanDecision::ArcCylinderRoots,
                geom_brep::EdgeFacePose::Clearance.erased()
            )
        );
    }

    /// **The cone arm**: a circle about the axis of the right cone whose
    /// apex is a unit below it, off the cone's rim there by a constant
    /// `F = (ρ² − 1)/2R` (`R = √(ρ² + 1)`) in the gap.
    #[test]
    fn the_cone_arc_lane_escalates_as_its_own_decision() {
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, -1.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        let rho = 1.0 + core::f64::consts::SQRT_2 * in_the_gap();
        assert_eq!(
            escalated_as(rho, 0.0, &cone),
            (
                BooleanDecision::ArcConeRoots,
                geom_brep::EdgeFacePose::Constant.erased()
            )
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod review_5993_rows {
    //! Review rows (PR 5993, R2): the line × torus door on the span path,
    //! at the near-perpendicular pose `r1_probes` pins
    //! (`r1_the_near_perpendicular_ray_keeps_its_roots`), whose exact
    //! Sturm count is 2 and whose roots are certified at ε = 1e-12.
    use super::*;

    fn torus() -> geom::Surface<f64> {
        geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 1.0, 0.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(1.0, 0.9, geom_core::Tol::witness()),
        }
    }

    #[test]
    fn review_5993_a_near_perpendicular_line_through_a_torus_is_no_kernel_fault() {
        let o = Point3::new(
            0.616_510_985_187_377_8,
            -0.432_236_860_832_721_6,
            -1.766_591_924_017_196_6,
        );
        let d = geom_core::Vec3::new(
            -0.779_335_113_179_378_4,
            3.340_316_168_992_811e-5,
            -0.626_607_357_321_883_2,
        );
        for eps in [1e-12, 1e-9, 1e-6] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let got = super::crossing_mapped(
                &geom::Curve3::Line(geom::Line {
                    origin: o,
                    dir: geom::stated_direction(d),
                }),
                (-2.0, 0.0),
                &torus(),
                band,
            );
            println!("eps {eps:e}: {got:?}");
            assert!(
                !matches!(got, Err(BooleanError::ClassificationInvariant { .. })),
                "a legal line with two certified-able roots ends as a kernel defect at ε {eps:e}: {got:?}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod vertex_refusal_tests {
    use super::*;
    use crate::star::StarFault;
    use crate::vertex_section::VertexRefusal;

    /// **A corner refusal keeps its kind through the Boolean**: a star
    /// fault the section reading raises at a vertex near a cone's axis is
    /// the Boolean's own [`BooleanError::VertexNearConeAxis`], naming the
    /// operand and the face, never a broken invariant (the split's half is
    /// `splitting::neighborhood::star_refusal_rows::a_star_fault_in_the_section_reading_is_the_splits_own`).
    #[test]
    fn a_star_fault_in_the_section_reading_is_the_booleans_own() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let face = FaceKey::default();
        let got = vertex_refusal(
            VertexRefusal::Star(StarFault::NearAxis(face)),
            (Operand::B, VertexKey::default()),
            &|_| DeclarationRead::Moot,
            band,
        );
        assert!(
            matches!(
                got,
                BooleanError::VertexNearConeAxis { operand: Operand::B, face: f, .. } if f == face
            ),
            "{got:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod junction_end_rows {
    //! [`junction_end_window`] and [`junction_end_held`] on two junctions:
    //! the elbow's (a pipe `x² + y² = 1` to `z = 2`, the bend about the
    //! line `x = 3, z = 2` with `R = 3`, `r = 1`), whose rulings leave the
    //! rim square to it, and an ice-cream cone's (a unit sphere below its
    //! latitude `z = ½`, the cone tangent to it there above), where a small
    //! circle of the sphere can leave the rim at any angle `β`.
    use super::super::CoverSide;
    use super::*;
    use geom_brep::curve_pair::SpanEnd;
    use geom_core::Tol;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn rim(center: Point3<f64>, radius: f64) -> crate::rim_wedge::Rim<f64> {
        crate::rim_wedge::Rim::of_circle(&geom::Circle::new(
            geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                center,
                geom_core::UnitVec3::exact_z(),
                Vec3::new(1.0, 0.0, 0.0),
            )),
            geom_core::Size::fixture(radius),
        ))
    }

    /// The pipe's ruling `x = 1` up to the rim, against the bend, its face
    /// the pipe (outward normal `+x`), whose riding half-edge runs the rim
    /// with `rides`.
    fn elbow(rides: Sign) -> Result<Option<EndWindow<f64>>, JunctionEndUnsettled> {
        let ruling = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let bend = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(3.0, 0.0, 2.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        };
        junction_end_window(
            &JunctionEnd {
                carrier: &ruling,
                span: (0.0, 2.0),
                end: SpanEnd::Stop,
                p: Point3::new(1.0, 0.0, 2.0),
                surface: &bend,
                rim: rim(Point3::new(0.0, 0.0, 2.0), 1.0),
                normal: Vec3::new(1.0, 0.0, 0.0),
                rides,
            },
            band(),
        )
    }

    use geom_brep::curve_face::end_root::EndWindow;

    /// The small circle of the unit sphere through the rim point
    /// `(ρ, 0, h)` on the latitude `z = h` (`ρ = √(1 − h²)`), leaving it at
    /// `beta` from the rim's tangent toward the sphere's side below the
    /// latitude, against the cone tangent to the sphere along it (apex on
    /// the axis at `1/h`, opening down), over `span` of its angle from the
    /// rim point, read past its `end`. The edge's face is the sphere, whose
    /// riding half-edge runs the rim backward. Returns the window alone,
    /// then the junction's reading.
    #[allow(clippy::type_complexity)]
    fn ice_cream_past(
        h: f64,
        beta: f64,
        (span, end): ((f64, f64), SpanEnd),
        b: Band,
    ) -> (
        Result<EndWindow<f64>, geom_brep::curve_face::end_root::EndRootRefusal>,
        Result<Option<EndWindow<f64>>, JunctionEndUnsettled>,
    ) {
        let rho = (1.0 - h * h).sqrt();
        let p = Point3::new(rho, 0.0, h);
        let n = Vec3::new(rho, 0.0, h);
        let conormal = Vec3::new(h, 0.0, -rho);
        let d = Vec3::new(0.0, 1.0, 0.0) * beta.cos() + conormal * beta.sin();
        let m = d.cross(n).normalize();
        let center = Point3::new(0.0, 0.0, 0.0) + m * m.dot(p - Point3::new(0.0, 0.0, 0.0));
        let radius = (p - center).norm();
        let u = (p - center) / radius;
        let normal = if m.cross(u).dot(d) > 0.0 { m } else { -m };
        let circle = geom::Curve3::circle(center, normal, geom_core::Size::fixture(radius), u);
        let apex = 1.0 / h;
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, apex),
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture(rho / (apex - h)),
        ));
        let window = geom_brep::curve_face::end_root::end_window(&circle, span, end, &cone, b);
        let read = junction_end_window(
            &JunctionEnd {
                carrier: &circle,
                span,
                end,
                p,
                surface: &cone,
                rim: rim(Point3::new(0.0, 0.0, h), rho),
                normal: n,
                rides: Sign::Negative,
            },
            b,
        );
        (window, read)
    }

    /// [`ice_cream_past`] the start of a quarter of a radian.
    #[allow(clippy::type_complexity)]
    fn ice_cream_at(
        h: f64,
        beta: f64,
        b: Band,
    ) -> (
        Result<EndWindow<f64>, geom_brep::curve_face::end_root::EndRootRefusal>,
        Result<Option<EndWindow<f64>>, JunctionEndUnsettled>,
    ) {
        ice_cream_past(h, beta, ((0.0, 0.25), SpanEnd::Start), b)
    }

    /// [`ice_cream_at`]'s junction reading at the latitude `½`.
    fn ice_cream(beta: f64) -> Result<Option<EndWindow<f64>>, JunctionEndUnsettled> {
        ice_cream_at(0.5, beta, band()).1
    }

    /// **The side refuses where the window holds**, on real rim data: a
    /// small circle of the sphere leaving the cone–sphere rim near the
    /// sphere's equator (`h = 0.02`) at `β = 5e-3`. The window past its end
    /// is certified, but the side margin charges the edge's and the rim's
    /// full bends (`κ_e + 1/R ≈ 2`) over the spread, more than the
    /// departure gains: a refusal (`Window`), loud and conservative, where
    /// the true offset across the rim is set by their geodesic curvatures
    /// (filed: `the-junction-side-margin-charges-full-bends-and-refuses-a-held-side`).
    /// The pose is measured at `ε = 1e-9`, so the row reads that band.
    #[test]
    fn a_small_circle_near_the_equator_refuses_on_its_side_where_the_window_holds() {
        let b = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        if b.escalate() != 1e-8 {
            test_utils::vacuity::stood_down(
                "K ≠ 10",
                "the side gate is not driven on the cone–sphere rim: the pose is placed for K = 10",
            );
            return;
        }
        let (window, read) = ice_cream_at(0.02, 5e-3, b);
        assert!(window.is_ok(), "the window holds: {window:?}");
        assert!(
            matches!(
                read,
                Err(JunctionEndUnsettled::Gap(
                    super::super::JunctionEndGap::Window
                ))
            ),
            "the side refuses: {read:?}"
        );
    }

    /// **A closed edge that is the junction's own rim lies on the other
    /// face at each of its ends**: a drum's top rim, a junction with a
    /// ball about the rim's centre glued all round it, asked past its first
    /// vertex and past its last, which are one. No window at either, and no
    /// refusal, at `f64` and at `Interval`, by the same readings. Red where
    /// which end the junction is at is read off the two ends' distances from
    /// it: over an enclosure both hold zero. A closed edge that runs through
    /// the rim instead refuses as one ([`JunctionEndGap::Closed`]).
    ///
    /// [`JunctionEndGap::Closed`]: super::super::JunctionEndGap::Closed
    #[test]
    fn a_closed_rim_lies_on_the_other_face_at_each_of_its_ends() {
        fn asked<T: Decide + crate::props::AtRestPolicy>() -> Vec<geom_core::k_stats::Verdict> {
            let drum =
                crate::test_support_fixtures::seamed_drum::<T>(1.0, 1.0, geom_core::Tol::witness());
            let top = T::one();
            let (key, edge, circle, span) = drum
                .edges()
                .find_map(|(k, e)| {
                    let crate::null::CurveGeom::Certified(c) = drum.get_curve_geom(e.curve)? else {
                        return None;
                    };
                    let geom::Curve3::Circle(circle) = c.carrier() else {
                        return None;
                    };
                    let rim = crate::rim_wedge::Rim::of_circle(circle);
                    (rim.center().z.told_reading() == top.told_reading())
                        .then(|| (k, e.clone(), *circle, c.params()))
                })
                .expect("the drum's top rim");
            let ((u, _), (v, _)) = edge_ends(&drum, key).unwrap();
            assert_eq!(u, v, "the rim is closed");
            let wall = [edge.he_plus, edge.he_minus]
                .into_iter()
                .filter_map(|he| drum.face_of_half_edge(he))
                .find(|&f| {
                    matches!(
                        drum.proven_face(f).expect_described(),
                        geom::Surface::Cylinder { .. }
                    )
                })
                .expect("the wall");
            let rim = crate::rim_wedge::Rim::of_circle(&circle);
            let ball = geom::Surface::Sphere {
                frame: geom::Frame::new(rim.center(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(T::one(), geom_core::Tol::witness()),
            };
            let pair = (wall, wall);
            let mut declared = super::super::GluedPairs::<T>::default();
            declared.verified.junction.insert(
                pair,
                super::super::JunctionCert {
                    kinds: (geom::SurfaceKind::Cylinder, geom::SurfaceKind::Sphere),
                    rim: Some(super::super::JunctionRim {
                        on: rim,
                        alone: true,
                    }),
                    touch: crate::rim_wedge::Touch::of(
                        rim,
                        crate::rim_wedge::Stretch::Whole,
                        Sign::Positive,
                    ),
                },
            );
            let log = geom_core::k_stats::Bracket::open();
            for end in [SpanEnd::Start, SpanEnd::Stop] {
                let got = junction_window(
                    (&drum, Operand::A, key, &edge),
                    (&drum, wall),
                    &ball,
                    &geom::Curve3::Circle(circle),
                    span,
                    end,
                    &declared,
                    band(),
                );
                assert!(matches!(got, Ok(None)), "{end:?}: {got:?}");
            }
            let read = log.finish();
            // A closed edge through the rim: a circle of half its radius
            // through its vertex, leant so that it crosses it there. No turn
            // of the parts opens a window past both its ends, and the
            // refusal says so.
            let at = circle.frame().origin() + circle.frame().u_ref() * circle.radius();
            let (axis, u) = (circle.axis(), circle.frame().u_ref());
            let lean = (axis + axis.cross(u) * T::from_f64(0.5)).normalize();
            let through = geom::Curve3::circle(
                at - u * (circle.radius() * T::from_f64(0.5)),
                lean,
                geom_core::Size::fixture(circle.radius() * T::from_f64(0.5)),
                u,
            );
            let got = [SpanEnd::Start, SpanEnd::Stop]
                .into_iter()
                .try_for_each(|end| {
                    junction_window(
                        (&drum, Operand::A, key, &edge),
                        (&drum, wall),
                        &ball,
                        &through,
                        span,
                        end,
                        &declared,
                        band(),
                    )
                    .map(|_| ())
                });
            assert!(
                matches!(
                    got,
                    Err(BooleanError::JunctionEndUnread {
                        gap: super::super::JunctionEndGap::Closed,
                        ..
                    })
                ),
                "a closed edge through the rim: {got:?}"
            );
            assert!(read.escalations.is_empty(), "{:?}", read.escalations);
            read.verdicts
        }
        let value = asked::<f64>();
        assert!(!value.is_empty(), "the rim's readings are recorded");
        assert_eq!(value, asked::<geom_core::Interval>(), "the same readings");
    }

    /// **An edge that leaves a rim the two carriers meet at alone has its end on the
    /// other face read**:
    /// a drum stands on a half ball's flat side, the wall and the ball meeting at the rim
    /// they share alone, and the wall's seam runs up from it. Its foot is
    /// recorded against the ball, and its top is off the rim and no event,
    /// whichever side the cover is on, and where none is read. Red where the
    /// ends are not read.
    ///
    /// **An end is off the ball where it is off the rim, however near**: the same
    /// drum so low that the top of its seam is `3ε` from the ball, and far past
    /// the band from the rim. Red where the top is read against the ball.
    #[test]
    fn an_edge_that_leaves_a_junctions_rim_has_its_foot_recorded() {
        // The second is `√(1 + h²) − 1` off the ball.
        for high in [1.0, (6.0 * band().zero()).sqrt()] {
            a_drum_on_a_ball_has_its_foot_recorded::<f64>(high);
            a_drum_on_a_ball_has_its_foot_recorded::<geom_core::Interval>(high);
        }
    }

    /// [`an_edge_that_leaves_a_junctions_rim_has_its_foot_recorded`], of a drum
    /// `high`.
    fn a_drum_on_a_ball_has_its_foot_recorded<T: Decide + crate::props::AtRestPolicy>(high: f64) {
        let tol = geom_core::Tol::witness();
        let drum = crate::test_support_fixtures::seamed_drum::<T>(1.0, high, tol);
        let frame = || geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let (cap, sphere) = crate::test_support_fixtures::sphere_cap_framed::<T>(0.0, frame(), tol);
        let surface = cap.proven_face(sphere).expect_described().clone();
        let (key, edge) = drum
            .edges()
            .find(|(_, e)| {
                matches!(
                    drum.get_curve_geom(e.curve),
                    Some(crate::null::CurveGeom::Certified(c))
                        if matches!(c.carrier(), geom::Curve3::Line(_))
                )
            })
            .map(|(k, e)| (k, e.clone()))
            .expect("the seam");
        let wall = drum.face_of_half_edge(edge.he_plus).expect("the wall");
        let (u, v) = edge_ends(&drum, key).unwrap();
        let read = |cover| {
            let rim = crate::rim_wedge::Rim::of_circle(&geom::Circle::new(
                frame(),
                geom_core::Size::fixture(T::one()),
            ));
            let mut declared = super::super::GluedPairs::<T>::default();
            declared.verified.junction.insert(
                (wall, sphere),
                super::super::JunctionCert {
                    kinds: (geom::SurfaceKind::Cylinder, geom::SurfaceKind::Sphere),
                    rim: Some(super::super::JunctionRim {
                        on: rim,
                        alone: true,
                    }),
                    touch: crate::rim_wedge::Touch::of(
                        rim,
                        crate::rim_wedge::Stretch::Whole,
                        Sign::Positive,
                    ),
                },
            );
            declared.one_sided.insert(
                (
                    super::super::tagged(Operand::A, wall),
                    super::super::tagged(Operand::B, sphere),
                ),
                cover,
            );
            let (mut cap, mut contacts) = (cap.clone(), ContactAcc::default());
            let event = off_the_rim(
                (&drum, Operand::A, key, &edge),
                (&mut cap, sphere, &surface),
                [u, v],
                &declared,
                &mut contacts,
                (band(), tol),
                || BooleanError::TangencyUnsupported,
            );
            (event, contacts)
        };
        let sides = [Sign::Positive, Sign::Negative].map(CoverSide::Off);
        for cover in sides.into_iter().chain([CoverSide::Unread]) {
            let (event, contacts) = read(cover);
            let event = event.unwrap().expect("the two meet at the rim alone");
            assert!(
                !matches!(event, CurvedEvent::None),
                "{high}: the foot is an incidence"
            );
            assert_eq!(contacts.seen.len(), 1, "{high}: one contact, at the foot");
        }
    }

    /// **Either of an edge's two faces says that it meets the rim alone**: a
    /// brick's upright that stands on a half ball's rim, one of its faces with a
    /// rim that reads and the other's in band of the foot, either way round, and
    /// a side of the ball read of both, of one or of neither.
    /// Its foot is recorded and its top is no event. Red where the face whose
    /// rim is in band refuses the edge, and where the first face alone is asked.
    ///
    /// **An end on either's rim is on the rim**: the foot on one face's rim, and
    /// far past the band off the other's, either way round. It is recorded. Red
    /// where the first face that answers speaks for the other.
    ///
    /// Two faces on opposite sides are a broken invariant.
    #[test]
    fn a_face_whose_rim_is_in_band_leaves_the_edge_to_the_other() {
        let unit = (0.0, 1.0);
        let tol = geom_core::Tol::witness();
        let brick = crate::test_support_fixtures::brick::<f64>(unit, unit, unit, tol);
        either_face_answers(&brick, None);
    }

    /// **Over a box in which one face's rim is known to `20ε`**, a member has the
    /// foot on it, in its band or off it: the edge is left to its crossing
    /// reading, whatever the other face says, and what is open stays on the
    /// record, for a smaller box to decide. So it is beside a rim in band of the
    /// foot, which a walk over enclosures leaves more of open than its place in
    /// band. What the two faces decide is as at a point.
    #[test]
    fn a_rim_left_open_over_a_box_leaves_the_edge_to_its_crossing_reading() {
        let unit = (0.0, 1.0);
        let tol = geom_core::Tol::witness();
        let brick =
            crate::test_support_fixtures::brick::<geom_core::Interval>(unit, unit, unit, tol);
        let known = geom_core::Interval::from_bounds(0.0, 20.0 * band().zero());
        either_face_answers(&brick, Some(known));
    }

    /// **A spline edge is read against the rim as a line is**: the same
    /// upright, its carrier a spline of degree 1.
    #[test]
    fn a_spline_edge_is_read_off_the_rim() {
        let unit = (0.0, 1.0);
        let tol = geom_core::Tol::witness();
        let mut brick = crate::test_support_fixtures::brick::<f64>(unit, unit, unit, tol);
        let (key, _) = upright(&brick);
        let ((_, p), (_, q)) = edge_ends(&brick, key).unwrap();
        let sides = crate::readback::edge_sides(&brick, key).unwrap();
        let (s1, s2) = sides.surfaces();
        let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let net = geom::NurbsCurve3::new(knots, vec![p, q], vec![1.0; 2]).unwrap();
        let spec = geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(p.lerp(q, 0.5)),
            },
            carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(std::sync::Arc::new(net))),
            param_start: 0.0,
            param_end: 1.0,
        };
        brick
            .set_edge_curve(key, spec, tol)
            .expect("the spline attaches");
        either_face_answers(&brick, None);
    }

    /// The brick's upright edge at `(1, 0)`, whose foot is on the unit circle.
    fn upright<T: Decide + crate::props::AtRestPolicy>(
        brick: &Body<T>,
    ) -> (EdgeKey, crate::entity::Edge) {
        let near = |a: Point3<T>, b: [f64; 3]| {
            let off = Margin::norm3(a - Point3::new(b[0], b[1], b[2]).map(T::from_f64));
            let row = geom_core::test_support::StandIn::Reading;
            matches!(geom_core::k_stats::decide(row, off, band()), Ok(Sign::Zero))
        };
        let (foot, top) = ([1.0, 0.0, 0.0], [1.0, 0.0, 1.0]);
        let at_the_foot = |&(k, _): &(EdgeKey, &crate::entity::Edge)| {
            let ((_, p), (_, q)) = edge_ends(brick, k).unwrap();
            (near(p, foot) && near(q, top)) || (near(q, foot) && near(p, top))
        };
        let found = brick.edges().find(at_the_foot);
        found.map(|(k, e)| (k, e.clone())).expect("the upright")
    }

    /// [`a_face_whose_rim_is_in_band_leaves_the_edge_to_the_other`], of
    /// `brick`'s upright, `known` the box over which a rim is known to `20ε`.
    fn either_face_answers<T: Decide + crate::props::AtRestPolicy>(
        brick: &Body<T>,
        known: Option<T>,
    ) {
        let tol = geom_core::Tol::witness();
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let (cap, sphere) = crate::test_support_fixtures::sphere_cap_framed::<T>(0.0, frame, tol);
        let surface = cap.proven_face(sphere).expect_described().clone();
        let (key, edge) = upright(brick);
        let faces = [edge.he_plus, edge.he_minus].map(|he| brick.face_of_half_edge(he).unwrap());
        let (u, v) = edge_ends(brick, key).unwrap();
        // Each face's side of the ball, and how far its rim is raised off the foot.
        let read = |covers: [(CoverSide, T); 2]| {
            let mut declared = super::super::GluedPairs::<T>::default();
            for (face, (cover, raised)) in faces.into_iter().zip(covers) {
                let center = Point3::new(T::zero(), T::zero(), raised);
                let rim = crate::rim_wedge::Rim::of_circle(&geom::Circle::new(
                    geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
                    geom_core::Size::fixture(T::one()),
                ));
                let cert = super::super::JunctionCert {
                    kinds: (geom::SurfaceKind::Cylinder, geom::SurfaceKind::Sphere),
                    rim: Some(super::super::JunctionRim {
                        on: rim,
                        alone: true,
                    }),
                    touch: crate::rim_wedge::Touch::default(),
                };
                declared.verified.junction.insert((face, sphere), cert);
                let pair = (
                    super::super::tagged(Operand::A, face),
                    super::super::tagged(Operand::B, sphere),
                );
                declared.one_sided.insert(pair, cover);
            }
            let (mut cap, mut contacts) = (cap.clone(), ContactAcc::default());
            let log = geom_core::k_stats::Bracket::open();
            let event = off_the_rim(
                (brick, Operand::A, key, &edge),
                (&mut cap, sphere, &surface),
                [u, v],
                &declared,
                &mut contacts,
                (band(), tol),
                || BooleanError::TangencyUnsupported,
            );
            (event, contacts, log.finish().escalations)
        };
        let out = (CoverSide::Off(Sign::Positive), T::zero());
        let unread = (CoverSide::Unread, T::zero());
        // In band of the foot: neither on the rim nor off it.
        let astride = (
            CoverSide::Off(Sign::Positive),
            T::from_f64(3.0 * band().zero()),
        );
        let mut poses = vec![[out, unread], [unread, out], [out, out], [unread, unread]];
        let mut undecided = vec![([astride, astride], false)];
        let beside = [[out, astride], [astride, out], [unread, astride]];
        if let Some(open) = known.map(|raised| (CoverSide::Unread, raised)) {
            undecided.extend(beside.map(|pose| (pose, false)));
            undecided.extend([[open, open], [out, open], [open, out]].map(|pose| (pose, true)));
        } else {
            poses.extend(beside);
        }
        // Below the foot, where the upright does not run.
        let clear = (CoverSide::Unread, T::from_f64(-1e3 * band().zero()));
        poses.extend([[out, clear], [clear, out]]);
        for covers in poses {
            let (event, contacts, _) = read(covers);
            let event = event.unwrap_or_else(|e| panic!("{covers:?}: {e:?}"));
            assert!(event.is_some(), "{covers:?}: one face answers");
            assert_eq!(contacts.seen.len(), 1, "{covers:?}: the foot");
        }
        for (pose, a_split_may) in undecided {
            let (event, contacts, open) = read(pose);
            assert!(matches!(event, Ok(None)), "neither answers: {event:?}");
            assert!(contacts.seen.is_empty(), "and nothing is recorded");
            assert!(!open.is_empty(), "what is open stays");
            // At a point none is said to be final: there is no box to split.
            let live = open.iter().any(|e| !e.source.terminal_sliver);
            assert!(live || !a_split_may, "{open:?}");
        }
        let within = (CoverSide::Off(Sign::Negative), T::zero());
        assert!(matches!(
            read([out, within]).0,
            Err(BooleanError::ClassificationInvariant { .. })
        ));
    }

    /// **An end is read at its own point**: the drum's seam ruling, whose
    /// last vertex is on the top rim and whose first is a height below it,
    /// against a ball about the rim's centre. It has a window past its last
    /// end and holds no junction at its first. Red where the point read is
    /// the other end's.
    #[test]
    fn an_open_edges_end_is_read_at_its_own_point() {
        let drum =
            crate::test_support_fixtures::seamed_drum::<f64>(1.0, 1.0, geom_core::Tol::witness());
        let curve = |e: &crate::entity::Edge| match drum.get_curve_geom(e.curve) {
            Some(crate::null::CurveGeom::Certified(c)) => (c.carrier().clone(), c.params()),
            other => panic!("a certified edge: {other:?}"),
        };
        let (key, edge) = drum
            .edges()
            .find(|(_, e)| matches!(curve(e).0, geom::Curve3::Line(_)))
            .map(|(k, e)| (k, e.clone()))
            .expect("the seam");
        let (carrier, span) = curve(&edge);
        assert!(
            carrier.eval(span.1).z == 1.0,
            "the seam ends on the top rim"
        );
        let kind_at = |f: FaceKey| drum.proven_face(f).expect_described().kind();
        let wall = drum.face_of_half_edge(edge.he_plus).expect("the wall");
        let rim = rim(Point3::new(0.0, 0.0, 1.0), 1.0);
        let cap = drum
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                kind_at(f) == geom::SurfaceKind::Plane
                    && matches!(
                        drum.proven_face(f).expect_described(),
                        geom::Surface::Plane { frame } if frame.origin().z == 1.0
                    )
            })
            .expect("the top cap, bounded by the rim alone");
        let ball = geom::Surface::Sphere {
            frame: geom::Frame::new(rim.center(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let mut declared = super::super::GluedPairs::<f64>::default();
        declared.verified.junction.insert(
            (wall, cap),
            super::super::JunctionCert {
                kinds: (geom::SurfaceKind::Cylinder, geom::SurfaceKind::Sphere),
                rim: Some(super::super::JunctionRim {
                    on: rim,
                    alone: true,
                }),
                touch: crate::rim_wedge::Touch::of(
                    rim,
                    crate::rim_wedge::Stretch::Whole,
                    Sign::Negative,
                ),
            },
        );
        let read = |end| {
            junction_window(
                (&drum, Operand::A, key, &edge),
                (&drum, cap),
                &ball,
                &carrier,
                span,
                end,
                &declared,
                band(),
            )
        };
        let last = read(SpanEnd::Stop);
        assert!(matches!(last, Ok(Some(_))), "past the rim: {last:?}");
        let first = read(SpanEnd::Start);
        assert!(matches!(first, Ok(None)), "off the rim: {first:?}");
    }

    /// **An end in band of the rim refuses on whether it is on it**: the
    /// drum's seam against a rim raised off its last vertex by half the
    /// band's gap, whose reading is [`BooleanDecision::JunctionEndOnRim`],
    /// not the side's, which is not reached.
    #[test]
    fn an_end_in_band_of_the_rim_refuses_on_whether_it_is_on_it() {
        let tol = Tol::witness();
        let b = band();
        let drum = crate::test_support_fixtures::seamed_drum::<f64>(1.0, 1.0, tol);
        let (key, edge, carrier, span) = drum
            .edges()
            .find_map(|(k, e)| match drum.get_curve_geom(e.curve) {
                Some(crate::null::CurveGeom::Certified(c))
                    if matches!(c.carrier(), geom::Curve3::Line(_)) =>
                {
                    Some((k, e.clone(), c.carrier().clone(), c.params()))
                }
                _ => None,
            })
            .expect("the seam");
        let wall = drum.face_of_half_edge(edge.he_plus).expect("the wall");
        let raised = 1.0 + f64::midpoint(b.zero(), b.escalate());
        let rim = rim(Point3::new(0.0, 0.0, raised), 1.0);
        let whole = crate::rim_wedge::Stretch::Whole;
        let mut declared = super::super::GluedPairs::<f64>::default();
        declared.verified.junction.insert(
            (wall, wall),
            super::super::JunctionCert {
                kinds: (geom::SurfaceKind::Cylinder, geom::SurfaceKind::Sphere),
                rim: Some(super::super::JunctionRim {
                    on: rim,
                    alone: true,
                }),
                touch: crate::rim_wedge::Touch::of(rim, whole, Sign::Negative),
            },
        );
        let ball = geom::Surface::Sphere {
            frame: geom::Frame::new(rim.center(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, tol),
        };
        let got = junction_window(
            (&drum, Operand::A, key, &edge),
            (&drum, wall),
            &ball,
            &carrier,
            span,
            SpanEnd::Stop,
            &declared,
            b,
        );
        assert!(
            matches!(
                got,
                Err(BooleanError::CurvedPierceEscalated { asked, .. })
                    if asked.decision() == BooleanDecision::JunctionEndOnRim
            ),
            "{got:?}"
        );
    }

    /// **An edge of the face is the rim's only where its circle is decided
    /// the rim**: a drum's top cap, whose one edge is the circle about
    /// `(0, 0, 1)`, read about a point of it. It leaves the end along the
    /// rim and comes round to it, so nothing else clears it. The cap is
    /// clear of the end where that circle is the rim, or half a zero off
    /// it; not where it is in band of it, and not where the rim is another
    /// circle through the point.
    #[test]
    fn a_faces_circle_is_the_rims_only_where_it_is_decided_the_rim() {
        let tol = Tol::witness();
        let b = band();
        let drum = crate::test_support_fixtures::seamed_drum::<f64>(1.0, 1.0, tol);
        let cap = drum
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                matches!(
                    drum.proven_face(f).expect_described(),
                    geom::Surface::Plane { frame } if frame.origin().z == 1.0
                )
            })
            .expect("the top cap");
        let seam = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let ball = geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, tol),
        };
        let clear = |rim| {
            let q = JunctionEnd {
                carrier: &seam,
                span: (0.0, 1.0),
                end: SpanEnd::Stop,
                p: Point3::new(1.0, 0.0, 1.0),
                surface: &ball,
                rim,
                normal: Vec3::unit_x(),
                rides: Sign::Negative,
            };
            junction_end_boundary_clear(&drum, cap, &q, 0.02, b)
        };
        let raised = |by: f64| rim(Point3::new(0.0, 0.0, 1.0 + by), 1.0);
        let in_band = f64::midpoint(b.zero(), b.escalate());
        for (what, rim, want) in [
            ("the rim", raised(0.0), true),
            ("half a zero off the rim", raised(0.5 * b.zero()), true),
            ("in band of the rim", raised(in_band), false),
            (
                "another circle through the end",
                rim(Point3::new(0.5, 0.0, 1.0), 0.5),
                false,
            ),
        ] {
            assert_eq!(clear(rim).unwrap(), want, "{what}");
        }
    }

    /// **A closed circle through the rim leaves it on both sides**: the
    /// ice-cream sphere's small circle, over its whole turn. Past its first
    /// vertex it holds the sphere's own side; past its last, the same point,
    /// it leaves into the cone's side and holds none, so the edge refuses
    /// ([`JunctionEndGap::Window`]). Red where one end answers for both.
    ///
    /// [`JunctionEndGap::Window`]: super::super::JunctionEndGap::Window
    #[test]
    fn a_closed_circle_through_the_rim_holds_its_side_at_one_end_alone() {
        let turn = (0.0, core::f64::consts::TAU);
        let read = |end| ice_cream_past(0.5, 1.0, (turn, end), band()).1;
        let first = read(SpanEnd::Start);
        assert!(matches!(first, Ok(Some(_))), "{first:?}");
        let last = read(SpanEnd::Stop);
        assert!(
            matches!(
                last,
                Err(JunctionEndUnsettled::Gap(
                    super::super::JunctionEndGap::Window
                ))
            ),
            "{last:?}"
        );
    }

    /// **A ruling leaving the rim square to it holds its side**: the
    /// elbow's double root, its window certified.
    #[test]
    fn a_ruling_leaving_the_rim_into_its_own_face_holds_its_side() {
        let w = elbow(Sign::Negative)
            .expect("a window")
            .expect("not lying on");
        assert_eq!(w.order, 2, "{w:?}");
    }

    /// **The departure is signed.** The same ruling, its face's riding
    /// half-edge read the other way round the rim, leaves the rim into the
    /// other face's side: no side is held, whatever the departure's size.
    #[test]
    fn a_ruling_leaving_the_rim_into_the_other_side_holds_none() {
        let got = elbow(Sign::Positive);
        assert!(
            matches!(
                got,
                Err(JunctionEndUnsettled::Gap(
                    super::super::JunctionEndGap::Window
                ))
            ),
            "{got:?}"
        );
    }

    /// **The side's premises are proven over the spread**: the other
    /// face's carrier one graph within half its reach radius
    /// (`ReduceUnraisedRead::JunctionReach`), and the spread short of the rim's radius
    /// (`ReduceUnraisedRead::JunctionRimReach`), each refusing alone.
    #[test]
    fn the_sides_premises_are_proven_over_the_spread() {
        assert!(junction_side_premises(0.1, 1.0, 1.0), "both premises hold");
        assert!(
            !junction_side_premises(0.1, 1.0, 0.19),
            "a spread past half the reach radius"
        );
        assert!(
            !junction_side_premises(0.1, 0.099, 1.0),
            "a spread past the rim's radius"
        );
    }

    /// **The rim's offset is charged exactly.** A rim of radius `R = 0.2`
    /// stands `R − √(R² − σ²) = 0.026795` off its tangent at the tangent
    /// coordinate `σ = 0.1`: a departure of 0.2681 leads it by 1.5e-5, one
    /// of 0.2678 trails it by as much, so any bound looser or tighter by a
    /// part in 2000 moves one of the two. Read at `ε = 1e-9`.
    #[test]
    fn the_rims_offset_is_charged_exactly() {
        let b = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        assert_eq!(
            junction_side(0.2681, 0.0, 0.2, 0.1, b),
            Ok(Sign::Positive),
            "the departure clears the rim's offset"
        );
        assert_eq!(
            junction_side(0.2678, 0.0, 0.2, 0.1, b),
            Ok(Sign::Negative),
            "the rim's offset outruns the departure"
        );
    }

    /// **An edge of the target leaving the end is read in two pieces.**
    /// At the elbow's ruling end `(1, 0, 2)`, its face the pipe, the bend
    /// lies above the cap. The bend's sweep arc leaving the end upward
    /// holds the bend's side; a line leaving it downward, into the pipe's
    /// side, does not; a circle of radius 0.2 leaving it upward, which
    /// holds the bend's side out to `1.25σ` but comes round to within
    /// 0.002 of the end, is not clear past that piece. `σ = 0.02`.
    #[test]
    fn an_edge_leaving_the_end_holds_the_targets_side_or_is_near() {
        let ruling = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let bend = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(3.0, 0.0, 2.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        };
        let q = JunctionEnd {
            carrier: &ruling,
            span: (0.0, 2.0),
            end: SpanEnd::Stop,
            p: Point3::new(1.0, 0.0, 2.0),
            surface: &bend,
            rim: rim(Point3::new(0.0, 0.0, 2.0), 1.0),
            normal: Vec3::new(1.0, 0.0, 0.0),
            rides: Sign::Negative,
        };
        let conormal = junction_conormal(&q).expect("a ride");
        let read = |carrier: &geom::Curve3<f64>, span| {
            leaves_on_its_side(&q, conormal, (carrier, span), 0.02, band())
        };
        let sweep = geom::Curve3::circle(
            Point3::new(3.0, 0.0, 2.0),
            Vec3::new(0.0, 1.0, 0.0),
            geom_core::Size::fixture(2.0),
            Vec3::new(-1.0, 0.0, 0.0),
        );
        assert!(
            read(&sweep, (0.0, core::f64::consts::FRAC_PI_2)),
            "the sweep arc holds the bend's side"
        );
        let down = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 2.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        assert!(!read(&down, (-1.0, 0.0)), "a line into the pipe's side");
        let round = geom::Curve3::circle(
            Point3::new(1.2, 0.0, 2.0),
            Vec3::new(0.0, 1.0, 0.0),
            geom_core::Size::fixture(0.2),
            Vec3::new(-1.0, 0.0, 0.0),
        );
        assert!(
            !read(&round, (0.0, core::f64::consts::TAU - 0.01)),
            "a circle coming round to the end"
        );
    }

    /// `leaves_on_its_side` as the merge base (19e14d6803) has it, with
    /// `head` its parts as PR 12243 has them, and `blind` two planted faults.
    fn side_variant<T: Decide>(
        q: &JunctionEnd<'_, T>,
        conormal: Vec3<T>,
        (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
        spread: T,
        band: Band,
        blind: (bool, bool),
        base: bool,
    ) -> bool {
        let (rim, p) = (q.rim, q.p);
        let at_end = |t: T| {
            geom_core::k_stats::decide(
                ReduceUnraisedRead::JunctionBoundaryAtEnd,
                Margin::of((carrier.eval(t) - p).norm()),
                band,
            ) == Ok(Sign::Zero)
        };
        let (t_end, t_far, forward) = if at_end(t0) {
            (t0, t1, true)
        } else if at_end(t1) {
            (t1, t0, false)
        } else {
            return false;
        };
        let speed = if base {
            geom::carrier_speed::speed_hi(carrier)
        } else {
            geom::carrier_speed::ProvedSpeed::of(carrier).map(|s| s.sup().get())
        };
        let Some(speed) = speed else { return false };
        let toward = if forward { T::one() } else { -T::one() };
        let near = spread * T::from_f64(NEAR_PIECE);
        let split = t_end + toward * near / speed;
        let bend = if blind.0 {
            T::zero()
        } else {
            geom::carrier_speed::curvature_hi_over(carrier, (t_end.min(split), t_end.max(split)))
        };
        let reach = geom_brep::one_sheet_radius(q.surface, p, near);
        let (_, d) = carrier.ders1(t_end);
        let into = -(d * toward).normalize().dot(conormal);
        let held = junction_side_premises(near, rim.radius(), reach)
            && junction_side(into, bend, rim.radius(), near, band) == Ok(Sign::Positive);
        let rest_left = geom_core::k_stats::prove(
            ReduceUnraisedRead::JunctionBoundarySplit,
            Margin::sign_of((t_far - split) * toward),
        ) == Ok(Sign::Positive);
        let rest = if forward { (split, t_far) } else { (t_far, split) };
        held && (!rest_left
            || blind.1
            || super::super::carrier_touch::arc_clear_of_ball(carrier, rest, p, spread, band)
                == Some(true))
    }

    fn probe_pose<'a, T: Decide>(
        carrier: &'a geom::Curve3<T>,
        bend: &'a geom::Surface<T>,
    ) -> JunctionEnd<'a, T> {
        let f = T::from_f64;
        JunctionEnd {
            carrier,
            span: (f(0.0), f(2.0)),
            end: SpanEnd::Stop,
            p: Point3::new(f(1.0), f(0.0), f(2.0)),
            surface: bend,
            rim: crate::rim_wedge::Rim::of_circle(&geom::Circle::new(
                geom::Frame::new(
                    Point3::new(f(0.0), f(0.0), f(2.0)),
                    Vec3::new(f(0.0), f(0.0), f(1.0)),
                    Vec3::new(f(1.0), f(0.0), f(0.0)),
                ),
                geom_core::Size::fixture(f(1.0)),
            )),
            normal: Vec3::new(f(1.0), f(0.0), f(0.0)),
            rides: Sign::Negative,
        }
    }

    /// REVIEW 12243, claim 2: a random spline that leaves the end is never
    /// answered `true` with a point of it inside the spread on the other side.
    #[test]
    fn review_12243_a_splines_side_is_never_read_wrong() {
        let bend = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(3.0, 0.0, 2.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        };
        let ruling = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let q = probe_pose(&ruling, &bend);
        let conormal = junction_conormal(&q).expect("a ride");
        let p = q.p;
        let run = |seed: u64| {
            let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
            let mut u = move || {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (x >> 11) as f64 / (1u64 << 53) as f64
            };
            let mut out = [[0_usize; 3]; 5];
            for _ in 0..6000 {
                let eps = [1e-6, 1e-9, 1.37e-12][(u() * 3.0) as usize];
                let b = Band::linear_at(Tol::witness(), eps).unwrap();
                let degree = 2 + (u() * 3.0) as usize;
                let inner = (u() * 5.0) as usize;
                let mut knots = vec![0.0; degree + 1];
                let mut at = 0.0;
                for _ in 0..inner {
                    at += u().powi(3) + 1e-3;
                    let times = if u() < 0.2 { 1 + (u() * degree as f64) as usize } else { 1 };
                    knots.extend(std::iter::repeat_n(at, times.min(degree)));
                }
                at += u() + 1e-3;
                knots.extend(std::iter::repeat_n(at, degree + 1));
                let n = knots.len() - degree - 1;
                let spread = 10_f64.powf(-3.5 + 2.6 * u());
                let step = spread * 10_f64.powf(-0.7 + 2.0 * u());
                let wild = u() < 0.4;
                let w = if u() < 0.5 { 0.0 } else { 6.0 * u() };
                let mut net = vec![p];
                let kink = 1 + (u() * n as f64) as usize;
                for i in 1..n {
                    let last = net[i - 1];
                    let lift = if wild || i >= kink { 2.0 * u() - 1.0 } else { u() * 1.2 - 0.05 };
                    let side = if wild { 2.0 } else { 0.6 };
                    let mut to = last
                        + Vec3::new(side * (u() - 0.5), side * (u() - 0.5), lift) * step;
                    // Some come back to the end.
                    if i + 1 == n && u() < 0.2 {
                        to = p + Vec3::new(u() - 0.5, u() - 0.5, u() - 0.5) * spread;
                    }
                    net.push(to);
                }
                let weights: Vec<f64> = (0..n).map(|_| 10_f64.powf(w * (u() - 0.5))).collect();
                let back = u() < 0.5;
                if back {
                    net.reverse();
                    knots.iter_mut().for_each(|k| *k = at - *k);
                    knots.reverse();
                }
                let Ok(kv) = geom_core::spline::KnotVector::clamped(knots, degree) else {
                    continue;
                };
                let Ok(c) = geom::NurbsCurve3::new(kv, net, weights) else { continue };
                let c = geom::Curve3::Nurbs(std::sync::Arc::new(c));
                // Short pieces too.
                let kept = if u() < 0.4 { u().powi(3) * at } else { at };
                let span = if back { (at - kept, at) } else { (0.0, kept) };
                if !(span.0 < span.1) {
                    continue;
                }
                let ask = (&c, span);
                let got = [
                    leaves_on_its_side(&q, conormal, ask, spread, b),
                    side_variant(&q, conormal, ask, spread, b, (false, false), true),
                    side_variant(&q, conormal, ask, spread, b, (true, false), false),
                    side_variant(&q, conormal, ask, spread, b, (false, true), false),
                ];
                if got == [false; 4] {
                    continue;
                }
                let end = if back { span.1 } else { span.0 };
                let far = if back { span.0 } else { span.1 };
                let low = (0..=4000)
                    .map(|i| {
                        let s = f64::from(i) / 4000.0;
                        c.eval(end + (far - end) * s * s)
                    })
                    .filter(|x| (*x - p).norm() <= spread)
                    .map(|x| x.z - p.z)
                    .fold(f64::INFINITY, f64::min);
                // The head's answers alone where the edge leaves on its side.
                let (_, d) = c.ders1(end);
                let into = -(if back { -d } else { d }).normalize().dot(conormal);
                let got = [got[0], got[1], got[2], got[3], got[0] && into > 0.0];
                for (row, yes) in out.iter_mut().zip(got) {
                    row[0] += usize::from(yes);
                    row[1] += usize::from(yes && low < -b.zero());
                    row[2] += usize::from(yes && low < -1e-3 * spread);
                }
            }
            out
        };
        let sums = std::thread::scope(|s| {
            let run = &run;
            let hands: Vec<_> = (1..=4u64).map(|i| s.spawn(move || run(i))).collect();
            let mut sums = [[0_usize; 3]; 5];
            for h in hands {
                for (a, b) in sums.iter_mut().zip(h.join().unwrap()) {
                    for (a, b) in a.iter_mut().zip(b) {
                        *a += b;
                    }
                }
            }
            sums
        });
        eprintln!("REV12243 [yes, wrong past the band, wrong by 1e-3 spread]");
        for (what, row) in ["head", "base", "no bend", "rest unread", "head, leaving on its side"].iter().zip(sums) {
            eprintln!("REV12243 {what}: {row:?}");
        }
        assert!(sums[0][0] > 200, "the search answers");
        assert_eq!(sums[4][1], 0, "a side read wrong past the departure's sign");
        assert!(sums[2][1] > 0 && sums[3][1] > 0, "the search has power");
    }

    /// REVIEW 12243, claim 2, least cases: an edge that leaves the end into the
    /// OTHER side, and is answered as holding its own. The side margin's lead is
    /// `d·σ·(1 − (κσ)²/6)`, positive for `d < 0` once `κσ > √6`.
    #[test]
    fn review_12243_an_edge_into_the_other_side_with_a_sharp_bend() {
        let bend = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(3.0, 0.0, 2.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        };
        // Down by a third of the spread, then off sideways: a plain quadratic.
        let p = Point3::new(1.0, 0.0, 2.0);
        let spread = 0.02;
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
        for turn in [0.02, 0.005, 0.002] {
            let net = vec![p, p + Vec3::new(0.0, 0.0, -turn), p + Vec3::new(0.0, 0.4, -turn)];
            let net = geom::NurbsCurve3::new(kv.clone().unwrap(), net, vec![1.0; 3]).unwrap();
            let spline = geom::Curve3::Nurbs(std::sync::Arc::new(net));
            let q = probe_pose(&spline, &bend);
            let conormal = junction_conormal(&q).expect("a ride");
            for (e, b) in [1e-6, 1e-9, 1.37e-12].map(|e| (e, Band::linear_at(Tol::witness(), e).unwrap())) {
                let ask = (&spline, (0.0, 1.0));
                eprintln!(
                    "REV12243 spline turning in {turn} into the other side, {e:e}: head {}, base {}, no bend {}",
                    leaves_on_its_side(&q, conormal, ask, spread, b),
                    side_variant(&q, conormal, ask, spread, b, (false, false), true),
                    side_variant(&q, conormal, ask, spread, b, (true, false), false),
                );
            }
        }
        // A small circle, which main reads too: down and round.
        for radius in [0.02, 0.008, 0.004] {
            let c = geom::Curve3::circle(
                Point3::new(1.0, radius, 2.0),
                Vec3::new(1.0, 0.0, 0.0),
                geom_core::Size::fixture(radius),
                Vec3::new(0.0, -1.0, 0.0),
            );
            let q = probe_pose(&c, &bend);
            let conormal = junction_conormal(&q).expect("a ride");
            for (what, span) in [("one way", (0.0, 2.0)), ("the other", (-2.0, 0.0))] {
                let ask = (&c, span);
                eprintln!(
                    "REV12243 circle {radius} {what}: head {}, base {}, height at 0.3 {:e}",
                    leaves_on_its_side(&q, conormal, ask, spread, band()),
                    side_variant(&q, conormal, ask, spread, band(), (false, false), true),
                    c.eval(if span.0 < 0.0 { -0.3 } else { 0.3 }).z - 2.0,
                );
            }
        }
        for kappa in [10.0, 100.0, 200.0, 1000.0] {
            eprintln!(
                "REV12243 junction_side(-1, {kappa}, R 1, spread 0.025): {:?}",
                junction_side(-1.0, kappa, 1.0, 0.025, band())
            );
        }
    }

    /// REVIEW 12243, claim 1: what base and head answer over a box that
    /// leaves the rest undecided, and what each leaves on the record.
    #[test]
    fn review_12243_an_undecided_rest() {
        use geom_core::Interval;
        let f = <Interval as geom_core::Real>::from_f64;
        let bend = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(f(3.0), f(0.0), f(2.0)),
                Vec3::new(f(0.0), f(1.0), f(0.0)),
                Vec3::new(f(1.0), f(0.0), f(0.0)),
            ),
            ring: geom::RingTorus::fixture(f(3.0), f(1.0), geom_core::Tol::witness()),
        };
        let line = geom::Curve3::Line(geom::Line {
            origin: Point3::new(f(1.0), f(0.0), f(2.0)),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let round = geom::Curve3::circle(
            Point3::new(f(1.2), f(0.0), f(2.0)),
            Vec3::new(f(0.0), f(1.0), f(0.0)),
            geom_core::Size::fixture(f(0.2)),
            Vec3::new(f(-1.0), f(0.0), f(0.0)),
        );
        let tau = core::f64::consts::TAU;
        for (what, c, lo, hi) in [
            ("line, thin about the split", &line, 0.025 - 1e-15, 0.025 + 1e-15),
            ("line, 1e-9 about the split", &line, 0.025 - 1e-9, 0.025 + 1e-9),
            ("line, 1e-3 about the split", &line, 0.024, 0.026),
            ("line, wide", &line, 0.021, 0.9),
            ("line, short", &line, 0.01, 0.0249),
            ("line, past", &line, 0.0251, 0.9),
            ("circle, thin about the split", &round, 0.125 - 1e-12, 0.125 + 1e-12),
            ("circle, some members come round", &round, 0.12, tau - 0.01),
            ("circle, short of that", &round, 0.12, 3.0),
        ] {
            let q = probe_pose(c, &bend);
            let conormal = junction_conormal(&q).expect("a ride");
            let ask = (c, (f(0.0), Interval::from_bounds(lo, hi)));
            for base in [true, false] {
                let bracket = geom_core::k_stats::Bracket::open();
                let got = if base {
                    side_variant(&q, conormal, ask, f(0.02), band(), (false, false), true)
                } else {
                    leaves_on_its_side(&q, conormal, ask, f(0.02), band())
                };
                let log = bracket.finish();
                let left: Vec<_> = (log.escalations.iter())
                    .map(|e| (format!("{:?}", e.predicate()), e.source.terminal_sliver))
                    .collect();
                eprintln!("REV12243 {what}, base {base}: {got} {left:?}");
            }
        }
    }

    /// **A cone's reach stops short of its other nappe.** A cone opened
    /// to 89° lies within `sin 2°` of its other nappe at unit distance
    /// from its apex, far inside its parallel's radius there.
    #[test]
    fn a_wide_cones_reach_stops_short_of_its_other_nappe() {
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(89.0_f64.to_radians()),
        ));
        let a = 89.0_f64.to_radians();
        let p = Point3::new(a.sin(), 0.0, a.cos());
        let reach = geom_brep::one_sheet_radius(&cone, p, 0.0);
        let nappe = 2.0_f64.to_radians().sin();
        assert!(
            (reach - nappe).abs() < 1e-12,
            "reach {reach} against the other nappe's {nappe}"
        );
    }

    /// **A fat bend's reach refuses a spread its tube would allow.** The
    /// elbow's pipe ending on a bend of `R = 1.1`, `r = 1`, whose inner
    /// equator bends at `1/(R − r) = 10`: the ruling through the neutral
    /// point `(0, 1, 2)` meets it at order 4 with spread 0.066 at
    /// `ε = 1e-6`, past half the reach radius 0.1, while the rim (radius 1)
    /// turns by 0.066 rad over it and the side margin holds. The same end
    /// on the elbow's own bend (`R = 3`, spread 0.111) is read.
    #[test]
    fn a_fat_bends_reach_refuses_a_spread_its_tube_would_allow() {
        let b = Band::linear_at(Tol::witness(), 1e-6).unwrap();
        let ruling = geom::Curve3::Line(geom::Line {
            origin: Point3::new(0.0, 1.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let read = |major: f64| {
            let bend = geom::Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(major, 0.0, 2.0),
                    Vec3::new(0.0, 1.0, 0.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                ring: geom::RingTorus::fixture(major, 1.0, geom_core::Tol::witness()),
            };
            junction_end_window(
                &JunctionEnd {
                    carrier: &ruling,
                    span: (0.0, 2.0),
                    end: SpanEnd::Stop,
                    p: Point3::new(0.0, 1.0, 2.0),
                    surface: &bend,
                    rim: rim(Point3::new(0.0, 0.0, 2.0), 1.0),
                    normal: Vec3::new(0.0, 1.0, 0.0),
                    rides: Sign::Negative,
                },
                b,
            )
        };
        let fat = read(1.1);
        assert!(
            matches!(
                fat,
                Err(JunctionEndUnsettled::Gap(
                    super::super::JunctionEndGap::Window
                ))
            ),
            "the fat bend's reach: {fat:?}"
        );
        let w = read(3.0).expect("the elbow's bend").expect("not lying on");
        assert!(
            w.order == 4 && w.spread > 0.1 && w.spread < 0.5,
            "the elbow's own bend reads its neutral point: {w:?}"
        );
    }

    /// **A rim tighter than the spread holds no side.** The ruling read
    /// against a rim a tenth of its own spread in radius, through its end
    /// (the rim's data, not its faces'): over the spread that rim turns
    /// away from its tangent by more than the ruling departs from it, and
    /// the spread passes the rim's radius (`ReduceUnraisedRead::JunctionRimReach`).
    #[test]
    fn a_rim_tighter_than_the_spread_holds_no_side() {
        let ruling = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let bend = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(3.0, 0.0, 2.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        };
        let spread = elbow(Sign::Negative).unwrap().unwrap().spread;
        let tight = 0.1 * spread;
        let got = junction_end_window(
            &JunctionEnd {
                carrier: &ruling,
                span: (0.0, 2.0),
                end: SpanEnd::Stop,
                p: Point3::new(1.0, 0.0, 2.0),
                surface: &bend,
                rim: rim(Point3::new(1.0 - tight, 0.0, 2.0), tight),
                normal: Vec3::new(1.0, 0.0, 0.0),
                rides: Sign::Negative,
            },
            band(),
        );
        assert!(
            matches!(
                got,
                Err(JunctionEndUnsettled::Gap(
                    super::super::JunctionEndGap::Window
                ))
            ),
            "{got:?}"
        );
    }

    /// **A small circle of the sphere holds its side leaving the rim at a
    /// right angle and refuses at a shallow one**, at the latitude `½`.
    /// Both carriers turn about the rim's axis, so their relative curvature
    /// across it falls as `sin²β` and here the window refuses first; near
    /// the equator the side does
    /// ([`a_small_circle_near_the_equator_refuses_on_its_side_where_the_window_holds`]).
    #[test]
    fn a_small_circle_leaving_the_rim_steeply_holds_its_side_and_shallowly_refuses() {
        let steep = ice_cream(core::f64::consts::FRAC_PI_2)
            .expect("a window")
            .expect("not lying on");
        assert_eq!(steep.order, 2, "{steep:?}");
        let shallow = ice_cream(1e-3);
        assert!(shallow.is_err(), "a shallow departure: {shallow:?}");
    }

    /// **The end is decided on the rim before anything is read**: on it,
    /// off it by a millimetre, and off it within the band's escalation.
    #[test]
    fn an_end_is_read_only_on_the_rim() {
        use crate::rim_wedge::OnTouch;
        let b = band();
        let r = rim(Point3::new(0.0, 0.0, 2.0), 1.0);
        let all = crate::rim_wedge::Touch::of(r, crate::rim_wedge::Stretch::Whole, Sign::Positive);
        assert_eq!(
            junction_end_held(r, &all, Point3::new(1.0, 0.0, 2.0), b),
            Ok(OnTouch::Inside {
                sign: Sign::Positive,
                stops: false
            }),
            "on the rim, where a touch all round has no end"
        );
        assert_eq!(
            junction_end_held(r, &all, Point3::new(1.0, 0.0, 2.001), b),
            Ok(OnTouch::Off),
            "a millimetre above it"
        );
        let mid = 0.5 * (b.zero() + b.escalate());
        let in_band = junction_end_held(r, &all, Point3::new(1.0 + mid, 0.0, 2.0), b);
        assert!(
            matches!(in_band, Err(JunctionEndUnsettled::OnRim(_))),
            "in band: {in_band:?}"
        );
    }

    /// **The end is read only on the stretch the junction was glued
    /// over**, a quarter of the rim here, and its ends are told from its
    /// inside: where the stretch stops (and where a touch that is a point
    /// lies) the corner of the other face is read before the end is
    /// ([`face_corner_within_pi`]); where one stretch hands on to the next
    /// ridden the same way, nothing stops; two ridden opposite ways name
    /// no side.
    #[test]
    fn an_end_is_read_only_on_the_glued_stretch() {
        use crate::rim_wedge::{OnTouch, Stretch, Touch};
        use core::f64::consts::{FRAC_PI_2, PI};
        let b = band();
        let r = rim(Point3::new(0.0, 0.0, 0.0), 1.0);
        let at = |phi: f64| Point3::new(phi.cos(), phi.sin(), 0.0);
        let quarter = Touch::between(r, &[(0.0, FRAC_PI_2, Sign::Negative)]);
        let read = |t: &Touch<f64>, phi| junction_end_held(r, t, at(phi), b);
        let on = |stops| {
            Ok(OnTouch::Inside {
                sign: Sign::Negative,
                stops,
            })
        };
        assert_eq!(read(&quarter, 0.5), on(false), "inside");
        assert_eq!(read(&quarter, 0.0), on(true), "where it starts");
        assert_eq!(read(&quarter, FRAC_PI_2), on(true), "where it stops");
        assert_eq!(read(&quarter, 2.0), Ok(OnTouch::Off), "past it");
        assert_eq!(read(&quarter, -0.5), Ok(OnTouch::Off), "before it");
        let two = Touch::between(
            r,
            &[
                (0.0, FRAC_PI_2, Sign::Negative),
                (FRAC_PI_2, PI, Sign::Negative),
            ],
        );
        assert_eq!(
            read(&two, FRAC_PI_2),
            on(false),
            "handed on to the next stretch"
        );
        let opposed = Touch::between(
            r,
            &[
                (0.0, FRAC_PI_2, Sign::Negative),
                (FRAC_PI_2, PI, Sign::Positive),
            ],
        );
        assert_eq!(
            read(&opposed, FRAC_PI_2),
            Ok(OnTouch::Opposed),
            "two stretches ridden opposite ways"
        );
        let point = Touch::of(r, Stretch::Point(at(1.0)), Sign::Negative);
        assert_eq!(read(&point, 1.0), on(true), "a touch at a point");
        assert_eq!(read(&point, 1.5), Ok(OnTouch::Off), "beside it");
    }

    /// **Where the touch stops, the other face's corner is read**: a
    /// corner of a quarter turn (the elbow's), a boundary running straight
    /// through, a reflex corner of three quarters (a face that holds the
    /// rim on past the touch), a cusp, and a turn in band. The vertex's
    /// departing and arriving directions are the corner's data; the face's
    /// outward normal is `+z`.
    #[test]
    fn a_corner_where_the_touch_stops_is_read_within_pi() {
        let b = band();
        let n = Vec3::new(0.0, 0.0, 1.0);
        let dir = |deg: f64| {
            let a = deg.to_radians();
            Vec3::new(a.cos(), a.sin(), 0.0)
        };
        let corner = |out, back| corner_within_pi(dir(out), dir(back), n, 1.0, b);
        assert_eq!(corner(0.0, 90.0), Ok(true), "a quarter turn");
        assert_eq!(corner(0.0, 180.0), Ok(true), "straight through");
        assert_eq!(corner(0.0, 270.0), Ok(false), "reflex");
        assert_eq!(corner(0.0, 0.0), Ok(false), "a cusp");
        let mid = 0.5 * (b.zero() + b.escalate());
        assert!(
            corner_within_pi(dir(0.0), dir(180.0 - mid.to_degrees()), n, 1.0, b).is_err(),
            "a turn in band"
        );
    }

    /// **The touch's reading decides whether the end is read**: a corner
    /// not decided within π where the touch stops refuses, reflex or in
    /// band; inside a stretch the corner is not asked; opposed stretches
    /// refuse under their own name.
    #[test]
    fn an_end_where_the_touch_stops_is_read_only_at_a_corner_within_pi() {
        use super::super::JunctionEndGap;
        use crate::rim_wedge::OnTouch;
        let stops = OnTouch::Inside {
            sign: Sign::Negative,
            stops: true,
        };
        let inside = OnTouch::Inside {
            sign: Sign::Negative,
            stops: false,
        };
        let b = band();
        let mid = 0.5 * (b.zero() + b.escalate());
        let diag =
            || geom_core::k_stats::decide(ReduceUnraisedRead::JunctionCorner, Margin::of(mid), b);
        assert_eq!(
            end_on_touch(stops, || Ok(true)),
            Ok(Some(Sign::Negative)),
            "a corner within π"
        );
        assert_eq!(
            end_on_touch(stops, || Ok(false)),
            Err(JunctionEndGap::ReflexCorner),
            "a reflex corner"
        );
        assert!(diag().is_err(), "the in-band reading is one");
        assert_eq!(
            end_on_touch(stops, || diag()
                .map(|_| true)
                .map_err(geom_core::decision::Escalation::erased)),
            Err(JunctionEndGap::ReflexCorner),
            "a corner in band"
        );
        assert_eq!(
            end_on_touch(inside, || panic!(
                "the corner is not asked inside a stretch"
            )),
            Ok(Some(Sign::Negative))
        );
        assert_eq!(
            end_on_touch(OnTouch::Opposed, || Ok(true)),
            Err(JunctionEndGap::OpposedStretches)
        );
        assert_eq!(end_on_touch(OnTouch::Off, || Ok(true)), Ok(None));
    }
}

#[cfg(test)]
#[path = "curved_posture_rows.rs"]
mod curved_posture_rows;

/// **Two touching sheets' parting acts on a Zero as on a Positive**: [`TOUCH_SHEETS_PART`] at a reach whose bound from below reads its
/// reading in band and whose bound from above reads it Positive serves
/// the Zero, the action a Positive takes too. A Zero over a Negative,
/// two actions, is a straddle.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod touch_sheets_part_rows {
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Lever, Tol};

    struct Far;

    impl geom_brep::ReadAbove<f64> for Far {
        fn above(&self) -> Option<Lever<f64>> {
            Some(fixture_lever(1e3))
        }
    }

    #[test]
    fn touching_sheets_zero_over_a_positive_do_not_part_and_are_served() {
        let band = Band::linear(Tol::witness()).unwrap();
        let small = Tol::witness().eps() / 10.0;
        let read = |x: f64| {
            geom_brep::decide_at_reach(
                super::TOUCH_SHEETS_PART,
                geom_brep::Levered::first(x),
                geom_brep::ReachBounds::lazy(fixture_lever(1.0), &Far),
                band,
            )
        };
        assert!(
            !read(small).unwrap(),
            "a Zero over a Positive is served: the sheets do not part"
        );
        assert_eq!(
            read(-small).unwrap_err().source().predicate,
            super::TOUCH_SHEETS_PART.straddle.erased(),
            "a Zero over a Negative straddles"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod end_rule_rows {
    //! **The end rule at the boolean's reader** ([`wall_crossing`]), on
    //! the rows its home (`geom_brep`'s `curve_pair::span_rows`) and
    //! `cross`'s placement (`curve_face::end_rule_rows`) read: a line
    //! enters the unit ball through a sphere cap a stated number of zero
    //! bands along from its start, at a stated slope, so its start stands
    //! a stated number of zero bands off the sphere.

    use super::{SpanVerdict, wall_crossing};
    use crate::boolean::BooleanError;
    use crate::test_support_fixtures::sphere_cap;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// [`wall_crossing`] of the span of the line that enters the unit
    /// ball at `at`, a point of the cap below `z = 0.5`, `along` zero
    /// bands along from its start, heading along `d`; the span stops
    /// short of the line's other root and decided off the sphere at every
    /// `ε` the rows run at (about `50ε` inside the ball at `ε = 1e-6` and
    /// the rows' shallowest slope, `0.01`).
    fn read(at: Point3<f64>, d: Vec3<f64>, along: f64) -> Result<SpanVerdict<f64>, BooleanError> {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (body, cap) = sphere_cap(0.5, tol);
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, tol),
        };
        let line = geom::Curve3::line(
            at - d * (along * band.zero()),
            geom_core::UnitVec3::along(d),
        );
        wall_crossing(
            &body,
            cap,
            crate::boolean::Operand::B,
            &sphere,
            &line,
            0.0,
            1e-2,
            super::EdgeEnds::unnamed(),
            band,
            &super::door_escalates,
        )
    }

    /// The line's direction at the south pole, its slope into the ball
    /// `sin`.
    fn into(sin: f64) -> Vec3<f64> {
        Vec3::new(f64::sqrt(1.0 - sin * sin), 0.0, sin)
    }

    /// **A root joined to the span's start by an in-band run is the
    /// start's incidence, whatever its chord**: the start `0.5ε` outside
    /// the sphere at its south pole, deep inside the cap, the root `5ε`
    /// and `50ε` along. No pierce: the endpoint rows own it. Red where
    /// the chord alone reads the end: the first escalates on its gap
    /// chord, and the second is a pierce `50ε` from a vertex on the face.
    #[test]
    fn a_root_joined_to_the_end_by_an_in_band_run_is_the_ends() {
        let pole = Point3::new(0.0, 0.0, -1.0);
        for (along, sin) in [(5.0, 0.1), (50.0, 0.01)] {
            let got = read(pole, into(sin), along);
            assert!(
                matches!(got, Ok(SpanVerdict::NoInterior)),
                "a root {along}ε along from a start {}ε off: {got:?}",
                along * sin
            );
        }
    }

    /// **A root near an end no run joins it to, its chord in the band's
    /// gap, escalates on that chord**: the start `9.5ε`, `3ε` and `1.5ε`
    /// outside the sphere, the root `9.5ε` or `3ε` along. An exact root
    /// keeps an end within its own chord of the surface, so `9.5ε` is the
    /// farthest off this reader can meet a root `9.5ε` along; the end
    /// `10.5ε` off is `cross`'s placement's row. The end stands in the
    /// gap too, so the root's place turns on its run as well as its
    /// chord, and each refusal quotes the reading that binds first: the
    /// run's question whether its end is off (`EndRunRead::Off`),
    /// which the sphere brings in under the chord (C5's end rule).
    #[test]
    fn a_root_near_an_end_no_run_joins_it_to_escalates() {
        let pole = Point3::new(0.0, 0.0, -1.0);
        let quoted: Vec<_> = [(9.5, 1.0), (3.0, 1.0), (3.0, 0.5)]
            .into_iter()
            .map(|(along, sin)| match read(pole, into(sin), along) {
                Err(BooleanError::Escalated(diag)) => diag.predicate,
                got => panic!(
                    "a root {along}ε along from a start {}ε off: {got:?}",
                    along * sin
                ),
            })
            .collect();
        assert_eq!(quoted, [geom_brep::EndRunRead::Off.erased(); 3]);
    }

    /// A crossing read at `x = 0`, on an edge of the face, whatever else it
    /// is.
    fn at_the_edge<T: geom_core::Real<Value = f64>>(got: &SpanVerdict<T>, zero: f64) -> bool {
        matches!(
            got,
            SpanVerdict::Pierce { p, at: super::StandsOn::OnEdge(..), .. }
                if p.x.without_tangent().abs() < 0.1 * zero
        )
    }

    /// **A joined run the face's boundary cuts between a root on the face
    /// and its end reads the boundary's meeting**: the line starts `0.5ε` outside the
    /// sphere `25ε` above the cap's rim, off the face, and enters the ball
    /// `50ε` along, `25ε` below the rim, in the face. The run is decided on
    /// the sphere, so the root is the start's meeting (C5's end rule), and
    /// the line passes over the rim between the two: it meets the rim there,
    /// `25ε` along, at the rim's one vertex. Red where a joined end is the vertex's whatever the trim
    /// (`NoInterior`), and where the root is split at its own place, `50ε`
    /// along.
    #[test]
    fn a_joined_run_the_faces_boundary_reaches_reads_the_rim() {
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        // Down the meridian through the rim's point at `y = 0`, `x > 0`.
        let phi = f64::asin(0.5) - 25.0 * zero;
        let at = Point3::new(phi.cos(), 0.0, phi.sin());
        let (down, inward) = (
            Vec3::new(phi.sin(), 0.0, -phi.cos()),
            Vec3::new(-phi.cos(), 0.0, -phi.sin()),
        );
        let sin: f64 = 0.01;
        let got = read(at, down * f64::sqrt(1.0 - sin * sin) + inward * sin, 50.0);
        let Ok(SpanVerdict::Pierce {
            t,
            at: super::StandsOn::OnVertex(..),
            ..
        }) = got
        else {
            panic!("{got:?}");
        };
        assert!(
            (t - 25.0 * zero).abs() < 0.5 * zero,
            "the rim's point: {t:e}"
        );
    }

    /// **A root joined to an end by a run past the span is that end's
    /// meeting**: the line heads up the meridian, away from the cap, from
    /// a start `18.75ε` above the rim, off the face, and crossed the
    /// sphere `5ε` before that start, at slopes that leave the start
    /// `0.05ε`, `0.5ε` and `0.9ε` off the sphere. The run joins the root to
    /// the start and the rim is within the guard's ball, but the run has
    /// no part on the span past its start: the root is the start's meeting
    /// (the end rule), whatever its chord, and the start's own placement,
    /// off the face, reads it. Red where the root is read at its own place
    /// (a window about it, `OffFace`), or where the run is read past the
    /// span, whose ball reaches the rim.
    #[test]
    fn a_root_joined_to_an_end_by_a_run_past_the_span_is_the_ends() {
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        let phi = f64::asin(0.5) + 18.75 * zero;
        let at = Point3::new(phi.cos(), 0.0, phi.sin());
        let (up, inward) = (
            Vec3::new(-phi.sin(), 0.0, phi.cos()),
            Vec3::new(-phi.cos(), 0.0, -phi.sin()),
        );
        for off in [0.05, 0.5, 0.9] {
            let sin: f64 = off / 5.0;
            let got = read(at, up * f64::sqrt(1.0 - sin * sin) + inward * sin, -5.0);
            assert!(
                matches!(got, Ok(SpanVerdict::NoInterior)),
                "the start {off}ε off the sphere: {got:?}"
            );
        }
    }

    /// **The spline reading reads a joined end through the trim**
    /// ([`super::spline_cross`], [`super::spline_verdict`]): a brick's top
    /// face, and a cubic that leaves `0.5ε` above its plane and crosses it
    /// `20K·ε` along, then dives into the brick. Started well inside the
    /// face, the crossing is the start's and the span reads no interior.
    /// Started `18K·ε` outside the face's edge at `x = 0`, the crossing is
    /// still the start's (C5's end rule), and the cubic passes over the edge
    /// between the start, off the face, and its zero, inside: it meets the
    /// edge there. Its mirror, the zero `2K·ε` outside the edge, is
    /// [`a_joined_ends_searched_root_past_the_trim_reads_the_edge`].
    /// Red where the reading passes every end meeting by (`NoInterior`), and
    /// where the root is split at its own place.
    #[test]
    fn the_spline_count_reads_a_joined_end_through_the_trim() {
        use geom_core::spline::KnotVector;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (zero, k) = (band.zero(), band.k());
        let body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let top = crate::test_support_fixtures::face_facing(&body, 1.0);
        let plane = body.face(top).unwrap().surface().unwrap().clone();
        let along = 20.0 * k * zero;
        let slope = 0.5 * zero / along;
        let read = |x0: f64| {
            let knots =
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
            let heights = [0.5 * zero, 0.5 * zero - slope / 3.0, -0.5, -0.5];
            let control = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0]
                .into_iter()
                .zip(heights)
                .map(|(x, h)| Point3::new(x0 + x, 0.5, 1.0 + h))
                .collect();
            let net = geom::NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap();
            let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
            let x = crate::Body::<f64>::new();
            let edge = (
                &x,
                crate::boolean::Operand::A,
                crate::entity::EdgeKey::default(),
            );
            let answer = super::spline_cross(
                edge,
                (top, &plane),
                (&carrier, Some(&net), net.domain()),
                crate::boolean::EdgeCarrierSite::PlanarCrossing,
                band,
            )
            .unwrap_or_else(|e| panic!("from {x0}: {e:?}"));
            super::spline_verdict(
                edge,
                (&body, top, &plane),
                (&carrier, net.domain(), super::EdgeEnds::unnamed()),
                answer,
                band,
                &super::AskedReading::raise,
            )
            .map(|read| (read.verdict, read.refusal))
        };
        let inside = read(0.3);
        assert!(
            matches!(inside, Ok((SpanVerdict::NoInterior, None))),
            "started inside the face, the crossing is the start's and none is inside: {inside:?}"
        );
        let x0 = -18.0 * k * zero;
        // The oracle: the cubic's height, `x = x0 + s`, bisected for its
        // zero on the Bernstein form of the control heights.
        let height = |s: f64| {
            let h = [0.5 * zero, 0.5 * zero - slope / 3.0, -0.5, -0.5];
            let r = 1.0 - s;
            h[0] * r * r * r + 3.0 * h[1] * s * r * r + 3.0 * h[2] * s * s * r + h[3] * s * s * s
        };
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if height(mid) > 0.0 {
                lo = mid
            } else {
                hi = mid
            }
        }
        let crossing = x0 + lo;
        assert!(
            crossing > 0.0,
            "the oracle's crossing is inside the face: {crossing}"
        );
        assert!(
            crossing < 40.0 * k * zero,
            "and within the run's own length of the edge: {crossing}"
        );
        let across = read(x0);
        assert!(
            matches!(&across, Ok((read, None)) if at_the_edge(read, zero)),
            "started outside the edge, the cubic meets it on the way to its zero {crossing}: \
             {across:?}"
        );
    }

    /// [`joined_cubic_read`]'s verdict, failing loud on a refusal.
    fn joined_cubic_verdict<T: geom_core::Real>(
        read: Result<(SpanVerdict<T>, Option<BooleanError>), BooleanError>,
    ) -> SpanVerdict<T> {
        match read {
            Ok((verdict, None)) => verdict,
            Ok((_, Some(e))) | Err(e) => panic!("refused: {e:?}"),
        }
    }

    /// A spline verdict and the refusal it carries, as the offset row reads it.
    type R1Read = (SpanVerdict<f64>, Option<BooleanError>);

    /// Review r1 (delta): [`the_spline_count_reads_a_joined_end_through_the_trim`]'s
    /// cubic and brick, both moved `y` metres along the world's `y`. The
    /// geometry is the same: the cubic starts `18K·ε` outside the top
    /// face's edge at `x = 0`, on the plane within its zero, and its own
    /// zero stands `2K·ε` inside the edge. Its verdict, or its refusal.
    fn r1_joined_cubic_at(x0: f64, y: f64) -> (f64, Result<R1Read, BooleanError>) {
        use geom_core::spline::KnotVector;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (zero, k) = (band.zero(), band.k());
        let body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (y, y + 1.0), (0.0, 1.0), tol);
        let top = crate::test_support_fixtures::face_facing(&body, 1.0);
        let plane = body.face(top).unwrap().surface().unwrap().clone();
        let slope = 0.5 * zero / (20.0 * k * zero);
        let heights = [0.5 * zero, 0.5 * zero - slope / 3.0, -0.5, -0.5];
        let height = |s: f64| {
            let r = 1.0 - s;
            heights[0] * r * r * r
                + 3.0 * heights[1] * s * r * r
                + 3.0 * heights[2] * s * s * r
                + heights[3] * s * s * s
        };
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if height(mid) > 0.0 {
                lo = mid
            } else {
                hi = mid
            }
        }
        let crossing = x0 + lo;
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let control = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0]
            .into_iter()
            .zip(heights)
            .map(|(x, h)| Point3::new(x0 + x, y + 0.5, 1.0 + h))
            .collect();
        let net = geom::NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
        let x = crate::Body::<f64>::new();
        let edge = (
            &x,
            crate::boolean::Operand::A,
            crate::entity::EdgeKey::default(),
        );
        let answer = match super::spline_cross(
            edge,
            (top, &plane),
            (&carrier, Some(&net), net.domain()),
            crate::boolean::EdgeCarrierSite::PlanarCrossing,
            band,
        ) {
            Ok(answer) => answer,
            Err(e) => return (crossing, Err(e)),
        };
        (
            crossing,
            super::spline_verdict(
                edge,
                (&body, top, &plane),
                (&carrier, net.domain(), super::EdgeEnds::unnamed()),
                answer,
                band,
                &super::AskedReading::raise,
            )
            .map(|read| (read.verdict, read.refusal)),
        )
    }

    /// **Review r1 (delta): a joined end read through the trim keeps its
    /// pierce wherever the part stands.** The row above, with the brick
    /// and the cubic moved along `y`: the model's crossing is the same
    /// place on the same face, `2K·ε` inside its edge, at every offset, so
    /// every offset meets that edge on the way there, or refuses. An answer of no
    /// interior is the crossing lost.
    #[test]
    fn r1_a_joined_end_through_the_trim_keeps_its_pierce_wherever_the_part_stands() {
        let band = Band::linear(Tol::witness()).unwrap();
        let mut lost = Vec::new();
        for y in [0.0, 1.0, 3.0, 10.0, 100.0, 400.0] {
            let (crossing, read) = r1_joined_cubic_at(-18.0 * band.escalate(), y);
            println!("R1TRIM|y={y}|crossing={crossing:e}|{read:?}");
            let kept = match &read {
                Ok((read @ SpanVerdict::Pierce { .. }, None)) => at_the_edge(read, band.zero()),
                // A typed refusal is honest.
                Ok((_, Some(_))) | Err(_) => true,
                Ok(_) => false,
            };
            if !kept {
                lost.push(format!("y = {y}: {read:?}"));
            }
        }
        assert!(lost.is_empty(), "the pierce is lost: {lost:#?}");
    }

    /// **A joined root whose every candidate lies inside the face is the
    /// end's, wherever the part stands**: the same cubic started `30K·ε` inside
    /// the face's edge, its zero farther in. Moved along `y`, its root is
    /// proposed on a bracket of two scalars or on one that keeps the end.
    ///
    /// Red where the bracket is read against the trim: one that holds the end
    /// is on no one piece of the run, and refuses.
    #[test]
    fn a_joined_root_inside_the_face_is_the_ends_wherever_the_part_stands() {
        let from = 30.0 * Band::linear(Tol::witness()).unwrap().escalate();
        for y in [0.0, 1.0, 3.0, 100.0, 450.0] {
            let (crossing, read) = r1_joined_cubic_at(from, y);
            assert!(
                matches!(read, Ok((SpanVerdict::NoInterior, None))),
                "y = {y}, the zero at {crossing:e}: {read:?}"
            );
        }
    }

    /// The spline reading of the cubic of
    /// [`the_spline_count_reads_a_joined_end_through_the_trim`] against the
    /// brick's top face, started at `x0` and run along `dir` (`±1` in `x`),
    /// every datum lifted by `lift`: its verdict, with its refusal beside
    /// it.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a test row's generic reader,
    // built at f64 and Dual64, calling spline_verdict
    fn joined_cubic_read<T: geom_core::Bounds + crate::props::AtRestPolicy>(
        x0: f64,
        dir: f64,
        lift: &dyn Fn(f64) -> T,
    ) -> Result<(SpanVerdict<T>, Option<BooleanError>), BooleanError> {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (zero, k) = (band.zero(), band.k());
        let body =
            crate::test_support_fixtures::brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        // The top face's key, read off the same brick built at `f64`:
        // one construction, one arena order.
        let top = crate::test_support_fixtures::face_facing(
            &crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
            1.0,
        );
        let plane = body.face(top).unwrap().surface().unwrap().clone();
        let slope = 0.5 * zero / (20.0 * k * zero);
        let knots =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap();
        let heights = [0.5 * zero, 0.5 * zero - slope / 3.0, -0.5, -0.5];
        let control = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0]
            .into_iter()
            .zip(heights)
            .map(|(x, h)| Point3::new(x0 + dir * x, 0.5, 1.0 + h))
            .collect();
        let net = geom::NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap();
        let carrier =
            geom::Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Stated(lift));
        let geom::Curve3::Nurbs(net) = &carrier else {
            unreachable!("a spline maps to a spline")
        };
        let params = (lift(0.0), lift(1.0));
        let x = crate::Body::<T>::new();
        let edge = (
            &x,
            crate::boolean::Operand::A,
            crate::entity::EdgeKey::default(),
        );
        let answer = super::spline_cross(
            edge,
            (top, &plane),
            (&carrier, Some(net), params),
            crate::boolean::EdgeCarrierSite::PlanarCrossing,
            band,
        )
        .unwrap_or_else(|e| panic!("from {x0}: {e:?}"));
        super::spline_verdict(
            edge,
            (&body, top, &plane),
            (&carrier, params, super::EdgeEnds::unnamed()),
            answer,
            band,
            &super::AskedReading::raise,
        )
        .map(|read| (read.verdict, read.refusal))
    }

    /// The cubic of [`joined_cubic_read`] from `x0` along `dir` meets the
    /// face's edge, at `f64` and at `Dual64` at one value.
    fn both_read_the_edge(x0: f64, dir: f64) {
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        let base = joined_cubic_verdict(joined_cubic_read::<f64>(x0, dir, &|x| x));
        let dual = |x: f64| geom_core::Dual64::constant(x);
        let lifted = joined_cubic_verdict(joined_cubic_read(x0, dir, &dual));
        assert!(
            at_the_edge(&base, zero) && at_the_edge(&lifted, zero),
            "the edge's meeting: {base:?} {lifted:?}"
        );
        let (SpanVerdict::Pierce { t, .. }, SpanVerdict::Pierce { t: at_dual, .. }) =
            (&base, &lifted)
        else {
            unreachable!("both are crossings on the edge")
        };
        assert_eq!(
            t.to_bits(),
            geom_core::Real::without_tangent(*at_dual).to_bits()
        );
    }

    /// **A joined end's searched root reads at a dual as at its base
    /// build** ([`super::face_reading::on_the_run`]'s door): the
    /// fixture of [`the_spline_count_reads_a_joined_end_through_the_trim`]
    /// at `Dual64`, every datum a constant. The cubic's crossing is the
    /// composite's, a proposal, which nothing stores: from outside the edge
    /// the cubic is split where it meets the edge, at the value its base
    /// build splits it at.
    #[test]
    fn a_joined_ends_searched_root_reads_at_a_dual_as_its_base_build() {
        let band = Band::linear(Tol::witness()).unwrap();
        let x0 = -18.0 * band.escalate();
        let dual = |x: f64| geom_core::Dual64::constant(x);
        let inside = joined_cubic_verdict(joined_cubic_read(0.3, 1.0, &dual));
        assert!(
            matches!(inside, SpanVerdict::NoInterior),
            "at a dual, started inside the face, none is inside: {inside:?}"
        );
        both_read_the_edge(x0, 1.0);
    }

    /// **A joined end's searched root past the trim reads the edge
    /// between**: the cubic of
    /// [`the_spline_count_reads_a_joined_end_through_the_trim`]
    /// run the other way, started inside the face's edge at `x = 0` so
    /// that its own zero lies `2K·ε` past the edge, off the face: that
    /// row's mirror. The start is placed from the crossing an oracle finds,
    /// bisecting the cubic's Bernstein heights: the crossing stands about
    /// `√(ε/3)` along the cubic, not a fixed multiple of `ε`. The cubic
    /// passes over the edge within the band on the way to its zero, and
    /// meets it there, at `f64` and at `Dual64` alike. Red where the root's
    /// side of the edge decides (`NoInterior`).
    #[test]
    fn a_joined_ends_searched_root_past_the_trim_reads_the_edge() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (zero, k) = (band.zero(), band.k());
        // The oracle: the cubic's height along its parameter `s`, bisected
        // for its zero on the Bernstein form of the control heights.
        let slope = 0.5 * zero / (20.0 * k * zero);
        let h = [0.5 * zero, 0.5 * zero - slope / 3.0, -0.5, -0.5];
        let height = |s: f64| {
            let r = 1.0 - s;
            h[0] * r * r * r + 3.0 * h[1] * s * r * r + 3.0 * h[2] * s * s * r + h[3] * s * s * s
        };
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if height(mid) > 0.0 {
                lo = mid
            } else {
                hi = mid
            }
        }
        let x0 = lo - 2.0 * band.escalate();
        assert!(
            x0 > 2.0 * band.escalate(),
            "the start is inside the face, clear of its edge: {x0}"
        );
        both_read_the_edge(x0, -1.0);
    }

    /// How a line reads against a brick's top face, whose edge stands at
    /// `x = 0` with the face past it: it starts `high` zero bands over the
    /// face's plane at `x = from` zero bands and crosses the plane at
    /// `x = root`, or, where `root` is `from`, starts on it and heads
    /// `toward` at a sine of `10⁻²`.
    fn over_the_edge(
        from: f64,
        root: f64,
        high: f64,
        toward: f64,
    ) -> Result<SpanVerdict<f64>, BooleanError> {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let zero = band.zero();
        let body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let top = crate::test_support_fixtures::face_facing(&body, 1.0);
        let plane = body.face(top).unwrap().surface().unwrap().clone();
        let sin = if root == from {
            0.01
        } else {
            high / (root - from).abs()
        };
        let d = Vec3::new(toward * f64::sqrt(1.0 - sin * sin), 0.0, -sin);
        let start = Point3::new(from * zero, 0.5, 1.0 + high * zero);
        let line = geom::Curve3::line(start, geom_core::UnitVec3::along(d));
        wall_crossing(
            &body,
            top,
            crate::boolean::Operand::B,
            &plane,
            &line,
            0.0,
            0.5,
            super::EdgeEnds::unnamed(),
            band,
            &super::door_escalates,
        )
    }

    /// **Where a line passes over the face's edge on the run that joins its
    /// crossing of the plane to its start, it meets the edge there** (C5's
    /// crossing-side clause), whichever side of the edge the two stand on,
    /// and with the crossing in the edge's own window too.
    ///
    /// Past the crossing no edge is read: the start has the crossing, by its
    /// run or its chord
    /// (`work/splice/a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface.md`).
    ///
    /// Red, one orientation or the other, where the root's side of the edge
    /// decides; red past the crossing where the whole stretch is read.
    #[test]
    fn a_joined_run_over_the_faces_edge_meets_it_in_either_orientation() {
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        let mut wrong = Vec::new();
        for (what, from, root, high, toward, met) in [
            ("into the face", -180.0, 20.0, 0.5, 1.0, true),
            ("out of it", 180.0, -20.0, 0.5, -1.0, true),
            (
                "the crossing 3ε over, from outside",
                -180.0,
                3.0,
                0.5,
                1.0,
                true,
            ),
            (
                "the crossing 3ε short, from outside",
                -180.0,
                -3.0,
                0.5,
                1.0,
                true,
            ),
            (
                "the crossing 3ε over, from inside",
                180.0,
                -3.0,
                0.5,
                -1.0,
                true,
            ),
            (
                "the crossing 3ε short, from inside",
                180.0,
                3.0,
                0.5,
                -1.0,
                true,
            ),
            ("into it past the crossing", -100.0, -50.0, 0.5, 1.0, false),
            ("out of it past the crossing", 100.0, 50.0, 0.5, -1.0, false),
            (
                "the start the crossing, outside",
                -40.0,
                -40.0,
                0.0,
                1.0,
                false,
            ),
            (
                "the start the crossing, inside",
                40.0,
                40.0,
                0.0,
                -1.0,
                false,
            ),
        ] {
            let got = over_the_edge(from, root, high, toward);
            let right = match &got {
                Ok(SpanVerdict::NoInterior) => !met,
                Ok(read) => met && at_the_edge(read, zero),
                Err(_) => false,
            };
            if !right {
                wrong.push(format!("{what}: {got:?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **And at every scalar**: the row above's line, and the same line stated
    /// as a cubic, read at `f64`, at `Dual64` and at `Interval`. Each is split
    /// at the edge, into the face and out of it, and with the edge past the
    /// crossing none is.
    ///
    /// Red, at one scalar or more, where the run is read by a value that the
    /// scalar does not hold.
    #[test]
    fn a_joined_run_over_the_faces_edge_reads_alike_at_every_scalar() {
        use geom_core::{Dual64, Interval, Real as _};
        // bounds: driver — a test row's generic reader, built at each scalar, calling wall_crossing
        fn read<T>(line: &geom::Curve3<f64>, to: f64, lift: &dyn Fn(f64) -> T) -> SpanVerdict<T>
        where
            T: geom_core::Bounds
                + crate::props::AtRestPolicy
                + geom_brep::curve_face::StoresCrossing,
        {
            let tol = Tol::witness();
            let unit = ((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
            let brick = crate::test_support_fixtures::brick::<T>(unit.0, unit.1, unit.2, tol);
            let top = crate::test_support_fixtures::face_facing(
                &crate::test_support_fixtures::brick::<f64>(unit.0, unit.1, unit.2, tol),
                1.0,
            );
            let plane = brick.face(top).unwrap().surface().unwrap().clone();
            let line = line.fixture_at(geom_core::lift::Stated(lift));
            wall_crossing(
                &brick,
                top,
                crate::boolean::Operand::B,
                &plane,
                &line,
                lift(0.0),
                lift(to),
                super::EdgeEnds::unnamed(),
                Band::linear(tol).unwrap(),
                &super::door_escalates,
            )
            .unwrap()
        }
        fn split_at<T: geom_core::Real>(read: &SpanVerdict<T>) -> Option<T> {
            match read {
                SpanVerdict::Pierce {
                    p,
                    at: super::StandsOn::OnEdge(..),
                    ..
                } => Some(p.x),
                SpanVerdict::NoInterior => None,
                other => panic!("neither the edge nor nothing: {other:?}"),
            }
        }
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        for (from, root, met) in [
            (180.0, -20.0, true),
            (-180.0, 20.0, true),
            (100.0, 50.0, false),
            (-100.0, -50.0, false),
        ] {
            let (run, length): (f64, f64) = (root - from, 0.3);
            let sin = 0.5 / run.abs();
            let d = Vec3::new(run.signum() * f64::sqrt(1.0 - sin * sin), 0.0, -sin);
            let start = Point3::new(from * zero, 0.5, 1.0 + 0.5 * zero);
            let line = geom::Curve3::line(start, geom_core::UnitVec3::along(d));
            let knots = geom_core::spline::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                3,
            )
            .unwrap();
            let net = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].map(|s| start + d * (s * length));
            let net = geom::NurbsCurve3::new(knots, net.to_vec(), vec![1.0; 4]).unwrap();
            let cubic = geom::Curve3::Nurbs(std::sync::Arc::new(net));
            for (what, curve, to) in [("line", &line, length), ("cubic", &cubic, 1.0)] {
                let base = split_at(&read::<f64>(curve, to, &|x| x));
                let dual = split_at(&read::<Dual64>(curve, to, &|x| Dual64::constant(x)));
                let boxed = split_at(&read::<Interval>(curve, to, &|x| {
                    Interval::from_bounds(x, x)
                }));
                let at = [
                    base,
                    dual.map(|x| x.without_tangent()),
                    boxed.map(geom_core::interval::certified_hi),
                ];
                assert!(
                    at.iter()
                        .all(|x| x.is_some() == met && x.is_none_or(|x| x.abs() < 0.1 * zero)),
                    "{what}, {from} to {root}: {at:?}"
                );
            }
        }
    }

    /// **A corner that a joined run passes in the band's gap is not passed by
    /// for a side it meets farther on**: a line over a brick's top face, from
    /// `60ε` before the corner to its crossing of the plane past the side
    /// `x = 0`, which it meets `100ε` along from the corner. It passes the
    /// corner at `5ε`, and refuses: the piece back to the start would be read
    /// against no corner. Passing it at some `45ε`, it meets the side.
    ///
    /// Red where the nearest place read is taken whatever stands before it.
    #[test]
    fn a_corner_in_the_gap_before_the_side_a_joined_run_meets_refuses() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let zero = band.zero();
        let body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let top = crate::test_support_fixtures::face_facing(&body, 1.0);
        let plane = body.face(top).unwrap().surface().unwrap().clone();
        let read = |slope: f64| {
            let at =
                |y: f64, z: f64| Point3::new(slope * (y - 100.0) * zero, y * zero, 1.0 + z * zero);
            let start = at(-60.0, 0.5);
            let d = (at(140.0, 0.0) - start).normalize();
            let line = geom::Curve3::line(start, geom_core::UnitVec3::along(d));
            wall_crossing(
                &body,
                top,
                crate::boolean::Operand::B,
                &plane,
                &line,
                0.0,
                0.5,
                super::EdgeEnds::unnamed(),
                band,
                &super::door_escalates,
            )
        };
        let near = read(0.05);
        assert!(
            matches!(near, Err(BooleanError::Escalated(..))),
            "5ε from the corner: {near:?}"
        );
        let clear = read(0.5);
        assert!(
            matches!(&clear, Ok(at) if at_the_edge(at, zero)),
            "clear of it: {clear:?}"
        );
    }

    /// **A side met just past the root does not get in the root's way**: a line
    /// over a brick's top face at 0.3 rad to its side `x = 0`, outside it, whose
    /// crossing of the plane, `50ε` along from its start, stands `6ε` from the
    /// side in the plane. It meets the side farther on, still within the band
    /// of the plane, and the start has the crossing.
    ///
    /// Red where the line is read against the side on the run alone, which ends
    /// in the band's gap of it.
    #[test]
    fn a_side_met_just_past_the_root_does_not_get_in_its_way() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let zero = band.zero();
        let body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let top = crate::test_support_fixtures::face_facing(&body, 1.0);
        let plane = body.face(top).unwrap().surface().unwrap().clone();
        let (sin, cos) = 0.3_f64.sin_cos();
        let root = Point3::new(-6.0 * zero, 0.3, 1.0);
        let start = root + Vec3::new(-50.0 * sin, -50.0 * cos, 0.5) * zero;
        let line = geom::Curve3::line(start, geom_core::UnitVec3::along(root - start));
        let got = wall_crossing(
            &body,
            top,
            crate::boolean::Operand::B,
            &plane,
            &line,
            0.0,
            0.3,
            super::EdgeEnds::unnamed(),
            band,
            &super::door_escalates,
        );
        assert!(matches!(got, Ok(SpanVerdict::NoInterior)), "{got:?}");
    }

    /// **An edge with both ends on a wall meets the face's side it passes over
    /// beside one of them**: a chord of the unit wall 20 mm long, at a sine of
    /// `10⁻²` to it. It starts half a zero band outside the wall, `20ε` inside
    /// the side of the sheet at azimuth `1.3`, and its line crosses the wall
    /// some `50ε` on, past that side. Red where an edge with both ends on the
    /// carrier has no event but at them, and where the face's boundary on such
    /// an edge is refused.
    #[test]
    fn a_chord_of_a_wall_meets_the_side_it_passes_over_beside_its_end() {
        use crate::test_support_fixtures as fixtures;
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        let mut wall = crate::Body::<f64>::new();
        let frame = fixtures::CylFrame::canonical(1.0);
        let sheet = fixtures::cyl_wall_sheet(&mut wall, frame, (0.1, 1.3), (0.0, 1.0), tol);
        let on = |u: f64| (u.cos(), u.sin());
        let (near, out) = (1.3 - 20.0 * zero, 1.0 + 0.5 * zero);
        let prism = fixtures::prism_z::<f64>(
            &[
                (near.cos() * out, near.sin() * out),
                on(near + 0.02),
                (0.0, 0.0),
            ],
            0.5,
            0.75,
            tol,
        );
        let (p, q) = (prism.bottom[0], prism.bottom[1]);
        let edge = |of: [crate::VertexKey; 2]| {
            let ends = |k| crate::query::edge_ends(&prism.body, k);
            let mut found = prism.body.edges().map(|(k, _)| k).filter(|&k| {
                let (u, v) = ends(k);
                of == [u, v] || of == [v, u]
            });
            found.next().unwrap()
        };
        let chord = prism.body.proven_edge(edge([p, q]));
        let got = super::curved_face_arm(
            &prism.body,
            &mut wall,
            crate::boolean::Operand::A,
            chord,
            sheet,
            &crate::boolean::GluedPairs::default(),
            &mut super::ContactAcc::default(),
            Band::linear(tol).unwrap(),
            tol,
        );
        let Ok(super::CurvedEvent::Pierce {
            p,
            at: super::StandsOn::OnEdge(..),
            ..
        }) = got
        else {
            panic!("the sheet's side: {got:?}");
        };
        let side = Point3::new(on(1.3).0, on(1.3).1, 0.5);
        assert!((p - side).norm() < zero, "at the side: {p:?}");
    }

    /// How `edge`, `length` of its parameter long, reads against `body`'s top
    /// face, on the plane `z = over` as the face's surface.
    fn against_the_top(
        body: &crate::Body<f64>,
        over: f64,
        (edge, length): (&geom::Curve3<f64>, f64),
    ) -> Result<SpanVerdict<f64>, BooleanError> {
        let band = Band::linear(Tol::witness()).unwrap();
        let top = crate::test_support_fixtures::face_facing(body, 1.0);
        let up = Vec3::new(0.0, 0.0, 1.0);
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, over), up, Vec3::unit_x()),
        };
        wall_crossing(
            body,
            top,
            crate::boolean::Operand::B,
            &plane,
            edge,
            0.0,
            length,
            super::EdgeEnds::unnamed(),
            band,
            &super::door_escalates,
        )
    }

    /// The line from `start` along `d`, stated as a cubic `0.3` long.
    fn as_a_cubic(start: Point3<f64>, d: Vec3<f64>) -> geom::Curve3<f64> {
        let ends = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        let knots = geom_core::spline::KnotVector::clamped(ends, 3).unwrap();
        let net = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].map(|s| start + d.normalize() * (s * 0.3));
        let net = geom::NurbsCurve3::new(knots, net.to_vec(), vec![1.0; 4]).unwrap();
        geom::Curve3::Nurbs(std::sync::Arc::new(net))
    }

    /// **A side that the boundary pass cannot read against a joined run is met
    /// where the run comes closest to it**: straight lines stated as cubics,
    /// over a wedge's slanted sides. The pass leaves both open, a cubic's piece
    /// of a few hundred `ε` beside a line.
    ///
    /// Red where the search is left out, and where the side found is read for
    /// a nearer meeting all the way to the place, whose band it is in.
    #[test]
    fn a_side_the_pass_leaves_open_is_met_by_a_joined_run() {
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        // The wedge's sides, as angles from its corner at the origin, and the
        // cubic's start in zero bands.
        let sides = [-1.1528_f64, -0.2306];
        let from = (123.085, -80.802);
        let far = sides.map(|a| (0.5 * a.cos(), 0.5 * a.sin()));
        let wedge = [(0.0, 0.0), far[0], far[1]];
        let body = crate::test_support_fixtures::prism_z::<f64>(&wedge, 0.0, 1.0, tol).body;
        let start = Point3::new(from.0 * zero, from.1 * zero, 1.0 - 0.5 * zero);
        let mut wrong = Vec::new();
        for (heading, root) in [(2.387, 195.8), (2.35, 195.8), (2.43, 170.0), (2.387, 150.0)] {
            let (x, y) = (f64::cos(heading), f64::sin(heading));
            // How far along it crosses each side.
            let met = sides
                .map(|a| (from.1 * a.cos() - from.0 * a.sin()) / (x * a.sin() - y * a.cos()))
                .into_iter()
                .filter(|&s| s > 0.0)
                .fold(f64::INFINITY, f64::min);
            let edge = as_a_cubic(start, Vec3::new(x, y, 0.5 / root));
            let got = against_the_top(&body, 1.0, (&edge, 1.0));
            let right = matches!(
                got,
                Ok(SpanVerdict::Pierce { p, at: super::StandsOn::OnEdge(..), .. })
                    if ((p - start).norm() - met * zero).abs() < 1.5 * zero
            );
            if !right {
                wrong.push(format!("{heading}, {root}, at {met}: {got:?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Two sides that a joined run meets within the band's gap of each other
    /// refuse**: a line across a sharp corner of a face, `4.8ε` wide there.
    /// Its piece from the nearer side on would start in the gap of the other.
    ///
    /// Red where either is taken: taking the farther passes the nearer by.
    #[test]
    fn two_sides_a_joined_run_meets_in_the_gap_of_each_other_refuse() {
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        for flip in [false, true] {
            // The corner is at the origin, and the line crosses it 24 zero
            // bands along.
            let (x, y) = (1.0, 0.1);
            let mut wedge = vec![(0.0, 0.0), (x, -y), (x, y)];
            if flip {
                wedge.rotate_left(1);
            }
            let body = crate::test_support_fixtures::prism_z::<f64>(&wedge, 0.0, 1.0, tol).body;
            let start = Point3::new(24.0 * zero, -120.0 * zero, 1.0 + 0.5 * zero);
            let d = Vec3::new(0.0, 1.0, -0.5 / 170.0).normalize();
            let line = geom::Curve3::line(start, geom_core::UnitVec3::along(d));
            let got = against_the_top(&body, 1.0, (&line, 0.3));
            assert!(
                matches!(got, Err(BooleanError::Escalated(..))),
                "{flip}: {got:?}"
            );
        }
    }

    /// **A run whose end stands in the gap of a side is refused in that
    /// vertex's words**: the line above a brick's top starts `5ε` from the side
    /// `x = 0`, inside it or outside, and crosses the plane `60ε` along. Read
    /// either way along, the refusal names the end that is in the gap, and its
    /// margin is that end's distance.
    ///
    /// Red where the refusal is the side's meeting or the crossing's.
    #[test]
    fn a_run_whose_end_is_in_the_gap_of_a_side_names_that_end() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let zero = band.zero();
        let unit = (0.0, 1.0);
        let brick = crate::test_support_fixtures::brick::<f64>(unit, unit, unit, tol);
        let top = crate::test_support_fixtures::face_facing(&brick, 1.0);
        let plane = brick.face(top).unwrap().surface().unwrap().clone();
        let mut two = brick.vertices().map(|(v, _)| v);
        let vertices = [two.next().unwrap(), two.next().unwrap()];
        for (from, toward) in [(-5.0, 1.0), (5.0, -1.0)] {
            for back in [false, true] {
                let near = Point3::new(from * zero, 0.5, 1.0 + 0.5 * zero);
                let far = near + Vec3::new(toward, 0.0, -0.5 / 60.0) * 0.3;
                let (start, stop) = if back { (far, near) } else { (near, far) };
                let along = stop - start;
                let line = geom::Curve3::line(start, geom_core::UnitVec3::along(along));
                let named = super::EdgeEnds::of(
                    crate::boolean::Operand::A,
                    (top, super::VertexFaceRead::Plane),
                    vertices,
                );
                let got = wall_crossing(
                    &brick,
                    top,
                    crate::boolean::Operand::B,
                    &plane,
                    &line,
                    0.0,
                    along.norm(),
                    named,
                    band,
                    &super::door_escalates,
                );
                let Err(BooleanError::Escalated(asked)) = got else {
                    panic!("{from}, {back}: {got:?}");
                };
                let crate::boolean::BooleanDecision::EdgeEnd(at) = asked.decision() else {
                    panic!("{from}, {back}: {asked:?}");
                };
                let diag = asked.reading();
                assert_eq!(at.vertex, vertices[usize::from(back)], "{from}, {back}");
                let margin = geom_core::test_support::upper(diag.margin);
                assert!(
                    (margin.abs() - 5.0 * zero).abs() < 0.1 * zero,
                    "{from}, {back}: {diag:?}"
                );
            }
        }
    }

    /// **A side met where the span is not shown to stay on the surface to it
    /// refuses**: a line that starts `0.75ε` over its face's plane, crosses it
    /// `5ε` along, and comes to the face's side at `13ε`, in the gap of the
    /// crossing. The side stands `0.9ε` under the plane, as a boundary may,
    /// and the line, `1.2ε` under it there, within the band of the side.
    ///
    /// Red where such a side is left out: the line is read as meeting the face
    /// at its start alone.
    #[test]
    fn a_side_met_as_the_line_leaves_the_surface_refuses() {
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        let unit = (0.0, 1.0);
        let brick = crate::test_support_fixtures::brick::<f64>(unit, unit, unit, tol);
        let over = 1.0 + 0.9 * zero;
        let slope = 0.15_f64;
        for toward in [1.0, -1.0] {
            let d = Vec3::new(toward, 0.0, -slope).normalize();
            let start = Point3::new(-13.0 * zero * d.x, 0.5, over + 5.0 * slope * zero);
            let line = geom::Curve3::line(start, geom_core::UnitVec3::along(d));
            let got = against_the_top(&brick, over, (&line, 0.3));
            assert!(
                matches!(got, Err(BooleanError::Escalated(..))),
                "{toward}: {got:?}"
            );
        }
    }

    /// **Of two edges a joined run passes over, it meets the nearest to the
    /// end**: a brick `60ε` across, and a line that starts `180ε` outside its
    /// top face and crosses the plane `20ε` past the face's other side. The
    /// rest of the line is read again from there. Red where two places refuse,
    /// as they do a crossing strictly inside the span.
    #[test]
    fn a_joined_run_over_two_edges_meets_the_nearest() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let zero = band.zero();
        let body = crate::test_support_fixtures::brick::<f64>(
            (0.0, 60.0 * zero),
            (0.0, 1.0),
            (0.0, 1.0),
            tol,
        );
        let top = crate::test_support_fixtures::face_facing(&body, 1.0);
        let plane = body.face(top).unwrap().surface().unwrap().clone();
        let sin = 0.5 / 260.0;
        for toward in [1.0, -1.0] {
            let d = Vec3::new(toward * f64::sqrt(1.0 - sin * sin), 0.0, -sin);
            let near = if toward > 0.0 { 0.0 } else { 60.0 * zero };
            let line = geom::Curve3::line(
                Point3::new(near - toward * 180.0 * zero, 0.5, 1.0 + 0.5 * zero),
                geom_core::UnitVec3::along(d),
            );
            let got = wall_crossing(
                &body,
                top,
                crate::boolean::Operand::B,
                &plane,
                &line,
                0.0,
                0.5,
                super::EdgeEnds::unnamed(),
                band,
                &super::door_escalates,
            );
            let Ok(SpanVerdict::Pierce {
                p,
                at: super::StandsOn::OnEdge(..),
                ..
            }) = got
            else {
                panic!("{toward}: {got:?}");
            };
            assert!((p.x - near).abs() < 0.1 * zero, "{toward}: {p:?}");
        }
    }
}

/// **A span-end window that carries its root is still a refusal to the
/// lanes' readers**: the segment `(-1, 0, 0) → (0, 0, 0)` on `[0, 1]`
/// against the plane `x = −3ε` holds one crossing three ε inside its end,
/// whose chord to the end is in the band's gap. The crossing table's
/// window there carries the root for a reader that asks for it (the
/// corner's `plane_spline_root`), and [`inside_crossings`] reads what it
/// always read: no crossing inside, and not every one.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod beside_end_rows {
    #[test]
    fn a_carried_end_window_reads_as_a_refusal_to_the_lanes() {
        use geom::{Curve3, NurbsCurve3, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::{Band, Point3, Tol, Vec3};
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let segment = NurbsCurve3::new(
            geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
            vec![Point3::new(-1.0, 0.0, 0.0), Point3::origin()],
            vec![geom_core::Real::one(); 2],
        )
        .unwrap();
        let carrier = Curve3::Nurbs(std::sync::Arc::new(segment));
        let band = Band::linear(Tol::witness()).unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(-3.0 * band.zero(), 0.0, 0.0),
                Vec3::unit_x(),
                Vec3::unit_y(),
            ),
        };
        let span = geom_brep::curve_pair::Span::new(&carrier, (0.0, 1.0));
        let answer = geom_brep::curve_face::cross(&span, &plane, band);
        assert!(
            matches!(&answer, Err(r) if r.beside_ends.len() == 1),
            "the window carries the root: {answer:?}"
        );
        assert_eq!(
            super::inside_crossings(&answer),
            (0, false),
            "the lanes' reader sees no crossing inside, and an incomplete answer"
        );
    }
}

#[cfg(test)]
#[path = "spline_blame_rows.rs"]
mod spline_blame_rows;

#[cfg(test)]
#[path = "crossing_review_a.rs"]
mod crossing_review_a;

#[cfg(test)]
#[path = "piece_held_rows.rs"]
mod piece_held_rows;

#[cfg(test)]
#[path = "locus_landing_rows.rs"]
mod locus_landing_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod keeps_off_a_screw_rows {
    use geom_core::{Band, Point3, Tol};

    use super::faces_against_a_screw;

    /// **An edge is dismissed by a face that it lies on and that is clear of
    /// the wall, and by nothing else.** Of a block that a wall runs into, the
    /// faces at its far side and its top are clear of the wall, and the edges
    /// of those two are dismissed. Its other edges are read. *Red where* a face that the wall crosses, or that is
    /// square to its axis, dismisses an edge.
    #[test]
    fn a_face_clear_of_the_wall_dismisses_its_edges_and_no_other_does() {
        let tol = Tol::witness();
        let eps = tol.eps();
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let wall = crate::test_support_fixtures::screw_wall(0.125, tol);
        let wall = wall.described().unwrap();
        let (x, y, z) = ((0.0625, 0.375), (-0.0625, 0.0625), (0.09375, 0.625));
        let block = crate::test_support_fixtures::brick::<f64>(x, y, z, tol);
        let mut dismissed = 0;
        for (edge, _) in block.edges() {
            let (a, b) = block.edge_vertices(edge).unwrap();
            let [a, b] = [a, b].map(|v| crate::readback::vertex_point(&block, v).unwrap());
            let both = |x: fn(&Point3<f64>) -> f64, at: f64| x(&a) == at && x(&b) == at;
            let clear = both(|p| p.x, x.1) || both(|p| p.z, z.1);
            let off = faces_against_a_screw((&block, edge), wall, band).is_none();
            assert_eq!(off, clear, "{a:?} to {b:?}");
            dismissed += usize::from(off);
        }
        assert_eq!(dismissed, 7, "four edges of each face, and one of both");
    }
}
