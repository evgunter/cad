//! Paired null-edge insertion (Programs 15.11/15.12 motion, F9/F12).
//!
//! Surviving records — each a section-polygon edge germ with one In and
//! one Out code per side — are paired **consecutively in the lead's
//! walk order** (the book's consumption): by sector entry, and round
//! the sector within one entry, never by the other solid's entry. The
//! **lead** is the solid whose vertex other crossing pairs share, A's
//! where neither is ([`pairing_leads`]).
//!
//! **The start takes the kept side.** The codes alternate round the
//! vertex, so either start pairs the corner; the pairing starts where
//! the lead's runs lie on the side the op keeps of it ([`start_pairs`]),
//! two survivors included, so no plan reads the records' order.
//! A kept arc is a stretch of one cone of the result, so each null edge
//! joins germs of one cone, which the join's one-site rim lane needs to
//! close a rim. The op enters only there, and it is the fact the result
//! is selected by. The codes read are op-free nowhere they matter: at
//! coincident faces `recl` already codes the sectors by the op
//! (Eq. 15.3).
//!
//! **A blocked pair takes the other start.** At a vertex other crossing
//! pairs share, a run must hold no other pair's cut, or its mint would
//! move a half-edge another pair's plan read. One operand's curves at a
//! point are disjoint curves, but not the boundaries of disjoint disks:
//! a vertex's link may lie inside the region another's bounds (a void
//! reaching the boundary at the point, nested cones). So a pair whose
//! kept-side runs hold another pair's cuts takes its other start, and
//! the pairs at one vertex choose together, the fewest off the kept side
//! ([`reconcile_shared`]); on every pose measured that is each pair
//! blocked against the others' kept starts, and choosing together
//! guards a clearance that reads another pair's run (a strut nesting in
//! a strut). Where no choice is clear the vertex refuses
//! [`super::BooleanError::SharedVertexCrossings`], typed: a pair's curve
//! with other curves on both of its sides (three nested cones of one
//! operand at an apex, a shell beside a separate piece), which needs
//! the vertex's chords placed as one non-crossing family.
//!
//! Each pair mints one null edge in each solid spanning an orbit run
//! between its two germs: in the lead the run that holds no third germ
//! in its walk order, in the other solid the same where the pair is
//! adjacent in its walk, and otherwise the run that holds other pairs'
//! runs whole ([`run_holders`]), with:
//!
//! - **F9 attributes as data**: the run's side (the shared code between
//!   the paired records) decides the minted copy's side —
//!   `NewVertexSide::Below` for an In-run (below ≙ IN), `Above` for an
//!   Out-run — derived from the F3 chain, never a he1/he2 slot.
//! - **Explicit cross-body correspondence keys**
//!   ([`super::NullEdgePairRecord`]): the A-edge and B-edge of a pair
//!   are tied by key, never by array position (`ssortnulledges` is
//!   engineered out).
//! - **The 15.11 consecutive-pairing invariant, GUARDED (F12)**: the
//!   book consumes surviving records two at a time and never argues
//!   what lead-consecutive pairs are in the other solid for > 2
//!   crossings. Each solid's link round its vertex is a simple closed
//!   curve, and the lead's runs of one start, all on one side of the
//!   other solid, are disjoint arcs of one disk the other solid's link
//!   bounds, so the pairs cannot cross in the other solid's walk order. At four crossings that makes each pair
//!   adjacent there too. At six or more a pair may hold another's germs
//!   between its own either way round the other vertex (a nested
//!   matching): its run there then holds the other pair's run, which
//!   mints at its copy ([`run_holders`]). We check both halves: no two
//!   pairs cross in either solid's walk order, and the run-side codes
//!   agree at both ends (`r.own_start_code == r'.own_end_code` per
//!   solid). Violation ⇒ typed [`super::BooleanError::PairingMismatch`]
//!   — fail-loud, never a mis-joined seam.
//!
//! Run extraction: walking the array forward (array order follows the
//! orbit), an entry is entered across its END bound and left across its
//! START ([`walks_after`]), so a germ in entry `k` transitions that
//! entry's codes `end → start`. The run from germ r to germ r′ enters
//! entries `r.own+1 ..= r′.own`, and the end bounds it crosses that are
//! real edges (`end_edge`, not a subdivision twin's bisector) form the
//! `mev_null` fan ([`run_fan`]). An empty fan (both germs in one entry,
//! or in two twins of one physical sector) is the strut, dangling inside
//! that physical sector ([`mint_run`]).
//!
//! **Plan, then mint.** [`plan_null_pairs`] takes every reading a
//! pair's null edges need (codes, pairing, germ cells and directions,
//! each run's direction) and [`mint_plans`] mints from the plan without
//! reading the orbit's geometry again. The reduction plans every vertex
//! pair before it mints any: one vertex can sit in several pairs (an
//! operand whose own contact left several vertices at one point pairs
//! each with the other operand's vertex there), and a mint moves its
//! vertex's orbit. Where several crossing pairs cut one vertex, no
//! pair's run holds another pair's cut ([`reconcile_shared`]), so no
//! mint moves a half-edge another pair's plan read, unless one strut's
//! segment holds another's whole: the inner then hangs at the outer's
//! tip ([`holds_whole`]). Wherever several
//! null edges cut one vertex, several pairs' or one pair's crossing it
//! more than twice, struts mint before any fan, an outer before its
//! inner, each spliced past those hung earlier at its vertex at a lower
//! germ ([`strut_anchor`]). A run that runs of its own pair hold, as
//! arcs of its walk ([`run_holders`], [`arc_holders`]), mints after
//! them, at the copy the innermost fan among them took its germs to.

use geom_core::ladder::{Answering, Climb, Rung, climb, climb_any_found};
use geom_core::scalar_map::MapScalar as _;
use geom_core::{Band, Decide, Margin, NonzeroSign, Sign, Vec3};

use super::sectors::{BoolSector, Leaned, PairRecord, leaned};
use super::{
    BoolNullEdgeRecord, BooleanError, BooleanOp, NullEdgePairRecord, Operand, PairSite, SideCode,
    VvContact,
};
use super::{BooleanDecision, Coincide, DeclarationRead, SelfCheck};
use crate::body::{Body, WALKS_CLOSE};
use crate::contact::GlueClass;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::live::{Proven, linked, proven};
use crate::null::NewVertexSide;

geom_core::decisions! {
    /// Where a cut edge is inserted about a vertex.
    pub enum InsertRead {
        /// A bound has moved off the ray.
        MovedRay,
        /// An edge's flanker lies flush.
        BesideFlush,
        /// Which of two cuts on one ruling comes first.
        SharedCutOrder,
        /// Which way two of the other solid's faces turn at the edge between
        /// them.
        EdgeTurn,
        /// Two crossing sectors' planes meet in a line, read again at a
        /// longer lever than the pair search read it at.
        GermLine,
        /// A pair's run holds another pair's cut, nested in it or crossing it,
        /// asked of every run at the vertex together.
        CutHeld,
    }
}

impl super::refusal_routes::OneQuestion for InsertRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::MovedRay
            | Self::BesideFlush
            | Self::SharedCutOrder
            | Self::EdgeTurn
            | Self::CutHeld => {
                BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot)
            }
            Self::GermLine => BooleanDecision::SelfCheck(SelfCheck::GermLine),
        }
    }
}

/// Output of one vertex-pair insertion.
#[derive(Debug)]
pub(super) struct InsertOut<T: geom_core::Real> {
    /// Minted edges, both operands.
    pub edges: Vec<BoolNullEdgeRecord<T>>,
    /// The correspondence pairs.
    pub pairs: Vec<NullEdgePairRecord>,
}

/// One vertex pair through the reduction's own path: plan, reconcile,
/// mint (module docs).
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn insert_null_pairs<T: crate::props::AtRestPolicy>(
    a_body: &mut Body<T>,
    b_body: &mut Body<T>,
    contact: VvContact,
    a_sectors: &[BoolSector<T>],
    b_sectors: &[BoolSector<T>],
    records: &[PairRecord],
    raw: &[PairRecord],
    declared: &super::GluedPairs<T>,
    contacts: &super::ReductionContacts,
    op: BooleanOp,
    band: Band,
) -> Result<InsertOut<T>, BooleanError> {
    let mut plans = [plan_null_pairs(
        a_body,
        b_body,
        contact,
        a_sectors,
        b_sectors,
        records,
        raw,
        declared,
        contacts,
        op,
        Operand::A,
        band,
    )?];
    let orbits = [(a_sectors, b_sectors)];
    reconcile_shared(&mut plans, &orbits, band)?;
    mint_plans(a_body, b_body, &plans, &orbits, band)
}

/// One solid's side of a planned null edge: the germs it runs between,
/// in the order its run is walked.
#[derive(Clone, Copy, Debug)]
pub(super) struct SideRun<T: geom_core::Real> {
    /// The germ the run leaves from.
    from: Germ<T>,
    /// The germ that closes the run.
    to: Germ<T>,
    /// Whether `from` is the pair's second germ ([`mint_directed`]'s
    /// slot alignment reads it).
    swapped: bool,
    /// Whether another null edge cuts the same vertex: another run of
    /// its own pair's (a pair crossing more than twice), or another
    /// crossing pair's ([`reconcile_shared`]). A strut then splices among
    /// the struts hung there by their lower germs ([`strut_anchor`]),
    /// before any fan moves the corner. `reconcile_shared` checks a run
    /// against other pairs' cuts only: a pair's own runs are disjoint,
    /// or one holds another whole ([`Self::held`]).
    shared: bool,
    /// Where the runs of its own plan hold this one ([`run_holders`]): a
    /// pair nested in the other solid's walk order, or one inside a
    /// strut spelled for a run crossing every real edge.
    held: Option<Held>,
}

/// How a run's own plan holds it, read at the plan off its solid's
/// walk ([`run_holders`]).
#[derive(Clone, Copy, Debug)]
struct Held {
    /// How many of the plan's runs hold it: it mints after each.
    depth: usize,
    /// The run that holds it directly (an index into
    /// [`NullPlan::runs`]).
    holder: usize,
    /// The innermost of them that is a fan (an index into
    /// [`NullPlan::runs`]): that fan's mint carried this run's germs to
    /// its copy, where this run mints. `None`: only struts hold it, and
    /// it mints at the plan's own vertex.
    fan: Option<usize>,
    /// Whether the run that holds it directly is a strut: it then hangs
    /// at that strut's tip, which [`mint_directed`] finds by the
    /// geometry ([`holds_whole`]) and checks against this.
    by_strut: bool,
}

/// One vertex pair's two sector arrays, A's and B's.
pub(super) type Orbits<'a, T> = (&'a [BoolSector<T>], &'a [BoolSector<T>]);

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// While [`with_vertex_pairs_reversed`] runs: how many reductions
    /// inside [`ops_under_test`] took, in reverse, vertex pairs two of
    /// which cross at one vertex.
    static REVERSED: core::cell::Cell<Option<usize>> = const { core::cell::Cell::new(None) };
    /// Whether [`ops_under_test`] is running.
    static UNDER_TEST: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Puts a thread-local back as it was when dropped, so a panic inside
/// the scope that set it cannot leak the setting into the thread's next
/// test.
#[cfg(any(test, feature = "test-support"))]
struct Restore<V: Copy + 'static> {
    cell: &'static std::thread::LocalKey<core::cell::Cell<V>>,
    prior: V,
}

#[cfg(any(test, feature = "test-support"))]
impl<V: Copy + 'static> Drop for Restore<V> {
    fn drop(&mut self) {
        self.cell.set(self.prior);
    }
}

/// Runs `f` with every reduction on this thread taking its vertex pairs
/// in reverse order, and each pair's records too ([`pairs_reversed`]),
/// and returns how many reductions inside [`ops_under_test`] held two
/// crossing pairs at one vertex: what the results must not depend on.
#[cfg(any(test, feature = "test-support"))]
pub(in crate::boolean) fn with_vertex_pairs_reversed<R>(f: impl FnOnce() -> R) -> (R, usize) {
    let _restore = Restore {
        cell: &REVERSED,
        prior: REVERSED.replace(Some(0)),
    };
    let out = f();
    (out, REVERSED.get().unwrap_or(0))
}

/// Runs `f` as the ops a row tests, apart from the booleans that built
/// their operands: [`with_vertex_pairs_reversed`] counts only these.
#[cfg(any(test, feature = "test-support"))]
pub(in crate::boolean) fn ops_under_test<R>(f: impl FnOnce() -> R) -> R {
    let _restore = Restore {
        cell: &UNDER_TEST,
        prior: UNDER_TEST.replace(true),
    };
    f()
}

/// Whether this thread's reductions take their vertex pairs and each
/// pair's records in reverse ([`with_vertex_pairs_reversed`]).
#[cfg(any(test, feature = "test-support"))]
fn pairs_reversed() -> bool {
    REVERSED.get().is_some()
}

/// Whether this thread's reductions take their vertex pairs and each
/// pair's records in reverse: never, outside tests.
#[cfg(not(any(test, feature = "test-support")))]
const fn pairs_reversed() -> bool {
    false
}

/// Reverses `plans` and `orbits` inside [`with_vertex_pairs_reversed`].
#[cfg(any(test, feature = "test-support"))]
pub(super) fn reverse_when_asked<T: geom_core::Real>(
    plans: &mut [NullPlan<T>],
    orbits: &mut [Orbits<'_, T>],
) {
    let Some(n) = REVERSED.get() else {
        return;
    };
    plans.reverse();
    orbits.reverse();
    let crossing: Vec<VvContact> = plans
        .iter()
        .filter(|p| !p.runs.is_empty())
        .map(|p| p.contact)
        .collect();
    let shared = crossing
        .iter()
        .enumerate()
        .any(|(i, c)| crossing[i + 1..].iter().any(|d| d.a == c.a || d.b == c.b));
    REVERSED.set(Some(n + usize::from(shared && UNDER_TEST.get())));
}

/// A cut in a vertex's orbit: its sector entry, its direction, and,
/// where it runs along an edge of the other solid, that edge's
/// flankers ([`flankers_of`]), which place it beside the edge
/// ([`beside_order`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Cut<T: geom_core::Real> {
    entry: usize,
    line: Leaned<T>,
    beside: Option<[Vec3<T>; 2]>,
    /// The line edges bounding the other solid's sector the cut's germ was
    /// read in ([`far_edges`]).
    far: FarEdges<T>,
}

/// The line edges that bound a sector of the other solid, each where its
/// side of the cut's sector's plane is decided ([`far_edges`]).
#[derive(Clone, Copy, Debug)]
struct FarEdges<T: geom_core::Real> {
    /// The one behind the sector's start bound.
    start: Option<FarEdge<T>>,
    /// The one behind its end bound.
    end: Option<FarEdge<T>>,
}

impl<T: geom_core::Real> FarEdges<T> {
    /// No edge read.
    const NONE: Self = Self {
        start: None,
        end: None,
    };
}

/// A line edge of the other solid bounding the plane sector a germ was
/// read in, off the plane sector the germ's cut lies in ([`edge_order`]).
#[derive(Clone, Copy, Debug)]
struct FarEdge<T: geom_core::Real> {
    /// Its half-edge at the vertex.
    he: HalfEdgeKey,
    /// Its direction from the vertex.
    dir: Vec3<T>,
    /// Its side of the cut's sector's plane, never `On`.
    side: SideCode,
    /// Its sector's outward normal.
    normal: Vec3<T>,
}

impl<T: geom_core::Real> Cut<T> {
    /// A cut along `line` in entry `entry` that runs along no edge of
    /// the other solid: the rows' spelling of one (every minter's cut is
    /// read off its germ's cells).
    #[cfg(test)]
    pub(super) fn beside_none(entry: usize, line: Leaned<T>) -> Self {
        Self {
            entry,
            line,
            beside: None,
            far: FarEdges::NONE,
        }
    }

    /// The two cuts' flankers where the orbit's reading of a tie
    /// ([`CutOrder::Tied`], [`beside_order`]) can read them at all: both
    /// run beside an edge of the other solid. The one gate on that
    /// reading.
    fn tie_flankers(self, other: Self) -> Option<[[Vec3<T>; 2]; 2]> {
        Some([self.beside?, other.beside?])
    }

    /// The other solid's edge that bounds both cuts' sectors there, as the
    /// start of `self`'s and the end of `other`'s.
    fn edge_to(self, other: Self) -> Option<[FarEdge<T>; 2]> {
        let (own, theirs) = (self.far.start?, other.far.end?);
        (own.he == theirs.he && own.side == theirs.side).then_some([own, theirs])
    }

    /// Whether an edge of the other solid lies between the two cuts'
    /// germs' sectors ([`edge_order`]).
    fn across_an_edge(self, other: Self) -> bool {
        self.edge_to(other)
            .or_else(|| other.edge_to(self))
            .is_some()
    }
}

/// What the mints so far left at shared vertices
/// ([`reconcile_shared`]).
#[derive(Debug)]
pub(super) struct Hung<T: geom_core::Real> {
    /// Each strut hung at a shared vertex.
    struts: Vec<HungStrut<T>>,
    /// Each end of every null edge minted there: whether it is the
    /// below (In) end.
    ends: Vec<(Operand, VertexKey, bool)>,
}

/// A strut minted at a shared vertex.
#[derive(Debug)]
struct HungStrut<T: geom_core::Real> {
    operand: Operand,
    /// The shared vertex whose orbit its germs were read in.
    root: VertexKey,
    /// The vertex it hangs at: `root`, or the tip of the strut whose
    /// segment holds its own ([`nests`]).
    vertex: VertexKey,
    /// Its null half that starts at `vertex`; it ends at the tip.
    half: HalfEdgeKey,
    /// Its segment ([`segment`]).
    segment: Segment<T>,
    /// Whether `half` faces its lower germ.
    half_faces_lower: bool,
}

impl<T: geom_core::Real> Default for Hung<T> {
    fn default() -> Self {
        Self {
            struts: Vec::new(),
            ends: Vec::new(),
        }
    }
}

/// **Whether a moved record's ray still names its germ's ray**
/// ([`PairRecord::ray`]): the ray is a ray of the original pair's line
/// `m = n_a × n_b`, and the moved pair's line `m′` holds the same germ,
/// so it carries over where `m′` points along `m` (their cosine, levered
/// at the moved A sector's reach, decided positive, `InsertRead::MovedRay`).
/// Where that is not decided the record refuses as the sectors'
/// coincidence, rather than carry a ray it cannot vouch for. A record
/// with no ray carries none.
///
/// # Errors
///
/// [`BooleanError::VertexPairAtConeApex`] where a moved sector is a fan
/// of a cone's apex; the sectors' coincidence where `m′` is not decided
/// along `m`.
fn moved_ray<T: geom_brep::ScalarLanes>(
    r: &PairRecord,
    moved: &PairRecord,
    (a, b): (&[BoolSector<T>], &[BoolSector<T>]),
    band: Band,
) -> Result<(), BooleanError> {
    if r.ray.is_none() {
        return Ok(());
    }
    let line = |i: usize, j: usize| -> Result<Vec3<T>, BooleanError> {
        let n_a = a[i].plane(super::Operand::A)?.vec();
        let n_b = b[j].plane(super::Operand::B)?.vec();
        Ok(n_a.cross(n_b).normalize())
    };
    let (m, m_moved) = (line(r.a, r.b)?, line(moved.a, moved.b)?);
    geom_core::k_stats::decide_positive(
        InsertRead::MovedRay,
        Margin::levered(m.dot(m_moved), a[moved.a].span()),
        band,
    )
    .map_err(BooleanError::from)
}

/// **The record of a germ tangent to a bound of its sector**, read in
/// the sector across that bound where its locus names that sector's
/// face. The bound is the one `raw` reads On, so it is the moved
/// sector's bound too, and the moved pair's own codes
/// ([`super::sectors::pair_codes`]) read On there; everywhere else they
/// must read what the record carries, which is checked. Any other
/// record, and one whose neighbour across the bound is not the locus's
/// face, is returned as it is.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where a moved pair's own
/// codes off the On bound differ from the record's, and the escalation
/// of a code read in band.
fn across_tangent<T: geom_brep::ScalarLanes>(
    r: PairRecord,
    raw: &PairRecord,
    loci: (super::Locus, super::Locus),
    (a, b): (&[BoolSector<T>], &[BoolSector<T>]),
    touch: impl Fn(FaceKey, FaceKey) -> Option<super::sectors::TangentTouch<T>>,
    band: Band,
) -> Result<PairRecord, BooleanError> {
    let across = |sectors: &[BoolSector<T>], i: usize, read: (SideCode, SideCode), locus| {
        let super::Locus::InFace(f) = locus else {
            return i;
        };
        if sectors[i].face == f {
            return i;
        }
        let n = sectors.len();
        let k = match read {
            (SideCode::On, _) => (i + 1) % n,
            (_, SideCode::On) => (i + n - 1) % n,
            _ => return i,
        };
        if sectors[k].face == f { k } else { i }
    };
    let moved = PairRecord {
        a: across(a, r.a, raw.sa, loci.0),
        b: across(b, r.b, raw.sb, loci.1),
        ..r
    };
    if (moved.a, moved.b) == (r.a, r.b) {
        return Ok(moved);
    }
    let (fa, fb) = super::sectors::pair_codes(
        &a[moved.a],
        &b[moved.b],
        touch(a[moved.a].face, b[moved.b].face),
        band,
    )?;
    let stands = |kept: (SideCode, SideCode), fresh: (SideCode, SideCode)| {
        [(kept.0, fresh.0), (kept.1, fresh.1)]
            .into_iter()
            .all(|(k, f)| f == SideCode::On || k == f)
    };
    if stands(moved.sa, fa) && stands(moved.sb, fb) {
        moved_ray(&r, &moved, (a, b), band)?;
        Ok(moved)
    } else {
        Err(BooleanError::ClassificationInvariant {
            what: "a germ moved across a tangent bound reads other crossing codes in the sector \
                   across it",
        })
    }
}

/// The null edges of one vertex pair, every reading taken: what
/// [`mint_plans`] mints without reading the orbit's geometry again.
#[derive(Clone, Debug)]
pub(super) struct NullPlan<T: geom_core::Real> {
    /// The vertex pair.
    pub contact: VvContact,
    /// One `[A, B]` run per null-edge pair, in its lead's walk order:
    /// the start whose runs lie on the side the op keeps of the lead
    /// ([`start_pairs`]), or the other start where [`reconcile_shared`]
    /// takes it.
    runs: Vec<[SideRun<T>; 2]>,
    /// The other start's runs, which [`reconcile_shared`] swaps in for a
    /// pair whose kept-side runs at a shared vertex are blocked.
    other: Vec<[SideRun<T>; 2]>,
}

/// Validates codes, pairs survivors and reads every germ's cells and
/// direction and each run's direction (module docs), touching neither
/// body.
#[allow(clippy::too_many_arguments)]
pub(super) fn plan_null_pairs<T: crate::props::AtRestPolicy>(
    a_body: &Body<T>,
    b_body: &Body<T>,
    contact: VvContact,
    a_sectors: &[BoolSector<T>],
    b_sectors: &[BoolSector<T>],
    records: &[PairRecord],
    raw: &[PairRecord],
    declared: &super::GluedPairs<T>,
    contacts: &super::ReductionContacts,
    op: BooleanOp,
    lead: Operand,
    band: Band,
) -> Result<NullPlan<T>, BooleanError> {
    let (mut survivors, mut raw): (Vec<&PairRecord>, Vec<&PairRecord>) = records
        .iter()
        .zip(raw)
        .filter(|(r, _)| r.survives())
        .unzip();
    if pairs_reversed() {
        survivors.reverse();
        raw.reverse();
    }
    let mut plan = NullPlan {
        contact,
        runs: Vec::new(),
        other: Vec::new(),
    };
    if survivors.is_empty() {
        return Ok(plan); // touching without crossing: 3′ contact only
    }
    // Beside a touch that abstains, a bound is held `On` as an interim, which
    // can mark a crossing that is not there. An odd count shows one such
    // reading. An even count is taken as read, and is not proven right
    // (`work/heldrecords/a-zero-run-bound-holds-on-where-its-reader-cannot-reach-the-neighbouring-cell.md`):
    // where it leaves loose ends on the touch's faces alone, the join refuses
    // by the same name.
    if !survivors.len().is_multiple_of(2) {
        let touch = |fa, fb| declared.touch(Operand::A, fa, Operand::B, fb);
        if let Some(faces) =
            super::sectors::abstaining_touches(a_sectors, b_sectors, touch, band).next()
        {
            return Err(BooleanError::TouchEndsBesideEdge { faces });
        }
        return Err(BooleanError::ClassificationInvariant {
            what: "odd number of surviving crossing records at a vertex pair",
        });
    }
    for r in &survivors {
        let clean = |c: (SideCode, SideCode)| {
            (c.0 == SideCode::In && c.1 == SideCode::Out)
                || (c.0 == SideCode::Out && c.1 == SideCode::In)
        };
        if !clean(r.sa) || !clean(r.sb) {
            return Err(BooleanError::ClassificationInvariant {
                what: "surviving record without one In and one Out code per side",
            });
        }
    }
    // Every germ's cells are read before the first mint moves an orbit.
    let loci = survivors
        .iter()
        .zip(&raw)
        .map(|(r, w)| {
            super::sectors::germ_loci(
                super::sectors::GermSide {
                    body: a_body,
                    operand: Operand::A,
                    site: contact.a,
                    sector: &a_sectors[r.a],
                    read: w.sa,
                },
                super::sectors::GermSide {
                    body: b_body,
                    operand: Operand::B,
                    site: contact.b,
                    sector: &b_sectors[r.b],
                    read: w.sb,
                },
                contacts,
                declared,
                band,
            )
        })
        .collect::<Result<Vec<_>, BooleanError>>()?;
    // A germ only tangent to a bound of its sector lies in the face
    // across that bound ([`super::sectors::germ_loci`]): it is that
    // face's germ, so it is minted in the sector across the bound.
    let survivors: Vec<PairRecord> = survivors
        .iter()
        .zip(&raw)
        .zip(&loci)
        .map(|((&&r, w), &l)| {
            across_tangent(
                r,
                w,
                l,
                (a_sectors, b_sectors),
                |fa, fb| declared.touch(Operand::A, fa, Operand::B, fb),
                band,
            )
        })
        .collect::<Result<_, _>>()?;
    // A germ along an edge runs along it: its two flankers may be
    // coplanar (an edge-edge germ is the pair of the two solids' own
    // fold flankers) or tangent (a germ only tangent to the other
    // solid's edge), so the planes' intersection is not its direction;
    // the bound read On is, the A flanker's where both solids hold the
    // edge.
    let on_bound = |s: &BoolSector<T>, read: (SideCode, SideCode)| {
        let bound = if read.0 == SideCode::On {
            s.start
        } else {
            s.end
        };
        Leaned::upright(bound.normalize())
    };
    let dirs = survivors
        .iter()
        .enumerate()
        .map(|(i, r)| match loci[i] {
            (super::Locus::OnEdge(_), _) => Ok(on_bound(&a_sectors[r.a], raw[i].sa)),
            (_, super::Locus::OnEdge(_)) => Ok(on_bound(&b_sectors[r.b], raw[i].sb)),
            _ => record_germ_dir(
                (a_body, contact.a),
                (b_body, contact.b),
                (&a_sectors[r.a], r.sa),
                (&b_sectors[r.b], r.sb),
                r.ray,
                declared,
                band,
            ),
        })
        .collect::<Result<Vec<_>, BooleanError>>()?;
    // Each germ's branch, decided once, at the A site. At a cone's apex
    // on a plane through it that cuts the cone in two generators, the
    // apex is the node of the pair's section (C5): a germ leaving it
    // rides the arc the node lists along its direction, as the pierce at
    // the apex reads it (`vtxfac`, `node::apex_arc`), since the site, the
    // node, names no arc.
    let site = a_body.resolve_vertex_point(contact.a, Proven);
    let branches = survivors
        .iter()
        .zip(&loci)
        .zip(&dirs)
        .map(|((r, &l), dir)| {
            let pair = ((a_body, a_sectors[r.a].face), (b_body, b_sectors[r.b].face));
            if super::vtxfac::apex_line_pair(&declared.sections, pair)
                && let Some(node) = super::node::apex_node(&declared.sections, pair, site, band)?
            {
                let arm = a_sectors[r.a].arm.min(b_sectors[r.b].arm);
                return super::node::apex_arc(
                    node,
                    dir.dir.map(geom_core::Real::without_tangent),
                    arm.projected(),
                    band,
                )
                .map(|(branch, _)| branch);
            }
            super::join::germ_branch(
                &declared.sections,
                pair.0,
                pair.1,
                l,
                (site, dir.dir.map(geom_core::Real::without_tangent)),
                band,
            )
        })
        .collect::<Result<Vec<_>, BooleanError>>()?;
    // Each survivor's cut in each solid's walk. A germ along an edge of
    // one solid lies, in the other solid's walk, beside that edge, where
    // the edge's flanker flush with the walk's sector lies
    // ([`beside_order`]): A's walk reads B's edges' flankers, and B's
    // walk A's.
    let cuts = |entry: fn(&PairRecord) -> usize,
                on_edge: fn(&(super::Locus, super::Locus)) -> bool,
                walked: &[BoolSector<T>],
                edge_sectors: &[BoolSector<T>],
                read: fn(&PairRecord) -> (usize, (SideCode, SideCode))| {
        survivors
            .iter()
            .zip(&raw)
            .zip(&loci)
            .zip(&dirs)
            .map(|(((r, w), l), &line)| {
                let (k, codes) = read(w);
                Cut {
                    entry: entry(r),
                    line,
                    beside: on_edge(l)
                        .then(|| flankers_of(edge_sectors, k, codes))
                        .flatten(),
                    // A germ minted across a tangent bound lies in another
                    // sector than its codes were read in, and an edge-edge
                    // germ's codes are no bound's side of the plane.
                    far: if read(r).0 == k && !w.membership {
                        far_edges(&walked[entry(r)], edge_sectors, k, codes)
                    } else {
                        FarEdges::NONE
                    },
                }
            })
            .collect::<Vec<_>>()
    };
    let a_cuts = cuts(
        |r| r.a,
        |l| matches!(l.1, super::Locus::OnEdge(_)),
        a_sectors,
        b_sectors,
        |r| (r.b, r.sb),
    );
    let b_cuts = cuts(
        |r| r.b,
        |l| matches!(l.0, super::Locus::OnEdge(_)),
        b_sectors,
        a_sectors,
        |r| (r.a, r.sa),
    );
    // Each solid's walk order of the survivors ([`walk_order`]). Two
    // survivors pair with each other and run either way round, so only
    // more need one.
    let n = survivors.len();
    let (a_order, b_order) = if n > 2 {
        (
            walk_order(a_sectors, &a_cuts, band)?,
            walk_order(b_sectors, &b_cuts, band)?,
        )
    } else {
        ((0..n).collect(), (0..n).collect())
    };
    let positions = |order: &[usize]| {
        let mut pos = vec![0; n];
        for (p, &i) in order.iter().enumerate() {
            pos[i] = p;
        }
        pos
    };
    let (a_pos, b_pos) = (positions(&a_order), positions(&b_order));
    let order = match lead {
        Operand::A => &a_order,
        Operand::B => &b_order,
    };
    let forward = |i: usize| match lead {
        Operand::A => survivors[i].sa.0,
        Operand::B => survivors[i].sb.0,
    };
    // Which way round each solid runs each pair: its walk order's
    // ([`walk_run`]), in the lead the run that holds no third germ, in
    // the other solid the same where the pair is adjacent in its walk,
    // and otherwise the run that holds other pairs' runs whole; then
    // spelled as the strut its reverse is where that way crosses every
    // real edge ([`spelled_reversed`]).
    let spelled =
        |sectors: &[BoolSector<T>], cuts: &[Cut<T>], pos: &[usize], (i0, i1): (usize, usize)| {
            let swapped = walk_run(n, pos[i0], pos[i1]).unwrap_or(false);
            let (from, to) = if swapped { (i1, i0) } else { (i0, i1) };
            Ok::<_, BooleanError>(
                swapped != spelled_reversed(sectors, cuts[from].entry, cuts[to].entry)?,
            )
        };
    let kept = super::finish::kept_side(op, lead);
    // The runs of the kept start, or of the other. Two survivors pair
    // with each other, and the start says which way round their run
    // goes: from the germ whose forward run lies on the start's side.
    let runs_on = |other: bool| -> Result<Vec<[SideRun<T>; 2]>, BooleanError> {
        let side = if other { kept.opposite() } else { kept };
        let pairs = start_pairs(order, forward, side);
        let swapped = pairs
            .iter()
            .map(|&p| {
                Ok([
                    spelled(a_sectors, &a_cuts, &a_pos, p)?,
                    spelled(b_sectors, &b_cuts, &b_pos, p)?,
                ])
            })
            .collect::<Result<Vec<[bool; 2]>, BooleanError>>()?;
        let shared = pairs.len() > 1;
        let mut runs = Vec::with_capacity(pairs.len());
        for (&(i0, i1), &[a_swapped, b_swapped]) in pairs.iter().zip(&swapped) {
            let (r0, r1) = (survivors[i0], survivors[i1]);
            let g0_faces = ((a_sectors[r0.a].face, b_sectors[r0.b].face), loci[i0]);
            let g1_faces = ((a_sectors[r1.a].face, b_sectors[r1.b].face), loci[i1]);
            // The run-side agreement guard runs against whichever
            // direction is chosen.
            let side = |swapped: bool, g0: Germ<T>, g1: Germ<T>| SideRun {
                shared,
                ..SideRun::directed(g0, g1, swapped)
            };
            runs.push([
                side(
                    a_swapped,
                    Germ::new(a_cuts[i0], r0.sa, g0_faces, branches[i0]),
                    Germ::new(a_cuts[i1], r1.sa, g1_faces, branches[i1]),
                ),
                side(
                    b_swapped,
                    Germ::new(b_cuts[i0], r0.sb, g0_faces, branches[i0]),
                    Germ::new(b_cuts[i1], r1.sb, g1_faces, branches[i1]),
                ),
            ]);
        }
        // F12 guard 1, in each solid: the pairs do not cross in its walk
        // order ([`run_holders`]), checked for every pair before the
        // first mint.
        for (slot, (sectors, pos)) in [(a_sectors, &a_pos), (b_sectors, &b_pos)]
            .into_iter()
            .enumerate()
        {
            let ways: Vec<bool> = swapped.iter().map(|s| s[slot]).collect();
            let holders = run_holders(&pairs, pos, &ways).map_err(|refusal| match refusal {
                ArcRefusal::Crossing => BooleanError::PairingMismatch {
                    a_vertex: contact.a,
                    b_vertex: contact.b,
                },
                ArcRefusal::Cover => BooleanError::ClassificationInvariant {
                    what: "two runs of a plan read from its walk's first entry cover the walk",
                },
            })?;
            let strut = runs
                .iter()
                .map(|r| is_strut(sectors, r[slot].from.cut.entry, r[slot].to.cut.entry))
                .collect::<Result<Vec<bool>, BooleanError>>()?;
            for (r, held) in runs.iter_mut().zip(held_by(&holders, &strut)) {
                r[slot].held = held;
            }
        }
        Ok(runs)
    };
    plan.runs = runs_on(false)?;
    plan.other = runs_on(true)?;
    Ok(plan)
}

/// Each run's [`Held`] from its innermost `holders` in its plan
/// ([`arc_holders`]) and whether each run is a strut: the chain of runs
/// that hold it, innermost first, gives its depth, the innermost fan
/// among them and whether the innermost is a strut.
fn held_by(holders: &[Option<usize>], strut: &[bool]) -> Vec<Option<Held>> {
    (0..holders.len())
        .map(|k| {
            let chain: Vec<usize> = std::iter::successors(holders[k], |&h| holders[h]).collect();
            chain.first().map(|&h| Held {
                depth: chain.len(),
                holder: h,
                fan: chain.iter().copied().find(|&h| !strut[h]),
                by_strut: strut[h],
            })
        })
        .collect()
}

/// **The pairs of one start**: the survivors paired consecutively in
/// the lead's walk `order` ([`pairing_leads`]), each pair from the germ
/// whose forward run, on side `forward(germ)`, lies on `side`. The codes
/// alternate round the vertex, so either side pairs the corner, and
/// every one of the lead's runs then lies on `side`.
fn start_pairs(
    order: &[usize],
    forward: impl Fn(usize) -> SideCode,
    side: SideCode,
) -> Vec<(usize, usize)> {
    let mut order = order.to_vec();
    if order.first().is_some_and(|&i| forward(i) != side) {
        order.rotate_left(1);
    }
    order.chunks(2).map(|c| (c[0], c[1])).collect()
}

/// **Which solid leads each vertex pair's pairing** ([`start_pairs`]):
/// the one whose vertex other crossing pairs share, A's where neither
/// is. `crossing[i]` says whether `contacts[i]` crosses at all. Where
/// both vertices are shared [`reconcile_shared`] refuses, and A leads.
pub(super) fn pairing_leads(contacts: &[VvContact], crossing: &[bool]) -> Vec<Operand> {
    let shared = |i: usize, same: fn(VvContact, VvContact) -> bool| {
        (0..contacts.len()).any(|j| j != i && crossing[j] && same(contacts[i], contacts[j]))
    };
    (0..contacts.len())
        .map(|i| {
            let b_only =
                crossing[i] && shared(i, |c, d| c.b == d.b) && !shared(i, |c, d| c.a == d.a);
            if b_only { Operand::B } else { Operand::A }
        })
        .collect()
}

/// Which way round a solid runs the null edge between the survivors at
/// walk positions `p0` and `p1` of `n`: `Some(false)` forward from
/// `p0`, `Some(true)` forward from `p1`, the one each follows the other
/// from; `None` where either way holds no third germ (two survivors).
/// Neither cyclically adjacent: no run between them is one.
fn run_order(n: usize, p0: usize, p1: usize) -> Option<Option<bool>> {
    match ((p0 + 1) % n == p1, (p1 + 1) % n == p0) {
        (true, true) => Some(None),
        (true, false) => Some(Some(false)),
        (false, true) => Some(Some(true)),
        (false, false) => None,
    }
}

/// **Which way round a solid runs the pair at its walk positions `p0`
/// and `p1` of `n`**, for both solids and every survivor count: as
/// [`run_order`] says where the two are adjacent, so the run holds no
/// third germ, `None` where either way does (two survivors); else
/// forward from the earlier position to the later, so the run is an
/// interval of the walk order ([`run_holders`]).
fn walk_run(n: usize, p0: usize, p1: usize) -> Option<bool> {
    run_order(n, p0, p1).unwrap_or(Some(p1 < p0))
}

/// **The run of its own plan that holds each run, in one solid's
/// walk**: `pos` is each survivor's position in that walk, and
/// `swapped` whether each pair's run there leaves from its second germ.
/// Each pair joins the ends of one of the lead's runs ([`start_pairs`]),
/// all on one side of the other solid, so they are disjoint arcs of the
/// lead's link inside one of the two disks the other solid's link
/// bounds on the sphere round the vertex, and the pairs cannot cross in
/// either solid's walk order. In the lead each pair is adjacent, and
/// its runs are disjoint, but a strut spelled for a run crossing every
/// real edge ([`spelled_reversed`]), which holds the rest. In the other
/// solid, at four crossings each pair is adjacent too; at six or more a
/// pair may hold others between its two germs either way round (a
/// nested matching). Each runs as [`walk_run`] says, spelled as its
/// strut where that crosses every real edge, so the runs are arcs of
/// the walk order ([`arc_holders`]): disjoint or nested. A pair whose
/// run holds another's mints first, and the one it holds mints where
/// its run went ([`mint_plans`]). [`ArcRefusal::Crossing`]: two pairs
/// cross, and the walks are not two simple links'.
fn run_holders(
    pairs: &[(usize, usize)],
    pos: &[usize],
    swapped: &[bool],
) -> Result<Vec<Option<usize>>, ArcRefusal> {
    let arcs: Vec<[usize; 2]> = pairs
        .iter()
        .zip(swapped)
        .map(|(&(i0, i1), &swapped)| {
            if swapped {
                [pos[i1], pos[i0]]
            } else {
                [pos[i0], pos[i1]]
            }
        })
        .collect();
    arc_holders(&arcs)
}

/// Why [`arc_holders`] refuses a plan's arcs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArcRefusal {
    /// An arc holds one end of another: their pairs cross in the walk.
    Crossing,
    /// Two arcs each hold the other's ends, so they cover the walk.
    Cover,
}

/// **Which of one plan's runs holds which, read as arcs of their
/// solid's walk**: the tree of their chords ([`crate::star::ring_tree`])
/// rooted at the region outside every run. `arcs[k]` is run `k`'s two
/// walk positions, `from`'s first, and the run is the arc walked
/// forward between them, so a run's parent is its innermost holder, the
/// shortest arc holding both its positions. Refuses
/// [`ArcRefusal::Crossing`] where two runs' chords cross: two pairs
/// crossing, which only the other solid's walk can show, as the lead's
/// pairs are adjacent in its own. Two arcs of non-crossing pairs,
/// either way round, are disjoint, nested, or each holds the other's
/// ends: two runs that cover the walk between them leave no region
/// outside every run, [`ArcRefusal::Cover`], which the plan's ways
/// round never give. Arcs that both cross and cover refuse as
/// crossing: their pairs cross whichever way each runs.
fn arc_holders(arcs: &[[usize; 2]]) -> Result<Vec<Option<usize>>, ArcRefusal> {
    // The arcs' germs in walk order: run `k`'s `from` is germ `2k`.
    let mut walk: Vec<(usize, usize)> = arcs
        .iter()
        .enumerate()
        .flat_map(|(k, &[from, to])| [(from, 2 * k), (to, 2 * k + 1)])
        .collect();
    walk.sort_unstable();
    let order: Vec<usize> = walk.iter().map(|&(_, g)| g).collect();
    // The corner after germ `c` that no arc holds: the region outside
    // every run, which roots the tree (an empty walk is one region).
    // Which side of its chord a run lies on is its direction, which the
    // arcs carry and the chords do not.
    let m = order.len();
    let mut at = vec![0; m];
    for (j, &g) in order.iter().enumerate() {
        at[g] = j;
    }
    let holds = |c: usize, k: usize| {
        let (from, to) = (at[2 * k], at[2 * k + 1]);
        (c + m - from) % m < (to + m - from) % m
    };
    let Some(outside) = (0..m.max(1)).find(|&c| !(0..arcs.len()).any(|k| holds(c, k))) else {
        return Err(match crate::star::ring_tree(&order, None) {
            None => ArcRefusal::Crossing,
            Some(_) => ArcRefusal::Cover,
        });
    };
    let rooted: Vec<usize> = (1..=m).map(|i| order[(outside + i) % m]).collect();
    let tree = crate::star::ring_tree(&rooted, Some(0)).ok_or(ArcRefusal::Crossing)?;
    let mut holders = vec![None; arcs.len()];
    for strut in tree {
        holders[strut.run] = strut.parent;
    }
    Ok(holders)
}

/// The survivors' walk order round one solid's orbit ([`walks_before`])
/// at their `cuts`: the order's ranks, the walk positions
/// [`arc_holders`] reads; a tie refuses ([`comes_before`]).
fn walk_order<T: Decide>(
    sectors: &[BoolSector<T>],
    cuts: &[Cut<T>],
    band: Band,
) -> Result<Vec<usize>, BooleanError> {
    let mut order: Vec<usize> = Vec::with_capacity(cuts.len());
    for i in 0..cuts.len() {
        let mut at = order.len();
        for (p, &j) in order.iter().enumerate() {
            // question-mark: not-a-search — walk_order's comparison, a sort, needs every pair.
            let before = comes_before(sectors, cuts[i], cuts[j], band)?;
            if before {
                at = p;
                break;
            }
        }
        order.insert(at, i);
    }
    Ok(order)
}

impl<T: geom_core::Real> SideRun<T> {
    fn directed(g0: Germ<T>, g1: Germ<T>, swapped: bool) -> Self {
        let (from, to) = if swapped { (g1, g0) } else { (g0, g1) };
        Self {
            from,
            to,
            swapped,
            shared: false,
            held: None,
        }
    }
}

/// Mints every plan's null edges, each solid in its own order: a run
/// its own plan's runs hold after each of them, at the copy of the
/// innermost fan among them ([`Held`]); then at a shared vertex its struts
/// before any fan, each strut after every strut whose segment holds its
/// own ([`nests`]), so it can hang at that strut's tip.
pub(super) fn mint_plans<T: Decide>(
    a_body: &mut Body<T>,
    b_body: &mut Body<T>,
    plans: &[NullPlan<T>],
    orbits: &[Orbits<'_, T>],
    band: Band,
) -> Result<InsertOut<T>, BooleanError> {
    let mut out = InsertOut {
        edges: Vec::new(),
        pairs: Vec::new(),
    };
    // The pairs' order: plans that hang a shared strut first, and those
    // runs first within a plan (`join::find_match` breaks ties by it).
    let hangs = |i: usize, k: usize| {
        let r = &plans[i].runs[k];
        [orbits[i].0, orbits[i].1]
            .into_iter()
            .zip(r)
            .any(|(secs, r)| {
                r.shared && is_strut(secs, r.from.cut.entry, r.to.cut.entry).is_ok_and(|s| s)
            })
    };
    let mut order: Vec<usize> = (0..plans.len()).collect();
    order.sort_by_key(|&i| !(0..plans[i].runs.len()).any(|k| hangs(i, k)));
    let runs: Vec<(usize, usize)> = order
        .into_iter()
        .flat_map(|i| {
            let mut ks: Vec<usize> = (0..plans[i].runs.len()).collect();
            ks.sort_by_key(|&k| !hangs(i, k));
            ks.into_iter().map(move |k| (i, k))
        })
        .collect();
    let mut edges: [Vec<Option<EdgeKey>>; 2] = [vec![None; runs.len()], vec![None; runs.len()]];
    for (slot, operand) in Operand::BOTH.into_iter().enumerate() {
        let vertex = |i: usize| {
            let c = plans[i].contact;
            if slot == 0 { c.a } else { c.b }
        };
        let orbit = |i: usize| if slot == 0 { orbits[i].0 } else { orbits[i].1 };
        let run = |(i, k): (usize, usize)| plans[i].runs[k][slot];
        let shared_strut = |at: (usize, usize)| -> Result<bool, BooleanError> {
            let r = run(at);
            Ok(r.shared && is_strut(orbit(at.0), r.from.cut.entry, r.to.cut.entry)?)
        };
        let mut keyed = Vec::with_capacity(runs.len());
        for (n, &at) in runs.iter().enumerate() {
            let depth = if shared_strut(at)? {
                let mut d = 0;
                for &other in &runs {
                    if other != at
                        && vertex(other.0) == vertex(at.0)
                        && shared_strut(other)?
                        && nests(orbit(at.0), run(other), run(at), band)?
                    {
                        d += 1;
                    }
                }
                Some(d)
            } else {
                None
            };
            // A run a fan holds after every run that holds it, at the
            // fan's copy: no fan holds another pair's cut
            // ([`reconcile_shared`]), so nothing there nests a
            // strut of theirs. A run only struts hold mints at the plan's
            // own vertex, whose struts another pair's strut may nest in
            // ([`held_cut`] leaves a nested strut to [`holds_whole`]), so
            // it sorts among that vertex's struts by its nesting `depth`,
            // which counts its own holders: the walk's arcs and the
            // sectors' geometry agree on them, asserted below. Ties at one
            // `depth` break by `n`; a `holds_whole` read in band that
            // called nested struts disjoint would leave a false tie, which
            // no pose exercises. Then the vertex's struts before its fans.
            let held = run(at)
                .held
                .filter(|h| h.fan.is_some())
                .map_or(0, |h| h.depth);
            keyed.push((held, depth.is_none(), depth.unwrap_or(0), n));
        }
        if cfg!(debug_assertions) {
            for &(_, _, d, n) in &keyed {
                let (i, k) = runs[n];
                if let Some(h) = run((i, k)).held.filter(|h| h.fan.is_none()) {
                    let m = runs.iter().position(|&r| r == (i, h.holder));
                    let holder_d = m.map(|m| keyed.iter().find(|e| e.3 == m).map_or(0, |e| e.2));
                    debug_assert!(
                        shared_strut((i, k)).unwrap_or(false)
                            && m.is_some_and(|m| shared_strut(runs[m]).unwrap_or(false))
                            && holder_d.is_some_and(|hd| d > hd),
                        "a run only struts hold nests deeper than its strut holder \
                         by the sectors' geometry: run {k} of plan {i} at depth {d}, \
                         its holder {} at {holder_d:?}",
                        h.holder
                    );
                }
            }
        }
        keyed.sort();
        let body = if slot == 0 {
            &mut *a_body
        } else {
            &mut *b_body
        };
        let mut hung = Hung::default();
        // Each minted run's copy and its null half that starts there.
        let mut copies: Vec<Option<(VertexKey, HalfEdgeKey)>> = vec![None; runs.len()];
        for (.., n) in keyed {
            let (i, k) = runs[n];
            // A held run mints at the copy of the innermost fan that holds
            // it, and a strut holding it there hangs it at its tip.
            let held = run((i, k)).held;
            let fan_copy = match held.and_then(|h| h.fan) {
                Some(f) => {
                    let m = runs
                        .iter()
                        .position(|&r| r == (i, f))
                        .and_then(|m| copies[m]);
                    Some(m.ok_or(BooleanError::ClassificationInvariant {
                        what: "a nested null edge's holder was not minted before it",
                    })?)
                }
                None => None,
            };
            let mismatch = || BooleanError::PairingMismatch {
                a_vertex: plans[i].contact.a,
                b_vertex: plans[i].contact.b,
            };
            let site = MintSite {
                operand,
                vertex: fan_copy.map_or(vertex(i), |(v, _)| v),
                fan_half: fan_copy.map(|(_, h)| h),
                by_strut: plans[i]
                    .runs
                    .iter()
                    .any(|r| r[slot].held.is_some())
                    .then(|| held.is_some_and(|h| h.by_strut)),
            };
            let (mut rec, copy) = mint_directed(
                body,
                site,
                orbit(i),
                plans[i].runs[k][slot],
                &mut hung,
                mismatch,
                band,
            )?;
            copies[n] = Some(copy);
            // Slot canonicalization (the joining's slot lock): germ slot
            // i of the A and B records must be the SAME spatial germ; a
            // degeneracy swap in one solid only would misalign them, so
            // align B's array to A's (entries carry their halves — the
            // germ↔half binding is untouched).
            let [a_run, b_run] = plans[i].runs[k];
            if operand == Operand::B && a_run.swapped != b_run.swapped {
                rec.germs.swap(0, 1);
            }
            edges[slot][n] = Some(rec.edge);
            out.edges.push(rec);
        }
    }
    for (n, &(i, _)) in runs.iter().enumerate() {
        let (Some(a_edge), Some(b_edge)) = (edges[0][n], edges[1][n]) else {
            return Err(BooleanError::ClassificationInvariant {
                what: "a planned null edge was not minted",
            });
        };
        out.pairs.push(NullEdgePairRecord {
            a_edge,
            b_edge,
            site: PairSite::VertexVertex(plans[i].contact),
        });
    }
    Ok(out)
}

/// Whether `outer` and `inner` are struts and `outer`'s segment holds
/// `inner`'s whole ([`holds_whole`]).
fn nests<T: Decide>(
    secs: &[BoolSector<T>],
    outer: SideRun<T>,
    inner: SideRun<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    let strut = |r: SideRun<T>| is_strut(secs, r.from.cut.entry, r.to.cut.entry);
    Ok(strut(outer)?
        && strut(inner)?
        && holds_whole(
            secs,
            segment(secs, outer, band)?,
            segment(secs, inner, band)?,
            band,
        )?)
}

/// A run's two ends in walk order, and its piece's code between them,
/// the first end's forward code. The walk order is a fan's leaving germ
/// then its closing germ, a strut's earlier germ through their one
/// physical sector then its later. A pair of more than two survivors
/// runs from the earlier in its solid's walk order already; one of two
/// runs in record order, so its strut's ends may come reversed. A strut
/// whose germs the walk ties is an invariant: a pair's two crossings
/// are distinct.
type Segment<T> = (Cut<T>, Cut<T>, SideCode);

/// `run`'s [`Segment`].
fn segment<T: Decide>(
    secs: &[BoolSector<T>],
    run: SideRun<T>,
    band: Band,
) -> Result<Segment<T>, BooleanError> {
    let (from, to) = (run.from.cut, run.to.cut);
    Ok(if leads(secs, run, band)? {
        (from, to, run.from.codes.0)
    } else {
        (to, from, run.to.codes.0)
    })
}

/// **Whether the strut segment `outer` holds the strut segment `inner`
/// whole**: both in one physical sector, and `outer` is `inner`'s parent
/// in their [`strut_tree`]. The inner strut then hangs at the outer's tip
/// ([`mint_plans`]).
fn holds_whole<T: Decide>(
    secs: &[BoolSector<T>],
    outer: Segment<T>,
    inner: Segment<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    if secs[outer.0.entry].he != secs[inner.0.entry].he {
        return Ok(false);
    }
    // Two segments that cross nest neither way: neither holds the other.
    Ok(strut_tree(secs, &[outer, inner], band)?
        .is_some_and(|tree| tree.iter().any(|s| s.run == 1 && s.parent == Some(0))))
}

/// **The nesting of strut segments in one physical sector**:
/// [`crate::star::ring_tree`]'s tree of their chords, read off their ends
/// in the vertex's one cut order ([`walks_before`]), rooted at the region
/// outside them all (the sector's struts lie between two of its bounds,
/// and the orbit's order never wraps inside a physical sector,
/// [`cut_order`]). Strut `i`'s ends are `2i` and `2i + 1`.
///
/// The struts are different pairs': their germs lie strictly inside one
/// sector, where only the germ order places them, and the order's ties
/// are read so that the chords nest ([`end_before`]). A tie at one end
/// counts the shorter strut inside (a pinch line in the corner's face).
/// Two struts tied at both ends (one arc) are two pieces touching along
/// both directions, one In on the segment and the other Out: the Out one
/// holds. The vertex between the two, the holder's tip and the inner's
/// root, keeps the corner outside both pieces, which is empty in the
/// corner's face; the other way round it would be inside both.
///
/// `None` where two of the segments cross: they nest neither way, and a
/// caller asking whether one holds another reads no.
///
/// # Errors
///
/// The order's refusals; [`BooleanError::ClassificationInvariant`] where
/// two struts tied at both ends carry one code (two pieces of one operand
/// In on the segment would overlap there, and two Out on it are each In
/// on the rest of the orbit, and overlap there).
fn strut_tree<T: Decide>(
    secs: &[BoolSector<T>],
    segments: &[Segment<T>],
    band: Band,
) -> Result<Option<Vec<crate::star::RingStrut>>, BooleanError> {
    let mut labels: Vec<usize> = Vec::with_capacity(2 * segments.len());
    for x in 0..2 * segments.len() {
        let mut at = labels.len();
        while at > 0 && end_before(secs, segments, x, labels[at - 1], band)? {
            at -= 1;
        }
        labels.insert(at, x);
    }
    Ok(crate::star::ring_tree(&labels, Some(0)))
}

/// Whether end `x` of [`strut_tree`]'s segments comes before end `y`
/// (end `2i` is segment `i`'s first, `2i + 1` its second): by the
/// vertex's one cut order, and where it ties the two, so that their
/// chords nest. Two first ends tied put the strut whose other end lies
/// farther first (it holds); two second ends tied, the strut whose first
/// end lies earlier last; a first end tied with another strut's second
/// comes after it (the two only touch); tied at both ends, the Out
/// strut holds.
fn end_before<T: Decide>(
    secs: &[BoolSector<T>],
    segments: &[Segment<T>],
    x: usize,
    y: usize,
    band: Band,
) -> Result<bool, BooleanError> {
    let end = |k: usize| {
        let (lo, hi, _) = segments[k / 2];
        if k.is_multiple_of(2) { lo } else { hi }
    };
    let before = |p: usize, q: usize| walks_before(secs, end(p), end(q), band);
    if let Some(b) = before(x, y)? {
        return Ok(b);
    }
    // Two ends of one strut never tie: [`segment`] reads them apart
    // ([`leads`] refuses a strut whose germs lie along one direction).
    let (sx, sy) = (x / 2, y / 2);
    // Whether strut `sx` holds `sy` where they tie at both ends.
    let x_holds = || match (segments[sx].2, segments[sy].2) {
        (SideCode::Out, SideCode::In) => Ok(true),
        (SideCode::In, SideCode::Out) => Ok(false),
        _ => Err(BooleanError::ClassificationInvariant {
            what: "two dangling null edges with one segment and one code: two pieces of one \
                   operand overlap at the point",
        }),
    };
    match (x % 2, y % 2) {
        // First ends tied: the holder, whose second end lies later, first.
        (0, 0) => match before(x + 1, y + 1)? {
            Some(later) => Ok(!later),
            None => x_holds(),
        },
        // Second ends tied: the holder, whose first end lies earlier, last.
        (1, 1) => match before(x - 1, y - 1)? {
            Some(earlier) => Ok(!earlier),
            None => Ok(!x_holds()?),
        },
        // A first end along another strut's second: that one ends first.
        (0, _) => Ok(false),
        _ => Ok(true),
    }
}

/// **Several vertex pairs' null edges at one vertex.** An operand
/// whose own contact left two vertices at one point pairs both with
/// the other operand's vertex there, and when both pairs cross, both
/// cut that vertex's orbit. Each plan read the orbit before any mint,
/// and a mint keeps every half-edge outside its run where it was, so
/// no run may hold another pair's cut: the runs are then disjoint,
/// every later mint finds its run's half-edges still at the vertex,
/// and its cuts land beside the earlier mint's in the order the corner
/// reads. The other operand's curves at the point are disjoint, but the
/// regions they bound may nest, so a pair's kept-side runs can hold
/// another's cuts; such a pair takes its other start, the pairs at a
/// vertex choosing together ([`choose_starts`]). Cuts along one
/// direction lie where the orbit's order reads their tie, by the sides
/// of the line they lie beside ([`cut_order`]), and where it does not,
/// by the runs ([`tied_held`]). A strut (whose other way round is the
/// whole orbit) whose segment holds another pair's strut whole keeps
/// it, the inner hanging at its tip ([`holds_whole`]): a piece with a
/// reflex corner at the point leaves such a segment outside it.
///
/// A vertex where no choice of starts is clear refuses
/// [`BooleanError::SharedVertexCrossings`]: a pair's curve with other
/// curves on both of its sides. Two crossing pairs that share both
/// their vertices refuse [`BooleanError::NonManifoldResult`]: the
/// result would hold a shared-entity wedge fan there.
pub(super) fn reconcile_shared<T: Decide>(
    plans: &mut [NullPlan<T>],
    sectors: &[Orbits<'_, T>],
    band: Band,
) -> Result<(), BooleanError> {
    // Two crossing pairs that share both their vertices: each operand
    // holds two vertices at the point, and the result's would be one
    // vertex whose orbit passes the pinch line twice.
    let crossing = |j: usize| !plans[j].runs.is_empty();
    for i in (0..plans.len()).filter(|&i| crossing(i)) {
        let c = plans[i].contact;
        let other = |same: &dyn Fn(VvContact) -> bool| {
            (0..plans.len()).find(|&j| j != i && crossing(j) && same(plans[j].contact))
        };
        if let (Some(j), Some(_)) = (other(&|d| d.a == c.a), other(&|d| d.b == c.b)) {
            return Err(BooleanError::NonManifoldResult {
                a_vertex: c.a,
                b_vertices: [c.b, plans[j].contact.b],
            });
        }
    }
    for slot in 0..2 {
        let mut done: Vec<VertexKey> = Vec::new();
        for i in 0..plans.len() {
            let Some(at) = shared_at(plans, sectors, slot, i) else {
                continue;
            };
            if done.contains(&at.vertex) {
                continue;
            }
            done.push(at.vertex);
            let orbit = |j: usize| orbit_of(sectors, slot, j);
            let same_reading = |o: &[BoolSector<T>]| {
                o.len() == at.secs.len()
                    && o.iter()
                        .zip(at.secs)
                        .all(|(x, y)| x.he == y.he && x.end_edge() == y.end_edge())
            };
            if !at.others.iter().all(|&j| same_reading(orbit(j))) {
                return Err(BooleanError::ClassificationInvariant {
                    what: "two readings of one vertex's orbit disagree",
                });
            }
            let mut members: Vec<usize> = std::iter::once(i)
                .chain(at.others.iter().copied())
                .collect();
            members.sort_by_key(|&j| ends(plans[j].contact, slot).1);
            choose_starts(plans, &members, &at, slot, band)?;
            for &j in &members {
                for r in &mut plans[j].runs {
                    r[slot].shared = true;
                }
            }
        }
    }
    Ok(())
}

/// The most pairs one vertex's choice of starts reads
/// ([`choose_starts`]): `2^CHOICE_PAIRS` choices at most.
// work-bound: cap — refuses as `BooleanError::SharedVertexCrossings`
const CHOICE_PAIRS: usize = 12;

/// **The starts of the pairs at one shared vertex**, chosen together:
/// the choice with the fewest pairs off the kept side whose runs each
/// hold no other pair's cut ([`held_cut`]), among choices of equal count
/// the first in the order of the pairs' partner vertices, so the plans'
/// order does not choose. `members` are the plans at the vertex, sorted
/// so. Whether a run holds another's cut reads the other's run, a strut
/// nesting in a strut ([`nested`]), so the pairs choose together, not
/// one blocked pair at a time.
///
/// # Errors
///
/// [`BooleanError::SharedVertexCrossings`] where no choice is clear
/// ([`super::SharedStarts::NoneClear`]), or the vertex holds more than
/// [`CHOICE_PAIRS`] crossing pairs ([`super::SharedStarts::TooMany`]).
fn choose_starts<T: Decide>(
    plans: &mut [NullPlan<T>],
    members: &[usize],
    at: &SharedAt<'_, T>,
    slot: usize,
    band: Band,
) -> Result<(), BooleanError> {
    let partner = |j: usize, plans: &[NullPlan<T>]| ends(plans[j].contact, slot).1;
    let refuse =
        |blocker: Option<usize>, why, plans: &[NullPlan<T>]| BooleanError::SharedVertexCrossings {
            operand: at.operand,
            vertex: at.vertex,
            partners: [
                at.partner,
                blocker.map_or(at.partner, |j| partner(j, plans)),
            ],
            why,
        };
    let choices = choice_order(members.len())
        .map_err(|pairs| refuse(None, super::SharedStarts::TooMany { pairs }, plans))?;
    let mut first_blocker = None;
    for (n, &choice) in choices.iter().enumerate() {
        let flip = |plans: &mut [NullPlan<T>]| {
            for (b, &j) in members.iter().enumerate() {
                if choice >> b & 1 == 1 {
                    let p = &mut plans[j];
                    std::mem::swap(&mut p.runs, &mut p.other);
                }
            }
        };
        flip(plans);
        let blocker = blocked(plans, members, at.secs, slot, band)?;
        if blocker.is_none() {
            return Ok(());
        }
        if n == 0 {
            first_blocker = blocker;
        }
        flip(plans);
    }
    Err(refuse(first_blocker, super::SharedStarts::NoneClear, plans))
}

/// **The order [`choose_starts`] reads the choices of `pairs` pairs'
/// starts in**: each a bit set of the pairs off the kept side, the
/// fewest first, then by the bits. More than [`CHOICE_PAIRS`] pairs is
/// `Err(pairs)`: no choice is read.
fn choice_order(pairs: usize) -> Result<Vec<u32>, usize> {
    if pairs > CHOICE_PAIRS {
        return Err(pairs);
    }
    let mut choices: Vec<u32> = (0..1u32 << pairs).collect();
    choices.sort_by_key(|&m| (m.count_ones(), m));
    Ok(choices)
}

/// Whether a run at the vertex of one of `members` holds another
/// member's cut ([`held_cut`]): a held cut's owner. Any run that holds
/// one answers, whatever another read ([`climb_any_found`]).
///
/// One question, [`InsertRead::CutHeld`]. [`choose_starts`] goes on from
/// whether a cut is held, which is the answer on the record. Whose it is
/// is on none, and only names the second partner of the refusal it raises.
///
/// **A yes alone does not hold at every member.** A run read in band over a
/// box and passed over may stop the ladder at a member with a fault: two struts
/// of one code that tie there at both ends ([`strut_tree`]), or two runs that
/// tie at one end and whose other ends only the tie's reading orders
/// ([`tied_held`]). Read alone, this question certifies such a box.
///
/// **No choice of starts rests on such a yes.** [`choose_starts`] settles only
/// where every run answers no, and each no has read the other pairs' cuts
/// against both ends of its run, decided over the whole box: apart, or tied. A
/// pair's two starts have the same cuts, so every choice, the ones read before
/// it too, compares the same ones, and each comparison reads at a member as it
/// did over the box. A fault is a pattern of those comparisons, and so is met
/// over the box or at no member
/// (`starts_rows::a_choice_of_starts_is_every_members`). *Not yet* for a caller
/// that goes on from a yes, of which there is none
/// (`work/attempts/a-boxs-blocked-run-is-answered-past-where-a-member-refuses-two-pieces-on-one-segment.md`).
fn blocked<T: Decide>(
    plans: &[NullPlan<T>],
    members: &[usize],
    secs: &[BoolSector<T>],
    slot: usize,
    band: Band,
) -> Result<Option<usize>, BooleanError> {
    let mut reads: Vec<(SideRun<T>, Vec<OtherCut<T>>)> = Vec::new();
    for &i in members {
        let mut cuts: Vec<OtherCut<T>> = Vec::new();
        for &j in members.iter().filter(|&&j| j != i) {
            for r in &plans[j].runs {
                cuts.extend(run_cuts(secs, r[slot], j, band)?);
            }
        }
        reads.extend(plans[i].runs.iter().map(|r| (r[slot], cuts.clone())));
    }
    // any-climb: pin — a_held_cut_answers_past_a_run_read_in_band
    climb_any_found(
        InsertRead::CutHeld,
        reads,
        |(run, cuts)| held_cut(secs, run, &cuts, band),
        BooleanError::refusal,
    )
}

/// Contact `c`'s two vertices as solid `slot` reads it: its own, then
/// the other solid's.
fn ends(c: VvContact, slot: usize) -> (VertexKey, VertexKey) {
    if slot == 0 { (c.a, c.b) } else { (c.b, c.a) }
}

/// Plan `i`'s reading of its vertex's orbit in solid `slot`.
fn orbit_of<'s, T: geom_core::Real>(
    sectors: &[Orbits<'s, T>],
    slot: usize,
    i: usize,
) -> &'s [BoolSector<T>] {
    if slot == 0 {
        sectors[i].0
    } else {
        sectors[i].1
    }
}

/// A crossing plan whose vertex in one solid other crossing plans share
/// ([`shared_at`]).
struct SharedAt<'s, T: geom_core::Real> {
    operand: Operand,
    vertex: VertexKey,
    /// The plan's vertex in the other solid.
    partner: VertexKey,
    /// The other crossing plans at `vertex`.
    others: Vec<usize>,
    /// The plan's reading of `vertex`'s orbit.
    secs: &'s [BoolSector<T>],
}

/// Crossing plan `i` read in solid `slot`, where another crossing plan
/// shares its vertex there; `None` elsewhere. What [`reconcile_shared`]
/// reads at a shared vertex.
fn shared_at<'s, T: geom_core::Real>(
    plans: &[NullPlan<T>],
    sectors: &[Orbits<'s, T>],
    slot: usize,
    i: usize,
) -> Option<SharedAt<'s, T>> {
    let (vertex, partner) = ends(plans[i].contact, slot);
    let others: Vec<usize> = (0..plans.len())
        .filter(|&j| j != i && !plans[j].runs.is_empty())
        .filter(|&j| ends(plans[j].contact, slot).0 == vertex)
        .collect();
    (!plans[i].runs.is_empty() && !others.is_empty()).then(|| SharedAt {
        operand: Operand::BOTH[slot],
        vertex,
        partner,
        others,
        secs: orbit_of(sectors, slot, i),
    })
}

/// `run`'s two cuts, as [`OtherCut`]s of `owner`.
fn run_cuts<T: Decide>(
    secs: &[BoolSector<T>],
    run: SideRun<T>,
    owner: usize,
    band: Band,
) -> Result<[OtherCut<T>; 2], BooleanError> {
    let (lo, hi, code) = segment(secs, run, band)?;
    let strut = is_strut(secs, run.from.cut.entry, run.to.cut.entry)?;
    let cut = |at, mate, leaves| OtherCut {
        at,
        mate,
        leaves,
        owner,
        strut,
        code,
    };
    Ok([cut(lo, hi, true), cut(hi, lo, false)])
}

/// Another pair's cut at a shared vertex: where it lies, the other end
/// of its run, whether that run lies after it walking forward (else
/// before it), and the pair.
#[derive(Clone, Copy, Debug)]
struct OtherCut<T: geom_core::Real> {
    at: Cut<T>,
    mate: Cut<T>,
    leaves: bool,
    /// The plan whose run it is.
    owner: usize,
    /// Whether its run is a strut.
    strut: bool,
    /// Its piece's code on its run ([`Segment`]).
    code: SideCode,
}

/// Whether `run`'s first end in walk order ([`Segment`]) is its `from`.
fn leads<T: Decide>(
    secs: &[BoolSector<T>],
    run: SideRun<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    if !is_strut(secs, run.from.cut.entry, run.to.cut.entry)? {
        return Ok(true);
    }
    comes_before(secs, run.from.cut, run.to.cut, band)
}

/// The owner of the first cut `run` holds, walking its orbit forward
/// from its first end to its last: a cut in an entry the walk crosses
/// whole, or in an end entry on the run's side of that end's germ, or a
/// cut the orbit's order ties with an end germ ([`cut_order`]) that
/// [`tied_held`] counts. A strut holds a cut of its own physical sector
/// between its two germs, or tied with either that [`tied_held`]
/// counts, unless that cut's strut
/// and it nest ([`nested`]).
fn held_cut<T: Decide>(
    secs: &[BoolSector<T>],
    run: SideRun<T>,
    cuts: &[OtherCut<T>],
    band: Band,
) -> Result<Option<usize>, BooleanError> {
    let own = segment(secs, run, band)?;
    let (lo, hi, _) = own;
    let strut = is_strut(secs, lo.entry, hi.entry)?;
    debug_assert!(
        strut || lo.entry != hi.entry,
        "a fan's two ends share entry {}: on_arc would read it as the orbit less a sliver",
        lo.entry
    );
    let before = |p: Cut<T>, q: Cut<T>| walks_before(secs, p, q, band);
    // Any cut the run holds answers, whatever an earlier cut read
    // ([`climb`], [`Answering::Any`]), its owner a witness as [`blocked`]
    // says. Within a cut, a strut that nests
    // is not held, and nor is a cut the walk places off the run: two
    // readings, either answering "not held" ([`unheld_walk`]), the walk
    // read past a nesting in band; past the walk, `tied_held` reads only
    // an end the walk tied.
    let holds = |cut: OtherCut<T>| -> Result<bool, BooleanError> {
        let at = cut.at;
        let nests = || {
            if !strut {
                Ok(false)
            } else if secs[at.entry].he != secs[lo.entry].he {
                // A strut's run lies in its own physical sector, so a cut
                // in another lies off it, which the walk would say too:
                // this answers without reading the walk. Every suite
                // reading that reaches it is such a cut, the walk placing
                // it off the run (measured, PR 6786), so no row tells the
                // two apart; the nesting's own rows pin the rest.
                Ok(true)
            } else {
                nested(secs, own, cut, band)
            }
        };
        // question-mark: premise — held_cut's cut: `on_arc` is read past a `nested` in band (no
        // `?`), then `tied_held` only on the end `on_arc` tied.
        let Some(walk) = unheld_walk(nests, || on_arc(before, [lo, hi], at))? else {
            return Ok(false);
        };
        Ok(match walk {
            // question-mark: premise — `tied_held` is read only on the end `on_arc` tied.
            [None, _] => tied_held(secs, (lo, true), hi, cut, band)?,
            // question-mark: premise — `tied_held` is read only on the end `on_arc` tied.
            [_, None] => tied_held(secs, (hi, false), lo, cut, band)?,
            _ => true,
        })
    };
    // any-climb: pin — a_held_cut_answers_past_a_run_read_in_band
    climb(Answering::Any, cuts.iter().copied(), |cut| {
        Rung::holds(holds(cut), cut.owner, BooleanError::refusal)
    })
    .into_reading()
    .and_then(Option::transpose)
}

/// **A cut's walk, where the cut may be held** ([`held_cut`]): `None`
/// where it is not, as a ladder over two readings ([`climb`],
/// [`Answering::Any`]), either answering "not held": the cut a strut
/// that nests (`nests`), and the walk placing an end of it off the run
/// (`walk`, an end `Some(false)`). The walk is read only where the
/// nesting does not answer, and past a nesting in band, which is kept by
/// its standing ([`BooleanError::refusal`]) and refuses only where the
/// walk does not place the cut off; a reading whose standing aborts ends
/// the reading at once. Otherwise the walk's reading, which places no end
/// off the run.
fn unheld_walk(
    nests: impl FnOnce() -> Result<bool, BooleanError>,
    walk: impl FnOnce() -> Result<[Option<bool>; 2], BooleanError>,
) -> Result<Option<[Option<bool>; 2]>, BooleanError> {
    enum Reading {
        Nests,
        Walk,
    }
    let (mut nests, mut walk) = (Some(nests), Some(walk));
    let mut walked = None;
    // any-climb: pin — a_walk_off_the_run_answers_past_a_nesting_in_band_never_past_a_fault
    let climbed = climb(Answering::Any, [Reading::Nests, Reading::Walk], |reading| {
        let off = match reading {
            Reading::Nests => nests.take().map_or(Ok(false), |nests| nests()),
            Reading::Walk => match walk.take() {
                Some(walk) => walk().map(|at| {
                    walked = Some(at);
                    at.contains(&Some(false))
                }),
                None => Ok(false),
            },
        };
        Rung::holds(off, (), BooleanError::refusal)
    });
    match climbed {
        Climb::Answered { answer, .. } => answer.map(|()| None),
        Climb::Undecided(e) => Err(e),
        Climb::Passed => Ok(walked),
    }
}

/// Whether `cut`'s run is a strut that the strut segment `own` holds
/// whole, or that holds `own` whole ([`holds_whole`]): one hangs at
/// the other's tip, and neither holds the other's cuts.
fn nested<T: Decide>(
    secs: &[BoolSector<T>],
    own: Segment<T>,
    cut: OtherCut<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    let (lo, hi) = if cut.leaves {
        (cut.at, cut.mate)
    } else {
        (cut.mate, cut.at)
    };
    let other = (lo, hi, cut.code);
    Ok(cut.strut && (holds_whole(secs, own, other, band)? || holds_whole(secs, other, own, band)?))
}

/// **Another pair's cut along one end germ's direction** (a pinch line
/// lying flat in a face of the shared corner): whether `run` holds it.
/// Each pair's run lies on the side of the line its codes, read off its
/// own piece's faces, give it, which [`segment`] records as after or
/// before the cut. Runs on opposite sides are disjoint: not held. Runs
/// on one side are nested: not held either, as the longer holds the
/// shorter's far cut strictly ([`reconcile_shared`] reads that);
/// unless both ends tie, one arc, which holds. Struts nest before this
/// reading ([`nested`]), at one arc too. Two pieces' In runs on one arc
/// leave it from opposite ends, so no witness reaches a fan's one arc,
/// nor the invariant that the two directions are opposite rays (a
/// convex sector holds none).
///
/// The far ends are one arc's only where they tie in the walk's own
/// order ([`CutOrder::Tied`] with nothing reading the tie). Far ends
/// along one direction that the tie's reading orders lie at two
/// positions, so the runs would nest and the longer hold the shorter's
/// far cut strictly: not held. That case is not argued unreachable:
/// near ends the tie's reading leaves unread with far ends it reads
/// are two pieces touching along two lines, only the far one beside
/// flush faces. No pose reaches it, and the answer is unwitnessed, so
/// it refuses: a limit of the reading, in the invariant's voice until
/// a typed limit lands
/// (`work/cleavetail/a-fate-cut-placement-limit-refuses-in-the-voice-of-a-kernel-bug.md`).
fn tied_held<T: Decide>(
    secs: &[BoolSector<T>],
    (own, own_leaves): (Cut<T>, bool),
    far: Cut<T>,
    cut: OtherCut<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    if !super::sectors::direction_sense(own.line.dir, cut.at.line.dir, secs[own.entry].arm, band)? {
        return Err(BooleanError::ClassificationInvariant {
            what: "two cuts in one convex sector along opposite rays",
        });
    }
    if cut.leaves != own_leaves {
        return Ok(false);
    }
    match cut_order(secs, far, cut.mate, band)? {
        CutOrder::Apart(_) => Ok(false),
        CutOrder::Tied(Sign::Zero, _) => Ok(true),
        CutOrder::Tied(..) => Err(BooleanError::ClassificationInvariant {
            what: "a limit, not a broken invariant: two runs tied at one end, unread, whose \
                   other ends the tie's reading orders",
        }),
    }
}

/// How two cuts lie round a vertex orbit ([`cut_order`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum CutOrder {
    /// In two entries, or apart within one, by their directions
    /// ([`walks_after`]) or, where those tie, by the other solid's edge
    /// between them ([`edge_order`]): whether the first comes before the
    /// second.
    Apart(bool),
    /// In one entry along one direction ([`Walk::Along`], the reading
    /// kept), read one order further ([`beside_order`]): `Negative` where
    /// the first comes before the second, `Zero` where nothing reads them.
    Tied(Sign, Tie),
}

impl CutOrder {
    /// Whether the first comes before the second; `None` where nothing
    /// reads them apart.
    fn before(self) -> Option<bool> {
        match self {
            Self::Apart(before) => Some(before),
            Self::Tied(Sign::Negative, _) => Some(true),
            Self::Tied(Sign::Positive, _) => Some(false),
            Self::Tied(Sign::Zero, _) => None,
        }
    }
}

/// **A vertex orbit's one position order**: how cut `p` lies from cut
/// `q` walking the orbit forward from its first entry, by their entries
/// and within one entry round the sector ([`walks_after`]). Two along
/// one direction in one entry are the tie, read further here and nowhere
/// else: by the sides of the line they lie beside ([`beside_order`]), or
/// by the other solid's edge between them ([`edge_order`]). The first
/// entry opens a physical sector (`build_sectors` emits a corner's
/// edge-bounded entry first), so no physical sector wraps past the origin
/// and two cuts of one read in their walk through it.
fn cut_order<T: Decide>(
    sectors: &[BoolSector<T>],
    p: Cut<T>,
    q: Cut<T>,
    band: Band,
) -> Result<CutOrder, BooleanError> {
    if !sectors.first().is_some_and(BoolSector::end_edge) {
        return Err(BooleanError::ClassificationInvariant {
            what: "a vertex orbit whose first entry opens no physical sector",
        });
    }
    if p.entry != q.entry {
        return Ok(CutOrder::Apart(p.entry < q.entry));
    }
    let s = &sectors[p.entry];
    let tie = match walks_after(s, p.line, q.line, band)? {
        Walk::Off(sign) => return Ok(CutOrder::Apart(sign == NonzeroSign::Negative)),
        Walk::Along(tie) => tie,
    };
    let beside = beside_order(s, p, q, band)?;
    if beside != Sign::Zero {
        return Ok(CutOrder::Tied(beside, tie));
    }
    Ok(match edge_order(s, p, q, band)? {
        Sign::Zero => CutOrder::Tied(Sign::Zero, tie),
        sign => CutOrder::Apart(sign == Sign::Negative),
    })
}

/// Whether cut `p` comes before cut `q` in the orbit's one order
/// ([`cut_order`]); `None` where nothing reads them apart.
fn walks_before<T: Decide>(
    sectors: &[BoolSector<T>],
    p: Cut<T>,
    q: Cut<T>,
    band: Band,
) -> Result<Option<bool>, BooleanError> {
    Ok(cut_order(sectors, p, q, band)?.before())
}

/// Whether the cut `p` of one of a pair's germs comes before the cut `q`
/// of another in the orbit's one order ([`cut_order`]).
///
/// # Errors
///
/// The two germs are distinct crossings, so where nothing reads them apart
/// they coincide to the tolerance at the sector's arm: the first-order
/// reading that tied them is the refusal, as the strut order's is
/// ([`walk_faces_first`]).
fn comes_before<T: Decide>(
    sectors: &[BoolSector<T>],
    p: Cut<T>,
    q: Cut<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    match cut_order(sectors, p, q, band)? {
        CutOrder::Tied(Sign::Zero, tie) => Err(tie.refusal(band)),
        CutOrder::Apart(before) => Ok(before),
        CutOrder::Tied(sign, _) => Ok(sign == Sign::Negative),
    }
}

/// **Where `x` lies on the arc walked forward from `lo` to `hi`**, in
/// one order `before` round an orbit (a cut's, [`walks_before`], whose
/// tie reads `None`; a walk position's, `<`): `[past lo, short of hi]`,
/// each `None` where
/// `x` ties that end. An arc whose `hi` comes before its `lo` wraps
/// past the order's origin: a position not before `lo` is short of
/// `hi`, and one before `lo` is past `lo` and read against `hi`. What a
/// run holds ([`held_cut`]); which strut holds another whole is the
/// struts' tree ([`strut_tree`]).
fn on_arc<P: Copy, E>(
    before: impl Fn(P, P) -> Result<Option<bool>, E>,
    [lo, hi]: [P; 2],
    x: P,
) -> Result<[Option<bool>; 2], E> {
    let past_lo = before(lo, x)?;
    if before(hi, lo)? != Some(true) {
        return Ok([past_lo, before(x, hi)?]);
    }
    Ok(if past_lo == Some(false) {
        [Some(true), before(x, hi)?]
    } else {
        [past_lo, Some(true)]
    })
}

/// **How cut `q` turns from cut `p`, two along one direction `d` in
/// the convex sector `s`, by the sides they lie beside**: `Negative`
/// where `q` comes after `p` walking `s` forward, as [`walks_after`]
/// reads. Each runs along one of the other solid's coincident edges
/// there (a slit's or ring's, or a pinch line's), on the side of the
/// line where that edge's flanker flush with `s` lies: the one of its
/// two flankers ([`flankers_of`]) in `s`'s plane (`InsertRead::BesideFlush`).
/// Read at second order, `d + δ op` against `d + δ oq`, that is
/// [`walks_after`] of `d` and `oq − op`: flankers on two sides read
/// apart, and so do two on one side at different offsets from the
/// line. It reads no first-order direction: [`cut_order`] reads it at
/// a tie. `Zero` where a cut runs beside no edge ([`Cut::tie_flankers`]),
/// where either edge has no one flanker flush with `s` (neither, or
/// both), or where the two flush flankers lie at one offset from the
/// line (`oq − op` along `d`: one flanker, or two mirrored across the
/// line's normal in the plane).
fn beside_order<T: Decide>(
    s: &BoolSector<T>,
    p: Cut<T>,
    q: Cut<T>,
    band: Band,
) -> Result<Sign, BooleanError> {
    let Some([bp, bq]) = p.tie_flankers(q) else {
        return Ok(Sign::Zero);
    };
    // A fan has no plane for an edge's flanker to lie flush with.
    let Some(n) = s.apex().is_none().then(|| s.tangent().vec()) else {
        return Ok(Sign::Zero);
    };
    let off = |x: Vec3<T>| {
        crate::validate::decide(
            InsertRead::BesideFlush,
            Margin::levered(n.dot(x), s.arm),
            band,
        )
    };
    let flush = |b: [Vec3<T>; 2]| -> Result<Option<Vec3<T>>, BooleanError> {
        Ok(match [off(b[0])?, off(b[1])?] {
            [Sign::Zero, Sign::Positive | Sign::Negative] => Some(b[0]),
            [Sign::Positive | Sign::Negative, Sign::Zero] => Some(b[1]),
            _ => None,
        })
    };
    let (Some(op), Some(oq)) = (flush(bp)?, flush(bq)?) else {
        return Ok(Sign::Zero);
    };
    // `oq − op` is an offset between two unit bounds, read at its own
    // length one order down: its sides are the flankers', lean 1.
    Ok(walks_after(s, p.line, Leaned::upright(oq - op), band)?.sign())
}

/// **How cut `q` turns from cut `p` in the plane sector `s`, by the
/// other solid's edge between them**, as [`walks_after`] reads: where the
/// two germs lie in the two faces of one line edge `e` of the other
/// solid, off `s`'s plane, the edge's side and the way its faces turn
/// about it order them, however near one direction they lie at `s`'s arm.
///
/// With `n` the outward normal of `s`, and `m_p`, `m_q` those of the
/// faces that `e` starts and ends, each germ lies in its face's plane and
/// in `s`'s. So it is the image under the projection along `e` onto `s`'s
/// plane of a direction that leaves `e` square into its face, `m_p × e`
/// and `−m_q × e`, and the projection carries their turn about `e` to a
/// turn about `n` divided by `e·n`:
///
/// `sign (p × q)·n = −sign (m_p × m_q)·e · sign e·n`.
///
/// Both signs are the edge's: its side is its code against `s`'s face, read
/// at the edge's own reach (`sectors::pair_codes`), and the faces' turn a
/// sine at `s`'s arm. A
/// ridge that leaves a plane within the band at the corner's shorter edge
/// and rises off it along its own length has its two faces' germs along
/// one direction at that arm, and apart by this.
///
/// `Zero` where no such edge lies between the two, or its faces are read
/// in one plane.
fn edge_order<T: Decide>(
    s: &BoolSector<T>,
    p: Cut<T>,
    q: Cut<T>,
    band: Band,
) -> Result<Sign, BooleanError> {
    let ([from, to], turned) = match (p.edge_to(q), q.edge_to(p)) {
        (Some(edge), _) => (edge, false),
        (None, Some(edge)) => (edge, true),
        (None, None) => return Ok(Sign::Zero),
    };
    let turn = crate::validate::decide(
        InsertRead::EdgeTurn,
        Margin::levered(from.normal.cross(to.normal).dot(from.dir), s.arm),
        band,
    )?;
    let out = from.side == SideCode::Out;
    Ok(match turn {
        Sign::Zero => Sign::Zero,
        turn if (turn == Sign::Positive) == (out != turned) => Sign::Negative,
        _ => Sign::Positive,
    })
}

/// The line edges bounding entry `i` of `other`'s sectors, whose bounds
/// read `codes` against `s`'s face: each where the two sectors are plane
/// and the edge's side decided ([`edge_order`]). The codes are the bounds'
/// sides, and not memberships ([`PairRecord::membership`]).
fn far_edges<T: Decide>(
    s: &BoolSector<T>,
    other: &[BoolSector<T>],
    i: usize,
    codes: (SideCode, SideCode),
) -> FarEdges<T> {
    use super::sectors::{BoundSupport, FaceShape};
    let o = &other[i];
    if s.bend.shape() != FaceShape::Plane || o.bend.shape() != FaceShape::Plane {
        return FarEdges::NONE;
    }
    let edge = |he, dir: Vec3<T>, reach, side| {
        (matches!(reach, BoundSupport::Chord { .. }) && side != SideCode::On).then(|| FarEdge {
            he,
            dir: dir.normalize(),
            side,
            normal: o.tangent().vec(),
        })
    };
    let next = other[(i + 1) % other.len()].he;
    FarEdges {
        start: edge(next, o.start, o.start_reach, codes.0),
        end: edge(o.he, o.end, o.end_reach, codes.1),
    }
}

/// The far bounds of the two sectors flanking the bound of entry `i`
/// that `codes` read On, unit: the faces either side of the edge a germ
/// read there runs along ([`beside_order`]). `None` where neither bound
/// reads On.
fn flankers_of<T: Decide>(
    sectors: &[BoolSector<T>],
    i: usize,
    codes: (SideCode, SideCode),
) -> Option<[Vec3<T>; 2]> {
    let n = sectors.len();
    let s = &sectors[i];
    match codes {
        (SideCode::On, _) => Some([s.end, sectors[(i + 1) % n].start]),
        (_, SideCode::On) => Some([s.start, sectors[(i + n - 1) % n].end]),
        _ => None,
    }
    .map(|b| b.map(Vec3::normalize))
}

/// How one direction turns from another walking a convex sector forward
/// ([`walks_after`]).
#[derive(Clone, Copy, Debug)]
enum Walk {
    /// Off its line: `Negative` where it lies after the other.
    Off(NonzeroSign),
    /// Along one direction, with the reading that decided it so.
    Along(Tie),
}

impl Walk {
    /// The turn's sign, `Zero` along one direction.
    fn sign(self) -> Sign {
        match self {
            Self::Off(sign) => sign.into(),
            Self::Along(_) => Sign::Zero,
        }
    }
}

/// The reading that put two directions of one entry along one line
/// ([`walks_after`]): what a caller that needs them apart refuses with.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tie {
    /// A plane sector's: the star's order's.
    Star(geom_core::decision::Escalation<crate::star::GermOrderRead>),
    /// A cone's fan's, under `InsertRead::SharedCutOrder`.
    Fan(geom_core::Decided),
}

impl Tie {
    /// The refusal of the tie, as the sectors' coincidence it is.
    fn refusal(self, band: Band) -> BooleanError {
        match self {
            Self::Star(tie) => tie.into(),
            Self::Fan(read) => geom_core::k_stats::gate_rejection(
                InsertRead::SharedCutOrder,
                read,
                band,
                geom_core::SizedPass::NonZero,
            )
            .into(),
        }
    }
}

/// How `y` turns from `x` walking the convex sector `s` forward, from
/// its end bound toward its start: the sign of `(x × y)·n`, `Negative`
/// where `y` lies after `x`, or the tie where the two lie along one
/// direction. The rotation from start to end is positive about the
/// sector's normal, the convention `sectors::within` reads. The reading
/// is foreshortened by the two directions' smaller lean
/// (`sectors::leaned`) and levered at the sector's arm, the metering
/// arm the sector carries. An in-band reading refuses as the
/// coincidence it is, as the strut order's does.
fn walks_after<T: Decide>(
    s: &BoolSector<T>,
    x: Leaned<T>,
    y: Leaned<T>,
    band: Band,
) -> Result<Walk, BooleanError> {
    // At a cone's apex the sector is a fan, whose sweep runs from its
    // start bound to its end bound as a planar sector's turn about its
    // normal does: `y` after `x` is the face's turn from `x`'s ruling to
    // `y`'s ([`crate::sector_face::ConeApex::turn`]).
    if let Some(apex) = s.apex() {
        let read = geom_core::k_stats::decide_reported(
            InsertRead::SharedCutOrder,
            fan_turn(s, apex, x, y),
            band,
        )?;
        return Ok(match read.sign {
            Sign::Positive => Walk::Off(NonzeroSign::Positive),
            Sign::Negative => Walk::Off(NonzeroSign::Negative),
            Sign::Zero => Walk::Along(Tie::Fan(read)),
        });
    }
    // The star's one sine of two germs' order.
    Ok(
        match crate::star::turn((x, y), s.tangent().vec(), s.arm, band)? {
            crate::star::Turn::Off(sign) => Walk::Off(sign),
            crate::star::Turn::Along(tie) => Walk::Along(Tie::Star(tie)),
        },
    )
}

/// **A fan's turn from `x`'s ruling to `y`'s**, read as the sector's
/// sides are ([`leaned`]): the margin [`walks_after`] reads a fan's order by
/// ([`crate::sector_face::ConeApex::turn`]).
fn fan_turn<T: Decide>(
    s: &BoolSector<T>,
    apex: &crate::sector_face::ConeApex<T>,
    x: Leaned<T>,
    y: Leaned<T>,
) -> Margin<T> {
    Margin::levered(leaned(apex.turn(x.dir, y.dir), (x.lean, y.lean)), s.arm)
}

/// A germ in one solid.
#[derive(Clone, Copy, Debug)]
struct Germ<T: geom_core::Real> {
    /// Its cut in the solid's walk.
    cut: Cut<T>,
    /// Its codes there.
    codes: (SideCode, SideCode),
    /// Its cells.
    cells: Cells,
    /// Its branch.
    branch: geom_brep::SectionPick,
}

impl<T: geom_core::Real> Germ<T> {
    fn new(
        cut: Cut<T>,
        codes: (SideCode, SideCode),
        cells: Cells,
        branch: geom_brep::SectionPick,
    ) -> Self {
        Self {
            cut,
            codes,
            cells,
            branch,
        }
    }
}

/// A germ's `(A face, B face)` and `(A locus, B locus)`.
pub(super) type Cells = ((FaceKey, FaceKey), (super::Locus, super::Locus));

/// Where [`mint_directed`] mints a run: in `operand` at `vertex`, the
/// plan's own or the copy of the innermost fan of its plan that holds it,
/// whose null half from that copy is `fan_half` ([`corner_bound`]).
/// `by_strut`, in a plan any of whose runs is held ([`Held`]), says
/// whether a strut of the plan holds the run directly.
#[derive(Clone, Copy)]
struct MintSite {
    operand: Operand,
    vertex: VertexKey,
    fan_half: Option<HalfEdgeKey>,
    by_strut: Option<bool>,
}

/// Mints one solid's null edge along its planned run, forward
/// `from → to`: `g0 → g1` unless that run crosses every real edge of
/// the orbit ([`spelled_reversed`]). The F12 run-side agreement guard
/// (`entry germ's exit code == closing germ's entry code`) applies to
/// whichever direction was planned. Returns the record with the end on
/// the run's side, where the runs it holds mint, and its null half from
/// there ([`crate::star::NullRunMint::run_end`]).
fn mint_directed<T: Decide>(
    body: &mut Body<T>,
    MintSite {
        operand,
        vertex,
        fan_half,
        by_strut,
    }: MintSite,
    sectors: &[BoolSector<T>],
    run: SideRun<T>,
    hung: &mut Hung<T>,
    mismatch: impl Fn() -> BooleanError,
    band: Band,
) -> Result<(BoolNullEdgeRecord<T>, (VertexKey, HalfEdgeKey)), BooleanError> {
    let (gf, gt) = (run.from, run.to);
    // Strut spike ORDER (PR 5.5, the sort half of ssortnulledges): a
    // dangling strut's two halves splice consecutively into the loop
    // as [he_plus, he_minus]; interleaved (crossing) chords at
    // multi-germ corner sites wall pending pairs off, so the half the
    // loop walk meets FIRST (he_plus) must face the right germ
    // ([`strut_faces_first`]). Senses follow the facing by the sense
    // theorem, so only the splice order moves. Run direction is
    // untouched (a strut's reverse run spans the whole orbit).
    let empty = is_strut(sectors, gf.cut.entry, gt.cut.entry)?;
    // A strut at a shared vertex: its germs in walk order, and the
    // innermost strut hung earlier whose segment holds its own.
    let walk = if empty && run.shared {
        let own = segment(sectors, run, band)?;
        // The innermost hung strut whose segment holds its own, each pair
        // read by its own tree ([`holds_whole`]): a hung strut that
        // crosses it, or one in another sector, holds it not.
        let mut holder: Option<&HungStrut<T>> = None;
        for h in hung
            .struts
            .iter()
            .filter(|h| (h.operand, h.root) == (operand, vertex))
        {
            let holds = holds_whole(sectors, h.segment, own, band)?;
            let inner = match holder {
                None => true,
                Some(o) => holds_whole(sectors, o.segment, h.segment, band)?,
            };
            if holds && inner {
                holder = Some(h);
            }
        }
        // In a nested plan the strut that holds it was named twice: by
        // the walk order ([`run_holders`]) and here by the geometry.
        if by_strut.is_some_and(|b| b != holder.is_some()) {
            return Err(BooleanError::ClassificationInvariant {
                what: "the walk order and the corner's geometry disagree on which strut holds a \
                       nested strut",
            });
        }
        Some(SharedStrut {
            segment: own,
            from_is_lo: leads(sectors, run, band)?,
            holder: holder.map(|h| (h.half, h.half_faces_lower)),
        })
    } else {
        None
    };
    let structural = if let Some(SharedStrut {
        from_is_lo,
        holder: Some((_, faces_lower)),
        ..
    }) = walk
    {
        // Hung at the tip of the strut whose segment holds it, its half
        // met first follows that strut's half from the vertex, so it
        // faces its own germ on the side of the one that half faces.
        Some(from_is_lo == faces_lower)
    } else if empty {
        // A strut's corner half still starts at the vertex: wherever
        // several runs cut it, struts mint before any fan
        // (`SideRun::shared`), and a fan is the only mint that moves a
        // sector's half. A breach refuses typed here rather than at the
        // orbit step.
        let arrival_he = corner_bound(body, vertex, sectors[gf.cut.entry].he, fan_half)?;
        let arrival = proven(&body.half_edges, arrival_he, EntityId::HalfEdge).edge;
        // At a shared vertex the corner may already hold another
        // pair's strut, so its departure edge is read off the sectors.
        // In the last corner of a fan that holds it, the corner ends at
        // the fan's null edge instead; neither edge can name a facing
        // there (`strut_facing` reads only an edge a germ runs along, and
        // no germ of the strut runs along the null edge or past the fan's
        // cut), so the sectors' edge stands for both.
        let departure_he = if run.shared {
            sectors[next_edge_bound(sectors, gf.cut.entry)].he
        } else {
            body.proven_orbit_step(arrival_he)
        };
        let departure = proven(&body.half_edges, departure_he, EntityId::HalfEdge).edge;
        let facing = strut_faces_first(
            (body, vertex),
            (operand, sectors),
            (arrival, departure),
            (gf.cut, gf.cells),
            (gt.cut, gt.cells),
            band,
        )?;
        // At a closed edge's lone vertex the walk orders the germs.
        Some(match facing {
            Some(first) => first,
            None => walk_faces_first(sectors, gf.cut, gt.cut, band)?,
        })
    } else {
        None
    };
    let spike_from_first = structural.unwrap_or(false);
    let (from, to, side, closing) = (gf.cut.entry, gt.cut.entry, gf.codes.0, gt.codes.1);
    // F12 guard 2: the closing germ must approach the run with the
    // run's own side as its entry code.
    if closing != side {
        return Err(mismatch());
    }
    // Germ facings as data (module docs): he_plus faces the from-germ,
    // he_minus the to-germ (the mev splice contract).
    let meta = [
        (gf.cells, gf.cut.line.dir, gf.branch),
        (gt.cells, gt.cut.line.dir, gt.branch),
    ];
    // A nested strut hangs at its holder's tip, past the struts hung
    // there earlier at a lower germ; any other shared strut at the
    // vertex, past those hung in its corner.
    let site = match walk {
        Some(w) => {
            // The first half past the arrival at the corner the strut
            // splices into, starting at `at`: the holder's end by
            // construction, and at `vertex` by a proven orbit step.
            let (at, first) = match w.holder {
                Some((half, _)) => (
                    body.proven_half_edge_end(half),
                    proven(&body.half_edges, half, EntityId::HalfEdge).next,
                ),
                None => (
                    vertex,
                    orbit_step_at(
                        body,
                        vertex,
                        corner_bound(body, vertex, sectors[w.segment.0.entry].he, fan_half)?,
                    ),
                ),
            };
            Some((
                at,
                strut_anchor(body, (operand, at), sectors, first, w.segment.0, hung, band)?,
            ))
        }
        // Any other strut splices past its corner's bound half.
        None if empty => Some((
            vertex,
            orbit_step_at(
                body,
                vertex,
                corner_bound(body, vertex, sectors[gf.cut.entry].he, fan_half)?,
            ),
        )),
        None => None,
    };
    let at = site.map_or(vertex, |(v, _)| v);
    let (rec, copy) = mint_run(
        body,
        operand,
        at,
        sectors,
        from,
        to,
        side,
        meta,
        spike_from_first,
        site.map(|(_, he)| he),
    )?;
    if let Some(SharedStrut {
        segment: own,
        from_is_lo,
        ..
    }) = walk
    {
        let edge = proven(&body.edges, rec.edge, EntityId::Edge);
        let half = [(edge.he_plus, "he_plus"), (edge.he_minus, "he_minus")]
            .into_iter()
            .find(|&(h, field)| {
                linked(
                    &body.half_edges,
                    h,
                    EntityId::HalfEdge,
                    EntityId::Edge(rec.edge),
                    field,
                )
                .start
                    == at
            })
            .map(|(h, _)| h)
            .unwrap_or_else(|| {
                unreachable!(
                    "the null edge {:?} just minted at {at:?} has no half starting there: \
                     a minted edge's halves start at its two ends",
                    rec.edge
                )
            });
        hung.struts.push(HungStrut {
            operand,
            root: vertex,
            vertex: at,
            half,
            segment: own,
            half_faces_lower: (rec.germs[0].he == half) == from_is_lo,
        });
    }
    // The join reads a null half's sense off the side its start vertex
    // is the end of, so no vertex at a shared point may be the In end
    // of one null edge and the Out end of another. Each run takes its
    // own pair's region and the vertex keeps what lies outside them
    // all; a nested strut hangs at its holder's tip, and its facing
    // (above) makes that tip the same end of both.
    if run.shared {
        for (end, below) in [(rec.attr.below_end, true), (rec.attr.above_end, false)] {
            if hung
                .ends
                .iter()
                .any(|&(o, v, b)| (o, v) == (operand, end) && b != below)
            {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a vertex at a shared point is the In end of one null edge and the \
                           Out end of another",
                });
            }
            hung.ends.push((operand, end, below));
        }
    }
    Ok((rec, copy))
}

/// A strut at a shared vertex, as [`mint_directed`] places it: its
/// segment, whether its run leaves from the lower, and the half
/// from the vertex of the innermost strut hung earlier whose segment
/// holds its own, with whether that half faces its lower germ.
#[derive(Clone, Copy)]
struct SharedStrut<T: geom_core::Real> {
    segment: Segment<T>,
    from_is_lo: bool,
    holder: Option<(HalfEdgeKey, bool)>,
}

/// The entry past `k` whose end bound is a real edge: the one holding
/// the half-edge that bounds `k`'s physical sector at its start.
fn next_edge_bound<T: geom_core::Real>(sectors: &[BoolSector<T>], k: usize) -> usize {
    let n = sectors.len();
    (1..=n)
        .map(|i| (k + i) % n)
        .find(|&j| sectors[j].end_edge())
        .unwrap_or(k)
}

/// The half at `vertex` that bounds a corner where a sector's half `he`
/// does: `he` itself, or, where a fan holding the strut carried the
/// corner to its copy `vertex` and left `he` behind, the fan's null
/// half `fan_half` from the copy, which the mint put where the fan's
/// germ cut the sector.
fn corner_bound<T: geom_core::Real>(
    body: &Body<T>,
    vertex: VertexKey,
    he: HalfEdgeKey,
    fan_half: Option<HalfEdgeKey>,
) -> Result<HalfEdgeKey, BooleanError> {
    let starts_here =
        |h: HalfEdgeKey| proven(&body.half_edges, h, EntityId::HalfEdge).start == vertex;
    if starts_here(he) {
        return Ok(he);
    }
    fan_half
        .filter(|&h| starts_here(h))
        .ok_or(BooleanError::ClassificationInvariant {
            what: "an earlier run at the vertex carried a strut's corner to its copy",
        })
}

/// One clockwise orbit step from `he`, a half-edge starting at
/// `vertex`, proven to land on one that starts there too: a strut site
/// is one half, which no later read ties to `vertex`.
///
/// The caller establishes that `he` starts at `vertex`: every strut's
/// corner half is [`corner_bound`]'s, which refuses one an earlier run
/// carried to its copy (`ClassificationInvariant`), and [`strut_anchor`]
/// steps on from an orbit step's result.
#[track_caller]
fn orbit_step_at<T: geom_core::Real>(
    body: &Body<T>,
    vertex: VertexKey,
    he: HalfEdgeKey,
) -> HalfEdgeKey {
    let next = body.proven_orbit_step(he);
    let start = proven(&body.half_edges, next, EntityId::HalfEdge).start;
    if start != vertex {
        unreachable!(
            "the orbit step from {he:?} at {vertex:?} lands on {next:?}, which starts at \
             {start:?}: mint_directed checks that a strut's corner half still starts at its \
             vertex, and the keyed sort mints shared struts before any fan moves a half"
        );
    }
    next
}

/// Where a strut at a shared vertex splices: before the first half-edge
/// from `first` (the one past its corner's arrival) that is not a strut
/// hung earlier at that vertex at a lower germ (`germ`, the earlier of
/// a strut's two). The struts [`reconcile_shared`] leaves in one corner
/// hold none of each other's cuts unless one nests whole inside the
/// other, which hangs at the other's tip, so the segments hung at one
/// vertex are disjoint. Two lower germs tied unread ([`CutOrder::Tied`]
/// `Zero`) are then an invariant: the two segments would start at one
/// position. Read apart, the earlier segment holds the later's lower
/// germ unless it ends between the two, its upper germ along that line
/// too: a strut along the line, its germs beside a slit's or ring's two
/// edges ([`leads`]), sharing its vertex with another pair's strut that
/// leaves the same line. That pose is not an invariant break, and no
/// pose reaches it, so the read tie refuses unwitnessed: a limit, in
/// the invariant's voice until a typed limit lands
/// (`work/cleavetail/a-fate-cut-placement-limit-refuses-in-the-voice-of-a-kernel-bug.md`).
fn strut_anchor<T: Decide>(
    body: &Body<T>,
    (operand, vertex): (Operand, VertexKey),
    sectors: &[BoolSector<T>],
    first: HalfEdgeKey,
    germ: Cut<T>,
    hung: &Hung<T>,
    band: Band,
) -> Result<HalfEdgeKey, BooleanError> {
    let mut he = first;
    while let Some(at) = hung
        .struts
        .iter()
        .find(|h| (h.operand, h.vertex, h.half) == (operand, vertex, he))
        .map(|h| h.segment.0)
    {
        match cut_order(sectors, at, germ, band)? {
            CutOrder::Apart(true) => he = orbit_step_at(body, vertex, he),
            CutOrder::Apart(false) => break,
            CutOrder::Tied(Sign::Zero, _) => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "two dangling null edges in one corner start along one direction",
                });
            }
            CutOrder::Tied(..) => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a limit, not a broken invariant: two dangling null edges in one \
                           corner start along one direction on two sides of it",
                });
            }
        }
    }
    Ok(he)
}

/// The edge of `operand`'s own solid a germ runs along, if its locus
/// there is `OnEdge`.
fn own_locus_edge(operand: Operand, (_, loci): Cells) -> Option<EdgeKey> {
    match (operand, loci) {
        (Operand::A, (super::Locus::OnEdge(e), _)) | (Operand::B, (_, super::Locus::OnEdge(e))) => {
            Some(e)
        }
        _ => None,
    }
}

/// What a strut's corner edges say about which half faces which germ
/// ([`strut_facing`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StrutFacing {
    /// `he_plus` faces the first germ and `he_minus` the second.
    PlusFirst,
    /// `he_minus` faces the first germ and `he_plus` the second.
    MinusFirst,
    /// Neither germ runs along the corner's edges: the edges name no
    /// facing.
    Unnamed,
    /// The corner's two edges are one closed edge (its lone vertex) and
    /// a germ runs along it: the germ leaves along one end of that edge
    /// and arrives along the other, so the edge key names no half.
    ClosedEdge,
}

/// **Which half of a strut faces which germ, where a germ runs along an
/// edge of its own solid.** A strut splices its halves
/// `[he_plus, he_minus]` into its corner between the arrival half and
/// the departure half, so `he_plus` lies beside the arrival edge and
/// `he_minus` beside the departure edge, and the half beside a germ's
/// own locus edge is the half that faces it — an angular reading would
/// meet such a germ exactly ON its comparison's bound.
///
/// Each germ along one of the two edges is a vote; the votes must
/// agree, and two that name opposite facings are no strut the
/// classification mints: refused. A germ inside a face casts none
/// ([`StrutFacing::Unnamed`] when neither votes), and at a closed
/// edge's lone vertex the edge key cannot say which end a germ along it
/// runs from ([`StrutFacing::ClosedEdge`]): [`strut_faces_first`] answers
/// `None` there and the vertex–vertex planner walks the germs. The pierce
/// asks none of this: it mints by the orbit ([`crate::star::Site::tip`]).
///
/// At a wrap edge's tip (`tip`, [`strut_faces_first`] reads it) the
/// corner's two edges are the one edge too, walked out and back, and the
/// corner is the face's full turn from the arriving half round to the
/// departing one. A germ along the edge lies on both ends of that turn:
/// as the run's start germ it is met first, beside the arrival, and as
/// its end germ last, beside the departure, so `he_plus` faces `first`
/// either way.
fn strut_facing(
    (arrival, departure): (EdgeKey, EdgeKey),
    tip: bool,
    first: Option<EdgeKey>,
    second: Option<EdgeKey>,
) -> Result<StrutFacing, BooleanError> {
    if arrival == departure {
        let along = first == Some(arrival) || second == Some(arrival);
        return Ok(match (along, tip) {
            (false, _) => StrutFacing::Unnamed,
            (true, true) => StrutFacing::PlusFirst,
            (true, false) => StrutFacing::ClosedEdge,
        });
    }
    let mut votes = [
        (first == Some(arrival)).then_some(StrutFacing::PlusFirst),
        (first == Some(departure)).then_some(StrutFacing::MinusFirst),
        (second == Some(departure)).then_some(StrutFacing::PlusFirst),
        (second == Some(arrival)).then_some(StrutFacing::MinusFirst),
    ]
    .into_iter()
    .flatten();
    let Some(facing) = votes.next() else {
        return Ok(StrutFacing::Unnamed);
    };
    if votes.any(|v| v != facing) {
        return Err(BooleanError::ClassificationInvariant {
            what: "a strut's germs run along its corner's edges in contradictory order",
        });
    }
    Ok(facing)
}

/// **Whether a strut's `he_plus` faces its `first` germ**, the facing
/// rule the vertex–vertex planner reads (the pierce takes the star's
/// tip, [`crate::star::Site::tip`]). `he_plus` lies beside the
/// splice corner's `arrival` edge and `he_minus` beside its
/// `departure` edge, so `he_plus` faces the germ the corner meets
/// first walking from its arrival edge toward its departure. A germ
/// along one of those edges of `operand`'s own solid names its half
/// structurally ([`strut_facing`]): an angular reading would meet it
/// exactly on its bound. Otherwise the walk orders the germs' cuts
/// ([`walk_faces_first`]).
///
/// `body` and `vertex`, the corner's, are read only to tell a wrap
/// edge's tip from a closed edge's lone vertex, where arrival and
/// departure are one edge ([`strut_facing`]'s `tip`, [`crate::validate::wrap_tip_at`]).
///
/// `None` at a closed edge's lone vertex with a germ along it
/// ([`StrutFacing::ClosedEdge`]): the edge key names no half there, and
/// each caller states what it does then.
pub(super) fn strut_faces_first<T: Decide>(
    (body, vertex): (&Body<T>, VertexKey),
    (operand, sectors): (Operand, &[BoolSector<T>]),
    (arrival, departure): (EdgeKey, EdgeKey),
    first: (Cut<T>, Cells),
    second: (Cut<T>, Cells),
    band: Band,
) -> Result<Option<bool>, BooleanError> {
    let tip = arrival == departure && crate::validate::wrap_tip_at(body, vertex, arrival);
    match strut_facing(
        (arrival, departure),
        tip,
        own_locus_edge(operand, first.1),
        own_locus_edge(operand, second.1),
    )? {
        StrutFacing::PlusFirst => Ok(Some(true)),
        StrutFacing::MinusFirst => Ok(Some(false)),
        StrutFacing::ClosedEdge => Ok(None),
        StrutFacing::Unnamed => walk_faces_first(sectors, first.0, second.0, band).map(Some),
    }
}

/// Whether the corner meets germ `first` before `second`, walking its
/// one physical sector from the arrival edge: germs in different
/// entries by their entries ([`cut_order`]), two in one entry by their
/// directions ([`strut_order`]). Inside one entry the two orderings
/// agree, since `build_sectors` bisects every sector of a half-turn or
/// more and both then read the sign of `(g0 × g1)·n` at the entry's
/// arm (`the_strut_order_agrees_with_the_walk_within_an_entry`);
/// `cut_order` keeps [`walks_after`] there for the shared-vertex cuts,
/// which have no arrival edge to anchor on. Two germs along one
/// direction face as the orbit's order reads its tie, read before the
/// strut order: it reads each germ's half-turn at the arrival edge's
/// reach first, and two germs along one direction in band of that
/// edge's line could read apart there, where the tie's reading orders
/// them. Only cuts the tie's reading can read ([`Cut::tie_flankers`],
/// [`Cut::across_an_edge`]) ask it, so every other pair reads the strut
/// order alone.
fn walk_faces_first<T: Decide>(
    sectors: &[BoolSector<T>],
    first: Cut<T>,
    second: Cut<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    if first.entry != second.entry {
        return Ok(walks_before(sectors, first, second, band)? == Some(true));
    }
    if (first.tie_flankers(second).is_some() || first.across_an_edge(second))
        && let Some(before) = cut_order(sectors, first, second, band)?.before()
    {
        return Ok(before);
    }
    let s = &sectors[first.entry];
    // A fan's germs are rulings: the strut order agrees with the walk
    // within an entry (`the_strut_order_agrees_with_the_walk_within_an_entry`),
    // the first germ met first where the walk reads the second before
    // it. A tie, a shared cut to [`cut_order`]'s other callers, is here two
    // distinct germs of one entry, and refuses as the coincidence it is.
    if s.apex().is_some() {
        return match walks_after(s, first.line, second.line, band)? {
            Walk::Off(sign) => Ok(sign == NonzeroSign::Negative),
            Walk::Along(tie) => Err(tie.refusal(band)),
        };
    }
    // The germs are read from the corner's arrival bound: the arrival
    // edge's departure from the vertex, which a germ leaving along a
    // curved edge's tangent lies on.
    let (arrival, reach) = super::sectors::corner_edge_bound(sectors, s, true).ok_or(
        BooleanError::ClassificationInvariant {
            what: "no sector of a corner ends on its arrival edge",
        },
    )?;
    strut_order(
        (Leaned::upright(arrival.normalize()), reach.lever()),
        s.tangent().vec(),
        (first.line, second.line),
        s.arm,
        || Ok(None),
        band,
    )
}

/// **Whether the strut half met first faces the first germ**: whether
/// `germs.0` lies angularly nearer than `germs.1` to the splice
/// corner's arrival edge `e_dir`, measured inside the sector, which
/// sweeps from its end bound (the arrival edge) clockwise about its
/// face's outward `normal`: the star's one order's comparison
/// ([`crate::star::before`], `germ_side` at the arrival bound's `reach`,
/// a line edge's length, a curved edge's extent from below, and
/// `germ_order` at `arm`, the germs' entry's shorter bound reach, each
/// levered further by the smaller lean). Two germs along one direction
/// are the caller's `tie`. A strut's two germs in one entry are its only
/// comparands, where it agrees with [`walks_before`]
/// ([`walk_faces_first`]).
pub(super) fn strut_order<T: Decide>(
    (e, reach): (Leaned<T>, geom_core::Lever<T>),
    normal: Vec3<T>,
    germs: (Leaned<T>, Leaned<T>),
    arm: geom_core::Lever<T>,
    tie: impl FnOnce() -> Result<Option<Sign>, BooleanError>,
    band: Band,
) -> Result<bool, BooleanError> {
    crate::star::before(
        (e, reach),
        normal,
        germs,
        arm,
        tie,
        BooleanError::from,
        band,
    )
}

/// The record's germ direction, by declared class: a `Tangent` pair's
/// sector normals are PARALLEL along the contact (the tangency), so
/// its germ direction is the verified closed-form locus
/// ([`geom_brep::tangent_locus`] — the DEV-1 witness the door
/// derived), signed into the sector pair by membership
/// (`sectors::rays_within`); a pair at a cone's apex takes the fan's
/// meeting ray ([`fan_germ_dir`]); every other pair takes the star's
/// germ line signed by its codes ([`germ_dir`]).
///
/// The tangent locus is not signed by the codes: its two faces' tangent
/// planes are one there, so `n_a × n_b` vanishes, and the codes, read
/// against a face the locus lies in, name no ray of it. Membership in
/// both sectors is the one datum that names its ray. The fan's meeting
/// rays are rulings, each a ray of its own, singled out the same way.
fn record_germ_dir<T: crate::props::AtRestPolicy>(
    (a_body, a_vertex): (&Body<T>, VertexKey),
    (b_body, b_vertex): (&Body<T>, VertexKey),
    (sa, codes_a): (&BoolSector<T>, (SideCode, SideCode)),
    (sb, codes_b): (&BoolSector<T>, (SideCode, SideCode)),
    ray: Option<bool>,
    declared: &super::GluedPairs<T>,
    band: Band,
) -> Result<Leaned<T>, BooleanError> {
    // What the door read of the pair, which the questions below refuse
    // alike declared or not: no class settles them.
    let read = declared.declared_read(&[(super::Operand::A, sa.face, super::Operand::B, sb.face)]);
    // A junction's locus is its rim, a BOUND of both sectors, not a line
    // through their interiors: its codes (the rim bound `On`, every other
    // `Out`, `sectors::junction_bound_side`) name the germ's ray as any
    // crossing record's do, so it is read as one. Only a tangency's line
    // lies inside both faces, where the codes name no ray.
    let class = declared.class_of(super::Operand::A, sa.face, super::Operand::B, sb.face);
    let tangent = match class {
        Some(GlueClass::Tangent) => true,
        Some(GlueClass::Junction | GlueClass::Rest | GlueClass::Continuation) | None => false,
    };
    if !tangent {
        if let Some(fan) = super::fan::Fan::of(sa, sb) {
            return fan_germ_dir(
                (a_body, a_vertex, sa),
                (b_body, b_vertex, sb),
                fan,
                read,
                band,
            );
        }
        return germ_dir((sa, codes_a), (sb, codes_b), ray, band);
    }
    let s_a = a_body.proven_face(sa.face).expect_described().clone();
    let s_b = b_body.proven_face(sb.face).expect_described().clone();
    // A tangency glued along a coaxial circle: the germ's direction is
    // the circle's tangent at the vertex, which this door does not read
    // yet. The circle is a locus the glue certified, so the germ is
    // refused, typed, not an invariant broken
    // (`work/tang/a-ball-with-its-poles-on-a-coaxial-touch-circle-refuses.md`).
    if declared
        .tangent_locus(super::Operand::A, sa.face, super::Operand::B, sb.face)
        .is_some_and(|locus| locus.as_line().is_none())
    {
        return Err(BooleanError::TangencyUnsupported);
    }
    let reach = declared.reach_of(super::Operand::A, sa.face, super::Operand::B, sb.face)?;
    let d = match geom_brep::tangent_locus(&s_a, &s_b, reach, band) {
        Ok(geom_brep::TangentLocus::Line {
            line: geom::Line { dir, .. },
            ..
        }) => dir.get().normalize(),
        Err(geom_brep::TangentLocusError::Escalated(margin)) => {
            return Err(BooleanError::of_margin(margin, read));
        }
        // The remaining arms mean the same thing to this door: the
        // declaration promised a locus the closed-form lane does not
        // produce. Listed rather than wildcarded, so a new
        // `TangentLocusError` arm is classified here deliberately.
        Err(
            geom_brep::TangentLocusError::NotTangent { .. }
            | geom_brep::TangentLocusError::NoMeeting
            | geom_brep::TangentLocusError::Unsupported { .. }
            | geom_brep::TangentLocusError::Unread { .. },
        ) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "declared-Tangent germ without a closed-form locus",
            });
        }
    };
    let line = Leaned::upright(d);
    match super::sectors::rays_within(line, &[sa, sb], read, band)? {
        (true, false) => Ok(line),
        (false, true) => Ok(line.reversed()),
        _ => Err(BooleanError::ClassificationInvariant {
            what: "germ direction not uniquely within its sector pair",
        }),
    }
}

/// **The crossing germ, by the star's one germ rule**
/// ([`crate::star::germ_line`]): the line of the two sector faces'
/// tangent planes, `n_a × n_b`, with its lean ([`Leaned`]), signed by the
/// crossing record's own codes after reclassification: which of A's
/// sector's bounds lies Out of B's face ([`crate::star::CutEnd`]), as a
/// pierce germ is signed by its transition's. A's sector is the cut, B's
/// face its datum. The record's B codes must name the same ray from B's
/// side (`n_b × n_a` signed by B's Out bound), which is a comparison of
/// codes, checked in every build, as is that they name the ray the pair
/// search recorded the crossing on, where it recorded one
/// ([`PairRecord::ray`]). Membership is not read: the pair search
/// records a pair by its cut rule (`sectors::pair_search`), and a bound
/// read by its departure can stand on the side its direction does not.
///
/// The line is levered at A's sector's farther reach, where the pierce
/// levers its own: `pair_search` read the same tilt definite at the
/// pair's shorter arm before it sent the pair down the crossing path, so
/// a Zero or an in-band reading here is the kernel's, not the input's.
fn germ_dir<T: geom_brep::ScalarLanes>(
    (sa, codes_a): (&BoolSector<T>, (SideCode, SideCode)),
    (sb, codes_b): (&BoolSector<T>, (SideCode, SideCode)),
    ray: Option<bool>,
    band: Band,
) -> Result<Leaned<T>, BooleanError> {
    // A surviving record carries one In and one Out code per side
    // (`plan_null_pairs` refuses any other before reading a germ).
    let out = |codes: (SideCode, SideCode)| match codes {
        (SideCode::Out, _) => crate::star::CutEnd::Start,
        _ => crate::star::CutEnd::End,
    };
    // B's codes name the same ray from B's side: `n_b × n_a` is exactly
    // `−(n_a × n_b)`, so they agree with A's where B's Out bound is the
    // other end of B's sector. A record whose two sides disagree is no
    // crossing the pair search makes.
    if out(codes_b) == out(codes_a) {
        return Err(BooleanError::ClassificationInvariant {
            what: "a crossing record's two sides' codes name opposite rays of its germ line",
        });
    }
    // The ray the pair search recorded the crossing on, where it recorded
    // one (`sectors::cut_ray`): the codes, reclassified since, name it.
    if let Some(plus) = ray
        && plus != (out(codes_a) == crate::star::CutEnd::Start)
    {
        return Err(BooleanError::ClassificationInvariant {
            what: "a crossing record's codes name the other ray of its germ line than the pair \
                   search recorded",
        });
    }
    let line = crate::star::germ_line(
        InsertRead::GermLine,
        sa.tangent().vec(),
        sb.tangent().vec(),
        out(codes_a),
        sa.span(),
        band,
    )
    .map_err(|fault| match fault {
        crate::star::GermLineFault::Coplanar => BooleanError::ClassificationInvariant {
            what: "surviving crossing record on coplanar sector faces",
        },
        // The tilt `pair_search` read definite at a shorter lever, re-read:
        // its escalation is the kernel's, as its zero is.
        crate::star::GermLineFault::Undecided(why) => why.into(),
    })?;
    Ok(line)
}

/// **The germ's direction where a sector of the pair is a fan of a cone's
/// apex**: the ray of the faces' meeting at the vertex
/// ([`super::fan::fan_meeting`], the one the pair search read the record
/// on) that lies within both sectors (`sectors::rays_within`), upright:
/// a ruling is a ray of its own, with no line's lean to carry.
///
/// # Errors
///
/// The meeting's refusals; [`BooleanError::ClassificationInvariant`]
/// where the record's faces are one carrier, or no ray, or more than
/// one, lies within both sectors.
fn fan_germ_dir<T: geom_brep::ScalarLanes>(
    (a_body, a_vertex, sa): (&Body<T>, VertexKey, &BoolSector<T>),
    (b_body, b_vertex, sb): (&Body<T>, VertexKey, &BoolSector<T>),
    fan: super::fan::Fan<'_, T>,
    read: DeclarationRead,
    band: Band,
) -> Result<Leaned<T>, BooleanError> {
    let invariant = |what| BooleanError::ClassificationInvariant { what };
    let super::fan::Meeting::Rays(rays) = super::fan::fan_meeting(
        (super::Operand::A, Some((a_body, a_vertex)), sa),
        (super::Operand::B, Some((b_body, b_vertex)), sb),
        fan,
        band,
    )?
    else {
        return Err(invariant(
            "surviving crossing record on sector faces of one carrier",
        ));
    };
    let mut within = None;
    for ray in rays {
        let line = Leaned::upright(ray.normalize());
        if super::sectors::rays_within(line, &[sa, sb], read, band)?.0 {
            if within.is_some() {
                return Err(invariant("two germ rays within one sector pair at an apex"));
            }
            within = Some(line);
        }
    }
    within.ok_or(invariant("no germ ray within its sector pair at an apex"))
}

/// **Whether the forward run `from → to` is spelled the other way
/// round**: where it is no strut and its reverse is one, it crosses
/// every real edge of the orbit. Its null edge is then the strut its
/// reverse is: the old vertex keeps every real edge either way, and the
/// one corner the run leaves out holds the strut, its tip standing for
/// what that corner holds. The plan spells it so at every survivor
/// count, so that what reads struts ([`is_strut`], [`segment`],
/// [`holds_whole`], [`strut_anchor`]) and what reads arcs
/// ([`arc_holders`]: the runs inside that corner are the strut's, those
/// outside stay at the old vertex) read the site [`Body::run_site`]
/// would give. A reading of the walk alone.
fn spelled_reversed<T: Decide>(
    sectors: &[BoolSector<T>],
    from: usize,
    to: usize,
) -> Result<bool, BooleanError> {
    Ok(!is_strut(sectors, from, to)? && is_strut(sectors, to, from)?)
}

/// Whether the run between entries `from` and `to` crosses no edge
/// bound ([`run_fan`]): a strut, dangling inside one physical sector.
fn is_strut<T: Decide>(
    sectors: &[BoolSector<T>],
    from: usize,
    to: usize,
) -> Result<bool, BooleanError> {
    Ok(run_fan(sectors, from, to)?.is_empty())
}

/// The real edge bounds crossed walking the entry chain forward from
/// entry `from` (exclusive) to entry `to` (inclusive).
fn run_fan<T: Decide>(
    sectors: &[BoolSector<T>],
    from: usize,
    to: usize,
) -> Result<Vec<HalfEdgeKey>, BooleanError> {
    let n = sectors.len();
    let mut hes: Vec<HalfEdgeKey> = Vec::new();
    if from != to {
        let mut k = (from + 1) % n;
        loop {
            if sectors[k].end_edge() {
                hes.push(sectors[k].he);
            }
            if k == to {
                break;
            }
            k = (k + 1) % n;
            if k == (from + 1) % n {
                return Err(BooleanError::ClassificationInvariant {
                    what: "run walk wrapped without reaching its closing germ",
                });
            }
        }
    }
    Ok(hes)
}

/// Mints one null edge spanning the run from the germ in sector entry
/// `from` (exclusive) through entry `to` (inclusive).
///
/// The fan = the **real edge bounds crossed** walking the entry chain
/// forward from the first germ to the second: entering entry `k`
/// crosses the shared bound `sectors[k].end`, which is the orbit edge
/// `sectors[k].he` exactly when `end_edge` — a subdivision-twin
/// boundary (bisector) is crossed without moving any edge. The site is
/// the star's ([`crate::star`]): a fan crossing every real edge is the
/// strut whose tip stands for the rest, which the plan spells as its
/// reverse ([`spelled_reversed`]).
///
/// An empty fan — `from == to`, or germs in two twins of one physical
/// sector — is the dangling strut, spliced INSIDE that physical
/// sector before `anchor`, which [`mint_directed`] reads past the
/// corner's bound half ([`corner_bound`]; twin-stable, twins sharing
/// `he`).
#[allow(clippy::too_many_arguments)]
fn mint_run<T: Decide>(
    body: &mut Body<T>,
    operand: Operand,
    vertex: VertexKey,
    sectors: &[BoolSector<T>],
    from: usize,
    to: usize,
    run_side: SideCode,
    germ_meta: [(Cells, Vec3<T>, geom_brep::SectionPick); 2],
    spike_from_first: bool,
    anchor: Option<HalfEdgeKey>,
) -> Result<(BoolNullEdgeRecord<T>, (VertexKey, HalfEdgeKey)), BooleanError> {
    let hes = run_fan(sectors, from, to)?;
    let site = match (hes.first(), hes.last()) {
        (Some(&first), Some(&last)) => {
            let site = body.run_site(first, last).unwrap_or_else(|| {
                unreachable!(
                    "the run {first:?} ..= {last:?} at {vertex:?} has no fan end: its keys are \
                     the sector walk's, and {WALKS_CLOSE}"
                )
            });
            // The plan spells a run crossing every real edge as the strut
            // its reverse is ([`spelled_reversed`]), so a fan it planned
            // reaching its mint as the whole orbit is a fan the plan read
            // apart from its site: refused, never minted as a fan.
            if site.dangling() {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a run the plan read as a fan reaches its mint as the whole orbit",
                });
            }
            site
        }
        // The dangling strut, inside `from`'s physical sector, facing its
        // germs as [`mint_directed`] read them ([`strut_faces_first`]).
        _ => {
            let he = anchor.unwrap_or_else(|| {
                unreachable!(
                    "the strut {from} -> {to} at {vertex:?} has no anchor: mint_directed anchors \
                     every run whose fan `is_strut` reads empty, and this arm reads the same fan"
                )
            });
            body.strut_before(he, crate::star::TipSide::facing(spike_from_first))
        }
    };
    let run_side = match run_side {
        SideCode::In => NewVertexSide::Below,
        SideCode::Out => NewVertexSide::Above,
        SideCode::On => {
            return Err(BooleanError::ClassificationInvariant {
                what: "run with On side reached insertion",
            });
        }
    };
    let mint = body.mev_null_run(site, run_side)?;
    let (created, attr, [start_he, end_he]) = (mint.created, mint.attr, mint.halves);
    let germ = |i: usize, he: crate::entity::HalfEdgeKey| {
        let (((a_face, b_face), (a_locus, b_locus)), dir, branch) = germ_meta[i];
        super::HalfGerm {
            he,
            a_face,
            b_face,
            a_locus,
            b_locus,
            dir: dir.map(geom_core::Real::without_tangent),
            branch,
        }
    };
    let germs = [germ(0, start_he), germ(1, end_he)];
    let rec = BoolNullEdgeRecord {
        operand,
        at_vertex: mint.at,
        edge: created.edge,
        attr,
        dangling: site.dangling(),
        germs,
    };
    Ok((rec, (mint.run_end, mint.run_half)))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::boolean::sectors::SectorPairRead;

    /// **A cut the walk places off the run is not held, past a nesting
    /// read in band, never past a fault** ([`unheld_walk`]): either
    /// reading answers "not held" alone. A nesting in band refuses only
    /// where the walk places neither end off; a nesting that holds
    /// answers without the walk, which is not read; a fault in the
    /// nesting ends the reading, the walk unread. Red against a hand-rolled
    /// reading that answers past any refusal of the nesting.
    #[test]
    fn a_walk_off_the_run_answers_past_a_nesting_in_band_never_past_a_fault() {
        let diag = crate::validate::decide(
            SectorPairRead::Crescent,
            geom_core::Margin::of({
                let band = Band::linear(Tol::witness()).unwrap();
                0.5 * (band.zero() + band.escalate())
            }),
            Band::linear(Tol::witness()).unwrap(),
        )
        .expect_err("mid-band");
        let in_band = || {
            Err(BooleanError::escalated_on(
                super::BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot),
                diag.erased(),
            ))
        };
        let fault = || {
            Err(BooleanError::ClassificationInvariant {
                what: "a planted fault",
            })
        };
        let off = || Ok([Some(true), Some(false)]);
        let on = || Ok([Some(true), Some(true)]);
        let unread =
            || -> Result<[Option<bool>; 2], BooleanError> { unreachable!("the walk is read") };
        assert!(
            matches!(unheld_walk(in_band, off), Ok(None)),
            "past a nesting in band"
        );
        assert!(
            matches!(unheld_walk(in_band, on), Err(e) if e.refusal().is_ok()),
            "the walk holds it"
        );
        assert!(
            matches!(
                unheld_walk(fault, unread),
                Err(BooleanError::ClassificationInvariant { .. })
            ),
            "never past a fault, the walk unread"
        );
        assert!(
            matches!(unheld_walk(|| Ok(true), unread), Ok(None)),
            "a nested strut, the walk unread"
        );
        assert!(
            matches!(
                unheld_walk(|| Ok(false), on),
                Ok(Some([Some(true), Some(true)]))
            ),
            "no nesting: the walk's"
        );
    }
    use geom_core::Tol;

    /// **`strut_facing`'s vote table.** `he_plus` lies beside the
    /// arrival edge and `he_minus` beside the departure edge, so each
    /// germ along one of them votes for the facing that puts the half
    /// beside it toward it; agreeing votes stand, a contradiction
    /// refuses, no vote is `Unnamed`, and one closed edge on both sides
    /// with a germ along it is `ClosedEdge`.
    #[test]
    fn strut_facing_reads_the_corner_edges() {
        use StrutFacing::{ClosedEdge, MinusFirst, PlusFirst, Unnamed};
        let mut keys = slotmap::SlotMap::<EdgeKey, ()>::with_key();
        let (arr, dep, other) = (keys.insert(()), keys.insert(()), keys.insert(()));
        let f = |first, second| strut_facing((arr, dep), false, first, second);
        // Each single vote.
        assert_eq!(
            f(Some(arr), None).unwrap(),
            PlusFirst,
            "first along arrival"
        );
        assert_eq!(
            f(Some(dep), None).unwrap(),
            MinusFirst,
            "first along departure"
        );
        assert_eq!(
            f(None, Some(dep)).unwrap(),
            PlusFirst,
            "second along departure"
        );
        assert_eq!(
            f(None, Some(arr)).unwrap(),
            MinusFirst,
            "second along arrival"
        );
        // Agreeing pairs.
        assert_eq!(f(Some(arr), Some(dep)).unwrap(), PlusFirst);
        assert_eq!(f(Some(dep), Some(arr)).unwrap(), MinusFirst);
        // No vote: germs inside faces, or along an edge off the corner.
        assert_eq!(f(None, None).unwrap(), Unnamed);
        assert_eq!(f(Some(other), Some(other)).unwrap(), Unnamed);
        // Contradictions refuse.
        for (first, second) in [(Some(arr), Some(arr)), (Some(dep), Some(dep))] {
            assert!(
                matches!(
                    f(first, second),
                    Err(BooleanError::ClassificationInvariant { .. })
                ),
                "{first:?} {second:?}"
            );
        }
        // A closed edge's lone vertex.
        let closed = |first, second| strut_facing((arr, arr), false, first, second).unwrap();
        assert_eq!(closed(Some(arr), None), ClosedEdge);
        assert_eq!(closed(None, Some(arr)), ClosedEdge);
        assert_eq!(closed(None, None), Unnamed);
        assert_eq!(closed(Some(other), None), Unnamed);
        // A wrap tip's one edge, walked out and back: a germ along it
        // faces `he_plus`, whichever germ it is.
        let tip = |first, second| strut_facing((arr, arr), true, first, second).unwrap();
        assert_eq!(
            tip(Some(arr), None),
            PlusFirst,
            "the start germ along the tip's edge"
        );
        assert_eq!(
            tip(None, Some(arr)),
            PlusFirst,
            "the end germ along the tip's edge"
        );
        assert_eq!(tip(None, None), Unnamed);
    }

    /// The survivor-validation invariants: odd counts and dirty codes
    /// refuse loudly (unit-level; the geometric paths are pinned by the
    /// acceptance fixtures).
    #[test]
    fn survivor_validation() {
        let mk = |sa, sb| PairRecord {
            a: 0,
            b: 0,
            sa,
            sb,
            intersect: true,
            coincident: None,
            ray: None,
            unplaced: None,
            silent: [false; 2],
            membership: false,
        };
        let mut a = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let mut b = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let contact = VvContact {
            a: VertexKey::default(),
            b: VertexKey::default(),
        };
        use SideCode::{In, Out};
        let recs = vec![mk((In, Out), (In, Out))];
        let err = insert_null_pairs(
            &mut a,
            &mut b,
            contact,
            &[],
            &[],
            &recs,
            &recs,
            &crate::boolean::GluedPairs::default(),
            &crate::boolean::ReductionContacts::default(),
            BooleanOp::Union,
            geom_core::Band::linear(Tol::witness()).unwrap(),
        )
        .unwrap_err();
        assert!(matches!(err, BooleanError::ClassificationInvariant { .. }));
        let recs = vec![mk((In, In), (In, Out)), mk((Out, In), (Out, In))];
        let err = insert_null_pairs(
            &mut a,
            &mut b,
            contact,
            &[],
            &[],
            &recs,
            &recs,
            &crate::boolean::GluedPairs::default(),
            &crate::boolean::ReductionContacts::default(),
            BooleanOp::Union,
            geom_core::Band::linear(Tol::witness()).unwrap(),
        )
        .unwrap_err();
        assert!(matches!(err, BooleanError::ClassificationInvariant { .. }));
    }

    /// **A start pairs from a germ whose run lies on its side**
    /// ([`start_pairs`]): pairs are consecutive in the lead's walk order
    /// from the first germ whose forward run lies on the side asked,
    /// whichever germ the walk lists first; the other side is the other
    /// start.
    #[test]
    fn a_start_pairs_from_a_germ_whose_run_lies_on_its_side() {
        use SideCode::{In, Out};
        let order = [2, 0, 3, 1];
        let codes = [Out, In, In, Out];
        assert_eq!(
            start_pairs(&order, |i| codes[i], In),
            vec![(2, 0), (3, 1)],
            "In"
        );
        assert_eq!(
            start_pairs(&order, |i| codes[i], Out),
            vec![(0, 3), (1, 2)],
            "Out"
        );
        assert_eq!(start_pairs(&[0, 1], |i| [Out, In][i], In), vec![(1, 0)]);
        assert_eq!(start_pairs(&[0, 1], |i| [Out, In][i], Out), vec![(0, 1)]);
    }

    /// **The choices of a shared vertex's starts, in the order read**
    /// ([`choice_order`]): the kept starts first, then one pair off the
    /// kept side, then two; past [`CHOICE_PAIRS`] pairs none is read,
    /// and the refusal says how many there were.
    #[test]
    fn a_shared_vertex_reads_its_choices_fewest_departures_first_up_to_its_cap() {
        assert_eq!(
            choice_order(3),
            Ok(vec![0b000, 0b001, 0b010, 0b100, 0b011, 0b101, 0b110, 0b111]),
            "three pairs"
        );
        assert_eq!(choice_order(0), Ok(vec![0]), "no pair");
        assert_eq!(
            choice_order(CHOICE_PAIRS).map(|c| c.len()),
            Ok(1 << CHOICE_PAIRS),
            "at the cap"
        );
        assert_eq!(
            choice_order(CHOICE_PAIRS + 1),
            Err(CHOICE_PAIRS + 1),
            "past it"
        );
    }

    /// **The lead is the shared vertex's solid, else A**
    /// ([`pairing_leads`]): a pair that crosses nowhere shares nothing.
    #[test]
    fn the_lead_is_the_vertex_other_crossing_pairs_share() {
        let (mut a, mut b) = (
            slotmap::SlotMap::<VertexKey, ()>::with_key(),
            slotmap::SlotMap::<VertexKey, ()>::with_key(),
        );
        let (a0, a1) = (a.insert(()), a.insert(()));
        let (b0, b1) = (b.insert(()), b.insert(()));
        let c = |a, b| VvContact { a, b };
        let contacts = [c(a0, b0), c(a1, b0), c(a1, b1)];
        assert_eq!(
            pairing_leads(&contacts, &[true, true, false]),
            vec![Operand::B, Operand::B, Operand::A],
            "B's vertex shared by two crossing pairs"
        );
        assert_eq!(
            pairing_leads(&contacts, &[false, true, true]),
            vec![Operand::A, Operand::A, Operand::A],
            "A's vertex shared"
        );
        assert_eq!(
            pairing_leads(&contacts, &[true, false, true]),
            vec![Operand::A; 3],
            "nothing shared among the crossing pairs"
        );
        assert_eq!(
            pairing_leads(&contacts, &[true, true, true]),
            vec![Operand::B, Operand::A, Operand::A],
            "the middle pair shares both: A leads, and the reconcile refuses"
        );
    }

    /// A pair runs from the germ the other follows in the solid's walk
    /// order, either way round when there are two; a pair neither of
    /// whose germs follows the other has no run that holds no third
    /// germ, and [`run_holders`] nests it.
    #[test]
    fn f12_run_order_reads_cyclic_adjacency() {
        assert_eq!(run_order(4, 1, 2), Some(Some(false)), "forward");
        assert_eq!(run_order(4, 2, 1), Some(Some(true)), "backward");
        assert_eq!(run_order(4, 3, 0), Some(Some(false)), "forward, wrapping");
        assert_eq!(run_order(4, 0, 3), Some(Some(true)), "backward, wrapping");
        assert_eq!(run_order(2, 0, 1), Some(None), "two survivors");
        assert_eq!(run_order(4, 0, 2), None, "interleaved");
    }

    /// **One run rule, both solids, every survivor count** ([`walk_run`]):
    /// adjacent germs run the way that holds no third, either way for
    /// two survivors, and a pair adjacent neither way runs from its
    /// earlier position to its later, wrapping or not.
    #[test]
    fn walk_run_is_adjacency_then_the_interval() {
        assert_eq!(walk_run(2, 0, 1), None, "two survivors");
        assert_eq!(walk_run(2, 1, 0), None, "two survivors, swapped");
        assert_eq!(walk_run(6, 2, 3), Some(false), "adjacent forward");
        assert_eq!(walk_run(6, 3, 2), Some(true), "adjacent backward");
        assert_eq!(walk_run(6, 5, 0), Some(false), "adjacent across the origin");
        assert_eq!(
            walk_run(6, 0, 5),
            Some(true),
            "adjacent across the origin, swapped"
        );
        assert_eq!(walk_run(6, 1, 4), Some(false), "nested, earlier first");
        assert_eq!(walk_run(6, 4, 1), Some(true), "nested, later first");
    }

    /// **A's run, through the planner** ([`plan_null_pairs`]): with more
    /// than two survivors A pairs consecutive germs of its walk order and
    /// runs each pair forward from its first, from either pairing start;
    /// two run forward unless that is the whole orbit
    /// ([`spelled_reversed`]). Synthetic sectors
    /// on a cube vertex's orbit, every germ along `+y` in its own entry.
    #[test]
    fn as_runs_go_forward_between_consecutive_germs_and_two_as_the_orbit_allows() {
        use SideCode::{In, Out};
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let abody = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let bbody = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        // `laps` times round the orbit, and with `twin` a last entry
        // bisecting the last physical sector.
        // Entry `k`'s sector holds its record's germ: `+y` where A's codes
        // are (Out, In), `−y` where (In, Out) (the line `z × x`, signed by
        // A's Out bound), and B's sector holds the same germ, its codes
        // the flip of A's, as every crossing's are.
        let sectors_of = |body: &Body<f64>,
                          normal,
                          [plus, minus]: [(Vec3<f64>, Vec3<f64>); 2],
                          (laps, twin): (usize, bool),
                          recs: &[PairRecord]| {
            let (vk, v) = body.vertices().next().unwrap();
            let orbit = body.vertex_orbit(v.emanating.unwrap()).unwrap();
            let mut secs: Vec<BoolSector<f64>> = std::iter::repeat_n(orbit, laps)
                .flatten()
                .enumerate()
                .map(|(k, he)| {
                    let up = recs
                        .iter()
                        .find(|r| r.a == k)
                        .is_none_or(|r| r.sa.0 == SideCode::Out);
                    let (start, end) = if up { plus } else { minus };
                    BoolSector {
                        carried: None,
                        he,
                        start,
                        end,
                        start_reach: crate::boolean::sectors::BoundSupport::Extent(
                            geom_core::test_support::fixture_lever(1.0),
                        ),
                        end_reach: crate::boolean::sectors::BoundSupport::Extent(
                            geom_core::test_support::fixture_lever(1.0),
                        ),
                        face: body.face_of_half_edge(he).unwrap(),
                        at_vertex: crate::star::StarFace::Tangent(normal),
                        arm: geom_core::test_support::fixture_lever(1.0),
                        bend: crate::bound_side::FaceBend::Plane,
                    }
                })
                .collect();
            if twin {
                let k = secs.len();
                let up = recs
                    .iter()
                    .find(|r| r.a == k)
                    .is_none_or(|r| r.sa.0 == SideCode::Out);
                let (start, end) = if up { plus } else { minus };
                let last = secs[k - 1].clone();
                secs.push(BoolSector {
                    carried: None,
                    start,
                    end,
                    end_reach: crate::boolean::sectors::BoundSupport::straight_bisector(
                        geom_core::test_support::fixture_lever(1.0),
                    ),
                    ..last
                });
            }
            (vk, secs)
        };
        let v3 = geom_core::Vec3::new;
        let z =
            geom_brep::OutwardNormal::from_chart(v3(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let x =
            geom_brep::OutwardNormal::from_chart(v3(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG);
        let rec = |e: usize, sa: (SideCode, SideCode)| PairRecord {
            a: e,
            b: e,
            sa,
            sb: (sa.1, sa.0),
            intersect: true,
            coincident: None,
            ray: None,
            unplaced: None,
            silent: [false; 2],
            membership: false,
        };
        let plan = |laps: (usize, bool), recs: &[PairRecord], op, lead| {
            let h = std::f64::consts::FRAC_1_SQRT_2;
            let a_quarters = [
                (v3(h, h, 0.0), v3(-h, h, 0.0)),
                (v3(-h, -h, 0.0), v3(h, -h, 0.0)),
            ];
            let b_quarters = [
                (v3(0.0, h, -h), v3(0.0, h, h)),
                (v3(0.0, -h, h), v3(0.0, -h, -h)),
            ];
            let (va, a_secs) = sectors_of(&abody, z, a_quarters, laps, recs);
            let (vb, b_secs) = sectors_of(&bbody, x, b_quarters, laps, recs);
            let p = plan_null_pairs(
                &abody,
                &bbody,
                VvContact { a: va, b: vb },
                &a_secs,
                &b_secs,
                recs,
                recs,
                &crate::boolean::GluedPairs::default(),
                &crate::boolean::ReductionContacts::default(),
                op,
                lead,
                band,
            )
            .unwrap();
            (p, a_secs)
        };
        // Four survivors in entries 0, 1, 3, 4 of a doubled orbit, A's
        // forward codes alternating Out, In and B's the flip of A's:
        // paired from the first germ whose lead's forward code is the side
        // the op keeps of the lead: Out for ∪ and for A in `A ∖ B`, In for
        // ∩ and for B in `A ∖ B`.
        let four = [
            rec(0, (Out, In)),
            rec(1, (In, Out)),
            rec(3, (Out, In)),
            rec(4, (In, Out)),
        ];
        for (op, lead, want) in [
            (BooleanOp::Union, Operand::A, [(0, 1), (3, 4)]),
            (BooleanOp::Subtract, Operand::A, [(0, 1), (3, 4)]),
            (BooleanOp::Intersect, Operand::A, [(1, 3), (4, 0)]),
            (BooleanOp::Subtract, Operand::B, [(0, 1), (3, 4)]),
            (BooleanOp::Union, Operand::B, [(1, 3), (4, 0)]),
            (BooleanOp::Intersect, Operand::B, [(0, 1), (3, 4)]),
        ] {
            let (p, _) = plan((2, false), &four, op, lead);
            let entries = |runs: &[[SideRun<f64>; 2]]| -> Vec<(usize, usize)> {
                runs.iter()
                    .map(|r| (r[0].from.cut.entry, r[0].to.cut.entry))
                    .collect()
            };
            assert_eq!(entries(&p.runs), want, "{op:?}, {lead:?} leads: A's runs");
            let other: Vec<(usize, usize)> = [(0, 1), (3, 4), (1, 3), (4, 0)]
                .into_iter()
                .filter(|r| !want.contains(r))
                .collect();
            assert_eq!(
                entries(&p.other),
                other,
                "{op:?}, {lead:?} leads: the other start"
            );
            assert!(
                p.runs.iter().all(|r| !r[0].swapped),
                "{op:?}, {lead:?} leads: each runs forward from its pair's first germ"
            );
        }
        // Two survivors, either record order: forward from the germ whose
        // forward run lies on the kept side (In for ∩, Out for ∪) unless
        // [`spelled_reversed`]. On the bisected orbit, one forward run from
        // a kept germ crosses every edge, and runs from the other germ.
        let mut degenerates = 0;
        for op in [BooleanOp::Intersect, BooleanOp::Union] {
            let kept = crate::boolean::finish::kept_side(op, Operand::A);
            for recs in [
                [rec(0, (Out, In)), rec(1, (In, Out))],
                [rec(1, (In, Out)), rec(0, (Out, In))],
                [rec(3, (Out, In)), rec(2, (In, Out))],
                [rec(2, (In, Out)), rec(3, (Out, In))],
                [rec(3, (In, Out)), rec(2, (Out, In))],
            ] {
                let (p, secs) = plan((1, true), &recs, op, Operand::A);
                let r = p.runs[0][0];
                let (on, off) = if recs[0].sa.0 == kept {
                    (recs[0].a, recs[1].a)
                } else {
                    (recs[1].a, recs[0].a)
                };
                let degenerate = spelled_reversed(&secs, on, off).unwrap();
                degenerates += usize::from(degenerate);
                assert_eq!(
                    (r.from.cut.entry, r.to.cut.entry),
                    if degenerate { (off, on) } else { (on, off) },
                    "{op:?} {recs:?}"
                );
            }
        }
        assert!(degenerates > 0, "the fixture spells a run as its strut");
    }

    /// **A run crossing every real edge is spelled as its strut, at any
    /// survivor count.** Four germs lie in A's one bisected sector, two in
    /// each twin, each B germ in its own entry: B's normals put each germ
    /// at its own angle in A's quarter. Paired from A's second germ (∩),
    /// the pair holding no third germ in A's walk from the last germ
    /// round to the first crosses every real edge of A's orbit forward:
    /// the null edge is the strut its reverse is, so the plan spells it
    /// reversed, and no run of the plan crosses every real edge.
    #[test]
    fn a_whole_orbit_run_of_four_survivors_is_spelled_as_its_strut() {
        use SideCode::{In, Out};
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let abody = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let bbody = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let v3 = geom_core::Vec3::new;
        let sector = |body: &Body<f64>, he, start, end, normal: geom_core::Vec3<f64>| BoolSector {
            carried: None,
            he,
            start,
            end,
            start_reach: crate::boolean::sectors::BoundSupport::Extent(
                geom_core::test_support::fixture_lever(1.0),
            ),
            end_reach: crate::boolean::sectors::BoundSupport::Extent(
                geom_core::test_support::fixture_lever(1.0),
            ),
            face: body.face_of_half_edge(he).unwrap(),
            at_vertex: crate::star::StarFace::Tangent(geom_brep::OutwardNormal::from_chart(
                normal,
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        // A: the orbit's three sectors, the last bisected into a twin.
        let (va, a) = abody.vertices().next().unwrap();
        let a_orbit = abody.vertex_orbit(a.emanating.unwrap()).unwrap();
        let z = v3(0.0, 0.0, 1.0);
        let mut a_secs: Vec<BoolSector<f64>> = a_orbit
            .iter()
            .map(|&he| sector(&abody, he, v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), z))
            .collect();
        let last = a_secs[2].clone();
        a_secs.push(BoolSector {
            carried: None,
            end_reach: crate::boolean::sectors::BoundSupport::straight_bisector(
                geom_core::test_support::fixture_lever(1.0),
            ),
            ..last
        });
        // B: one entry per germ, its normal putting the germ at `phi` in
        // A's quarter, its bounds either side of it.
        let (vb, b) = bbody.vertices().next().unwrap();
        let b_orbit = bbody.vertex_orbit(b.emanating.unwrap()).unwrap();
        let phis = [20.0_f64, 40.0, 60.0, 80.0];
        let mut b_secs: Vec<BoolSector<f64>> = Vec::new();
        // A germ whose record reads A (In, Out) has B's normal turned
        // over: the line `z × n` signed by A's Out bound is the same `d`.
        let a_codes = [(In, Out), (Out, In), (In, Out), (Out, In)];
        for (k, phi) in phis.iter().enumerate() {
            let (s, c) = phi.to_radians().sin_cos();
            let sign = if a_codes[k].0 == Out { 1.0 } else { -1.0 };
            let (d, n) = (v3(c, s, 0.0), v3(s, -c, 0.0) * sign);
            let w = n.cross(d);
            b_secs.push(sector(&bbody, b_orbit[k % 3], d - w, d + w, n));
        }
        let rec = |a: usize, b: usize, sa: (SideCode, SideCode)| PairRecord {
            a,
            b,
            sa,
            sb: (sa.1, sa.0),
            intersect: true,
            coincident: None,
            ray: None,
            unplaced: None,
            silent: [false; 2],
            membership: false,
        };
        let recs = [
            rec(2, 0, a_codes[0]),
            rec(2, 1, a_codes[1]),
            rec(3, 2, a_codes[2]),
            rec(3, 3, a_codes[3]),
        ];
        let plan = plan_null_pairs(
            &abody,
            &bbody,
            VvContact { a: va, b: vb },
            &a_secs,
            &b_secs,
            &recs,
            &recs,
            &crate::boolean::GluedPairs::default(),
            &crate::boolean::ReductionContacts::default(),
            BooleanOp::Intersect,
            Operand::A,
            band,
        )
        .unwrap();
        let got: Vec<(usize, usize, bool, bool)> = plan
            .runs
            .iter()
            .map(|r| {
                let r = r[0];
                let (from, to) = (r.from.cut.entry, r.to.cut.entry);
                (
                    from,
                    to,
                    r.swapped,
                    spelled_reversed(&a_secs, from, to).unwrap(),
                )
            })
            .collect();
        assert_eq!(
            got,
            vec![(2, 3, false, false), (2, 3, true, false)],
            "the pair from the last germ round to the first is spelled from the first"
        );
        // Both of A's null edges are struts in the bisected sector: the
        // spelled one's segment holds the other's, which hangs at its tip.
        let (mut abody, mut bbody) = (abody, bbody);
        let out = mint_plans(&mut abody, &mut bbody, &[plan], &[(&a_secs, &b_secs)], band).unwrap();
        let a_recs: Vec<_> = out
            .edges
            .iter()
            .filter(|e| e.operand == Operand::A)
            .collect();
        assert_eq!(a_recs.len(), 2, "one A null edge per pair");
        assert!(
            a_recs.iter().all(|e| e.dangling),
            "both A null edges are struts"
        );
        assert_eq!(
            a_recs[0].at_vertex, va,
            "the outer strut hangs at A's vertex"
        );
        assert_eq!(
            Some(a_recs[1].at_vertex),
            a_recs[0].attr.copy_at(va),
            "the inner strut hangs at the outer's tip"
        );
    }

    /// **One position order round a vertex** ([`cut_order`], read as
    /// [`walks_before`]), from the orbit's first entry, and the arcs read
    /// off it ([`on_arc`]). Four entries, the second a bisected twin of
    /// the first: across entries the order is the entries', within one it
    /// is the turn about the sector's normal, one direction tying (and
    /// refusing in [`walk_order`]). Two along one direction, each beside
    /// an edge whose one flush flanker lies on its side of the line, are
    /// read apart by those sides ([`beside_order`]); beside one side, or
    /// beside nothing, they tie. An arc from entry 3 to entry 1 wraps past
    /// the origin, and an arc may end at a cut read beside the line. An
    /// orbit whose first entry is a twin's second opens no physical
    /// sector there, and refuses.
    #[test]
    fn walks_before_reads_one_order_from_the_orbits_first_entry() {
        use super::super::sectors::BoundSupport;
        use geom_core::Vec3;
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let sector = |end_reach| BoolSector {
            carried: None,
            he: HalfEdgeKey::default(),
            start: x,
            end: y,
            start_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0)),
            end_reach,
            face: FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(geom_brep::OutwardNormal::from_chart(
                Vec3::new(0.0, 0.0, 1.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let secs = vec![
            sector(BoundSupport::Extent(
                geom_core::test_support::fixture_lever(1.0),
            )),
            sector(BoundSupport::straight_bisector(
                geom_core::test_support::fixture_lever(1.0),
            )),
            sector(BoundSupport::Extent(
                geom_core::test_support::fixture_lever(1.0),
            )),
            sector(BoundSupport::Extent(
                geom_core::test_support::fixture_lever(1.0),
            )),
        ];
        let at = |k, d| Cut::beside_none(k, up(d));
        let before = |p, q| walks_before(&secs, p, q, band);
        assert_eq!(
            before(at(1, x), at(0, x)).unwrap(),
            Some(false),
            "across entries"
        );
        assert_eq!(
            before(at(0, x), at(3, x)).unwrap(),
            Some(true),
            "across entries"
        );
        assert_eq!(
            before(at(2, y), at(2, x)).unwrap(),
            Some(true),
            "within an entry"
        );
        assert_eq!(
            before(at(2, x), at(2, y)).unwrap(),
            Some(false),
            "within an entry"
        );
        assert_eq!(before(at(2, x), at(2, x)).unwrap(), None, "one direction");
        // Two along `x`, each beside an edge whose one flanker in the
        // sector's plane lies on its side of the line: the walk meets `y`
        // before `x`, so the cut beside `y` comes first.
        let beside = |side: Vec3<f64>| Cut {
            beside: Some([side, Vec3::new(0.0, 0.0, 1.0)]),
            ..at(2, x)
        };
        let (minus, plus) = (beside(-y), beside(y));
        assert_eq!(before(plus, minus).unwrap(), Some(true), "beside");
        assert_eq!(before(minus, plus).unwrap(), Some(false), "beside");
        assert_eq!(before(plus, plus).unwrap(), None, "beside one side");
        assert_eq!(before(plus, at(2, x)).unwrap(), None, "beside nothing");
        let arc = |lo, hi, x| on_arc(before, [lo, hi], x).unwrap();
        assert_eq!(
            arc(at(0, x), plus, minus),
            [Some(true), Some(false)],
            "past an arc ending on the line's side the walk meets first"
        );
        assert_eq!(
            arc(at(0, x), minus, plus),
            [Some(true), Some(true)],
            "held by an arc ending on the line's side the walk meets last"
        );
        let (lo, hi) = (at(0, x), at(2, x));
        assert_eq!(arc(lo, hi, at(1, x)), [Some(true), Some(true)], "held");
        assert_eq!(arc(lo, hi, at(3, x)), [Some(true), Some(false)], "past hi");
        assert_eq!(
            arc(lo, hi, at(0, y)),
            [Some(false), Some(true)],
            "short of lo"
        );
        assert_eq!(arc(lo, hi, at(2, x)), [Some(true), None], "along hi");
        let (lo, hi) = (at(3, x), at(1, x));
        assert_eq!(
            arc(lo, hi, at(0, x)),
            [Some(true), Some(true)],
            "held past the origin"
        );
        assert_eq!(
            arc(lo, hi, at(3, x)),
            [None, Some(true)],
            "along lo, wrapped"
        );
        assert_eq!(
            arc(lo, hi, at(3, y)),
            [Some(true), Some(false)],
            "before lo, wrapped"
        );
        assert_eq!(
            arc(lo, hi, at(2, x)),
            [Some(true), Some(false)],
            "outside, wrapped"
        );
        assert_eq!(
            walk_order(&secs, &[at(3, x), at(0, x), at(0, y)], band).unwrap(),
            vec![2, 1, 0]
        );
        let tied = walk_order(&secs, &[at(2, x), at(2, x)], band).expect_err("a tie");
        assert!(matches!(
            tied.escalated(),
            Some((BooleanDecision::Coincidence(Coincide::Sectors, _), _))
        ));
        let mut twin_first = secs.clone();
        twin_first.rotate_left(1);
        assert!(matches!(
            walks_before(&twin_first, at(0, x), at(1, x), band),
            Err(BooleanError::ClassificationInvariant {
                what: "a vertex orbit whose first entry opens no physical sector"
            })
        ));
    }

    /// **The edge between two germs orders them as their directions do, and
    /// where those tie.** A wedge of the other solid about an edge that
    /// leaves the origin at a slope to the plane `z = 0`: its two faces' germs
    /// there, in either order, for an edge that leaves above the plane and one
    /// below, a convex wedge and a reflex one. At an arm where the two
    /// directions part, [`edge_order`] gives [`walks_after`]'s sign; at one of
    /// a hundred zero bands they tie, and [`cut_order`] still reads
    /// it. With no edge between them nothing does, and [`comes_before`] refuses as
    /// the sectors' coincidence.
    #[test]
    fn an_edge_between_two_germs_orders_them_where_their_directions_tie() {
        use super::super::sectors::flat_corner;
        let band = Band::linear(Tol::witness()).unwrap();
        let n = Vec3::new(0.0, 0.0, 1.0);
        let sector = |arm: f64| flat_corner(n, arm, 1, crate::bound_side::FaceBend::Plane);
        for slope in [3e-3, -3e-3] {
            for (reflex, angles) in [(false, (1.5, 0.4)), (true, (0.4, 1.5))] {
                let e = Vec3::new(1.0, 0.0, slope).normalize();
                let square = n.cross(e).normalize();
                let over = e.cross(square);
                // The two faces' directions square to the edge: the wedge's
                // material turns from the first to the second about `−e`.
                let into = |t: f64| square * t.cos() + over * t.sin();
                let (u, w) = (into(angles.0), into(angles.1));
                let far = |side: Vec3<f64>, normal: Vec3<f64>| {
                    // The germ: the point of the face's half-plane on `z = 0`,
                    // on the side of the edge the face is.
                    let on = side - e * (side.z / e.z);
                    let edge = FarEdge {
                        he: HalfEdgeKey::default(),
                        dir: e,
                        side: if slope > 0.0 {
                            SideCode::Out
                        } else {
                            SideCode::In
                        },
                        normal,
                    };
                    (Leaned::upright(on.normalize()), edge)
                };
                let (p, from) = far(u, e.cross(u));
                let (q, to) = far(w, w.cross(e));
                let p = Cut {
                    far: FarEdges {
                        start: Some(from),
                        end: None,
                    },
                    ..Cut::beside_none(0, p)
                };
                let q = Cut {
                    far: FarEdges {
                        start: None,
                        end: Some(to),
                    },
                    ..Cut::beside_none(0, q)
                };
                let what = format!("slope {slope}, reflex {reflex}");
                let wide = sector(1.0);
                let by_direction = walks_after(&wide, p.line, q.line, band).unwrap().sign();
                assert_ne!(by_direction, Sign::Zero, "{what}");
                assert_eq!(
                    edge_order(&wide, p, q, band).unwrap(),
                    by_direction,
                    "{what}"
                );
                assert_eq!(
                    edge_order(&wide, q, p, band).unwrap(),
                    by_direction.flip(),
                    "{what}, the other way"
                );
                let short = [sector(100.0 * band.zero())];
                assert_eq!(
                    cut_order(&short, p, q, band).unwrap(),
                    CutOrder::Apart(by_direction == Sign::Negative),
                    "{what}, tied"
                );
                let alone = |c: Cut<f64>| Cut::beside_none(0, c.line);
                let tied = comes_before(&short, alone(p), alone(q), band).expect_err("a tie");
                assert!(
                    matches!(
                        tied.escalated(),
                        Some((BooleanDecision::Coincidence(Coincide::Sectors, _), _))
                    ),
                    "{what}, with no edge between: {tied:?}"
                );
            }
        }
    }

    /// **[`arc_holders`]' readings, and the chain [`held_by`] reads
    /// off them.** Six walk positions:
    /// - three nested arcs: each is held by the shortest arc round it;
    /// - a six-crossing pair nested in its walk: a fan from 1 to 4 holds
    ///   a strut from 2 to 3 beside a fan from 5 to 0; with the fan from
    ///   4 to 1 it holds the other fan and not the strut;
    /// - two runs each holding the other's ends cover the walk, and
    ///   refuse;
    /// - two pairs crossing refuse, and so do pairs that cross and cover
    ///   at once;
    /// - no run: no holder.
    #[test]
    fn arc_holders_nest_the_runs_and_refuse_a_cover() {
        assert_eq!(
            arc_holders(&[[0, 5], [1, 4], [2, 3]]),
            Ok(vec![None, Some(0), Some(1)]),
            "nested: the innermost holder"
        );
        assert_eq!(
            arc_holders(&[[1, 4], [2, 3], [5, 0]]),
            Ok(vec![None, Some(0), None]),
            "the plan's nesting"
        );
        assert_eq!(
            arc_holders(&[[4, 1], [2, 3], [5, 0]]),
            Ok(vec![None, None, Some(0)]),
            "the complement holds the run outside it, and leaves the one inside"
        );
        assert_eq!(
            arc_holders(&[[0, 5], [4, 1]]),
            Err(ArcRefusal::Cover),
            "two runs each holding the other's ends cover the walk"
        );
        assert_eq!(
            arc_holders(&[[0, 2], [1, 3]]),
            Err(ArcRefusal::Crossing),
            "crossing"
        );
        assert_eq!(
            arc_holders(&[[5, 4], [3, 1], [0, 2]]),
            Err(ArcRefusal::Crossing),
            "crossing and covering: the pairs cross whichever way each runs"
        );
        assert_eq!(arc_holders(&[]), Ok(vec![]), "no run");
        let held = held_by(&[None, Some(0), Some(1)], &[false, true, false]);
        assert_eq!(
            held.iter()
                .map(|h| h.map(|h| (h.depth, h.fan, h.by_strut)))
                .collect::<Vec<_>>(),
            vec![None, Some((1, Some(0), false)), Some((2, Some(0), true))],
            "depth, innermost fan, and whether a strut holds it directly"
        );
    }

    /// **F12 guard 1 over six survivors.** Review r1's trace of the
    /// 343° notch: A pairs `(0, 3) (2, 4) (5, 1)`, and B reads them at
    /// positions `(2, 5) (0, 1) (4, 3)`. The first pair runs forward from
    /// 2 to 5 and holds the third, which runs from 3 to 4; the second is
    /// adjacent and held by none. Two pairs that cross in B's walk order
    /// are no two simple links' crossings: refused.
    #[test]
    fn f12_run_holders_nest_a_pair_and_refuse_a_crossing() {
        let pairs = [(0, 3), (2, 4), (5, 1)];
        let b_pos = [2, 3, 0, 5, 1, 4];
        let ways =
            |pos: &[usize]| pairs.map(|(i0, i1)| walk_run(6, pos[i0], pos[i1]).unwrap_or(false));
        assert_eq!(ways(&b_pos), [false, false, true], "nested: the ways round");
        assert_eq!(
            run_holders(&pairs, &b_pos, &ways(&b_pos)),
            Ok(vec![None, None, Some(0)]),
            "nested"
        );
        // The same pairs read from B's other start: the holder now runs
        // backward from its later germ.
        let turned = b_pos.map(|p| (p + 3) % 6);
        assert_eq!(
            ways(&turned),
            [true, false, true],
            "read from another start"
        );
        assert_eq!(
            run_holders(&pairs, &turned, &ways(&turned)),
            Ok(vec![None, Some(0), None]),
            "nested, read from another start"
        );
        assert_eq!(
            run_holders(&[(0, 2), (1, 3)], &[0, 1, 2, 3], &[false, false]),
            Err(ArcRefusal::Crossing),
            "crossing"
        );
        assert_eq!(
            run_holders(&[(0, 1), (2, 3)], &[0, 1, 2, 3], &[false, false]),
            Ok(vec![None, None]),
            "four, adjacent"
        );
    }

    /// Every perfect matching of `0..n`, crossing or not.
    fn matchings(pts: &[usize]) -> Vec<Vec<(usize, usize)>> {
        let Some((&a, rest)) = pts.split_first() else {
            return vec![Vec::new()];
        };
        let mut out = Vec::new();
        for j in 0..rest.len() {
            let others: Vec<usize> = rest
                .iter()
                .enumerate()
                .filter(|&(k, _)| k != j)
                .map(|(_, &p)| p)
                .collect();
            for mut m in matchings(&others) {
                m.insert(0, (a, rest[j]));
                out.push(m);
            }
        }
        out
    }

    /// **[`run_holders`] over every matching a walk can read, to ten
    /// crossings.** A pairing is laid out with each germ at its own B
    /// position, read from every start round the walk and with each pair
    /// either way round. For every non-crossing one: each run walks
    /// forward from its from-germ past whole pairs only (the runs nest
    /// or are disjoint), a run whose germs wrap the walk's origin holds
    /// nothing, and a run's holder is the innermost run that holds its
    /// germs, by containment. A pairing is refused exactly when two of
    /// its pairs cross (every perfect matching to eight).
    #[test]
    fn run_holders_nest_every_non_crossing_matching_and_refuse_every_crossing_one() {
        let crosses = |p: (usize, usize), q: (usize, usize)| {
            let ((a, b), (c, d)) = ((p.0.min(p.1), p.0.max(p.1)), (q.0.min(q.1), q.0.max(q.1)));
            (a < c && c < b) != (a < d && d < b)
        };
        let mut readings = 0;
        let mut deepest = 0;
        for n in [4usize, 6, 8, 10] {
            let all = matchings(&(0..n).collect::<Vec<_>>());
            for m in &all {
                let crossing = m
                    .iter()
                    .enumerate()
                    .any(|(k, &p)| m[k + 1..].iter().any(|&q| crosses(p, q)));
                if crossing {
                    if n <= 8 {
                        let b_pos: Vec<usize> = (0..n).collect();
                        let ways = vec![false; m.len()];
                        assert_eq!(
                            run_holders(m, &b_pos, &ways),
                            Err(ArcRefusal::Crossing),
                            "crossing {m:?}"
                        );
                    }
                    continue;
                }
                for rot in 0..n {
                    for flips in 0..1u32 << (n / 2) {
                        readings += 1;
                        let pairs: Vec<(usize, usize)> = m
                            .iter()
                            .enumerate()
                            .map(|(k, &(x, y))| {
                                let (x, y) = ((x + rot) % n, (y + rot) % n);
                                if flips >> k & 1 == 1 { (y, x) } else { (x, y) }
                            })
                            .collect();
                        let b_pos: Vec<usize> = (0..n).collect();
                        let ways: Vec<bool> = pairs
                            .iter()
                            .map(|&(i0, i1)| walk_run(n, b_pos[i0], b_pos[i1]).unwrap_or(false))
                            .collect();
                        let runs = run_holders(&pairs, &b_pos, &ways)
                            .unwrap_or_else(|e| panic!("refused {pairs:?}: {e:?}"));
                        let span = |k: usize| {
                            let (i0, i1) = pairs[k];
                            if ways[k] { (i1, i0) } else { (i0, i1) }
                        };
                        // The positions a run walks past, forward.
                        let past = |k: usize| {
                            let (from, to) = span(k);
                            let mut out = Vec::new();
                            let mut p = (from + 1) % n;
                            while p != to {
                                out.push(p);
                                p = (p + 1) % n;
                            }
                            out
                        };
                        for k in 0..pairs.len() {
                            let held = past(k);
                            let (from, to) = span(k);
                            assert!(
                                from < to || held.is_empty(),
                                "{pairs:?}: run {k} wraps the origin and holds {held:?}"
                            );
                            for (j, &(x, y)) in pairs.iter().enumerate() {
                                assert!(
                                    j == k || held.contains(&x) == held.contains(&y),
                                    "{pairs:?}: run {k} holds half of pair {j}"
                                );
                            }
                            let holders: Vec<usize> = (0..pairs.len())
                                .filter(|&o| o != k && past(o).contains(&pairs[k].0))
                                .collect();
                            let innermost = holders.iter().copied().find(|&o| {
                                holders
                                    .iter()
                                    .all(|&q| q == o || past(q).contains(&pairs[o].0))
                            });
                            assert_eq!(runs[k], innermost, "{pairs:?}: run {k}'s holder");
                            deepest = deepest.max(holders.len());
                        }
                    }
                }
            }
        }
        assert_eq!(readings, 2 * 4 * 4 + 5 * 6 * 8 + 14 * 8 * 16 + 42 * 10 * 32);
        // Five chords nested in one another nest four deep, but the
        // outermost wraps the walk's origin and holds nothing there.
        assert_eq!(deepest, 3, "ten crossings nest three deep");
    }

    /// F12 at mechanism level: four survivors, two consecutive record
    /// pairs, each a strut in BOTH solids, on real cube vertices but
    /// synthetic sectors. Every germ runs along `+y`, so nothing orders
    /// two germs in one sector entry: the walk order ([`walk_order`])
    /// refuses them, before any mint. Four
    /// survivors at one vertex pair in real geometry are
    /// `four-germ-vertex-pairs-run-b-in-a-order`'s (JOIN, closed by PR 4036).
    #[test]
    fn f12_four_unordered_struts_refuse_before_any_mint() {
        use SideCode::{In, Out};
        let mk = |a: usize, b: usize, sa, sb| PairRecord {
            a,
            b,
            sa,
            sb,
            intersect: true,
            coincident: None,
            ray: None,
            unplaced: None,
            silent: [false; 2],
            membership: false,
        };
        let mut abody = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let mut bbody = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        // A and B sector fans on NON-parallel face planes (the germ
        // direction z×x = +y is uniquely within both — `germ_dir`
        // refuses coplanar sector pairs by design).
        let sectors_of = |body: &Body<f64>,
                          normal: geom_brep::OutwardNormal<f64>,
                          start: geom_core::Vec3<f64>,
                          end: geom_core::Vec3<f64>| {
            let (vk, v) = body.vertices().next().unwrap();
            let orbit = body.vertex_orbit(v.emanating.unwrap()).unwrap();
            let secs: Vec<BoolSector<f64>> = orbit
                .iter()
                .map(|&he| BoolSector {
                    carried: None,
                    he,
                    start,
                    end,
                    start_reach: crate::boolean::sectors::BoundSupport::Extent(
                        geom_core::test_support::fixture_lever(1.0),
                    ),
                    end_reach: crate::boolean::sectors::BoundSupport::Extent(
                        geom_core::test_support::fixture_lever(1.0),
                    ),
                    face: body.face_of_half_edge(he).unwrap(),
                    at_vertex: crate::star::StarFace::Tangent(normal),
                    arm: geom_core::test_support::fixture_lever(1.0),
                    bend: crate::bound_side::FaceBend::Plane,
                })
                .collect();
            (vk, secs)
        };
        // Proper quarter sectors on non-parallel planes, each holding the
        // germ line `z × x = +y` strictly inside: A's codes (Out, In), B's
        // their flip, as a crossing's are.
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let (va, a_sectors) = sectors_of(
            &abody,
            geom_brep::OutwardNormal::from_chart(
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_brep::FaceSense::ALONG,
            ),
            geom_core::Vec3::new(h, h, 0.0),
            geom_core::Vec3::new(-h, h, 0.0),
        );
        let (vb, b_sectors) = sectors_of(
            &bbody,
            geom_brep::OutwardNormal::from_chart(
                geom_core::Vec3::new(1.0, 0.0, 0.0),
                geom_brep::FaceSense::ALONG,
            ),
            geom_core::Vec3::new(0.0, h, -h),
            geom_core::Vec3::new(0.0, h, h),
        );
        let contact = VvContact { a: va, b: vb };
        // Two pairs of records, each pair two crossings in one sector entry
        // of both solids, every germ along `+y`.
        let (a, b) = ((Out, In), (In, Out));
        let recs = vec![
            mk(0, 0, a, b),
            mk(0, 1, a, b),
            mk(1, 1, a, b),
            mk(1, 2, a, b),
        ];
        let edges = (abody.edges().count(), bbody.edges().count());
        let err = insert_null_pairs(
            &mut abody,
            &mut bbody,
            contact,
            &a_sectors,
            &b_sectors,
            &recs,
            &recs,
            &crate::boolean::GluedPairs::default(),
            &crate::boolean::ReductionContacts::default(),
            BooleanOp::Union,
            geom_core::Band::linear(Tol::witness()).unwrap(),
        )
        .expect_err("nothing orders the struts' germs");
        assert!(
            matches!(
                err.escalated(),
                Some((BooleanDecision::Coincidence(Coincide::Sectors, _), diag))
                    if diag.predicate == Some(crate::star::GermOrderRead::Order.erased())
            ),
            "{err:?}"
        );
        assert_eq!(
            (abody.edges().count(), bbody.edges().count()),
            edges,
            "no null edge minted"
        );
        crate::validate::validate(&abody).unwrap();
        crate::validate::validate(&bbody).unwrap();
    }

    /// **The germ line is the kernel's own re-reading**: two sector
    /// faces whose normals part by an in-band angle at the sectors' arm
    /// escalate as [`SelfCheck::GermLine`], ending as a defect (their
    /// crossing record needed this margin definitely positive upstream),
    /// never as a coincidence with a tolerance.
    #[test]
    fn an_in_band_germ_line_is_the_kernels_own_check() {
        use super::super::sectors::BoundSupport;
        use geom_brep::OutwardNormal;
        use geom_core::{KERNEL_DEFECT_ENDING, Point3};
        let band = Band::linear(Tol::witness()).unwrap();
        let mid = (band.zero() + band.escalate()) / 2.0;
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let sector = |normal: Vec3<f64>| BoolSector {
            carried: None,
            he: HalfEdgeKey::default(),
            start: x,
            end: y,
            start_reach: BoundSupport::Chord {
                base: o,
                far: o + x,
            },
            end_reach: BoundSupport::Chord {
                base: o,
                far: o + y,
            },
            face: FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                normal,
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let (sa, sb) = (
            sector(Vec3::new(0.0, 0.0, 1.0)),
            sector(Vec3::new(mid.sin(), 0.0, mid.cos())),
        );
        // A crossing's B codes are the flip of its A codes.
        let codes = (SideCode::Out, SideCode::In);
        let err =
            germ_dir((&sa, codes), (&sb, (codes.1, codes.0)), None, band).expect_err("in band");
        assert!(
            matches!(
                err,
                BooleanError::Escalated(asked) if matches!(asked.decision(), BooleanDecision::SelfCheck(SelfCheck::GermLine))
            ),
            "{err:?}"
        );
        assert!(
            err.render(geom_brep::recourse::Reading::Build)
                .ends_with(KERNEL_DEFECT_ENDING),
            "{err_at}",
            err_at = err.render(geom_brep::recourse::Reading::Build)
        );
    }

    /// The strut order ranks two germs by their angle from the arrival
    /// edge inside the sector, past a half-turn too. The sector sweeps
    /// from the arrival edge `+x` clockwise about `+z`, so `-y` lies 90°
    /// in, `-x` 180° and `+y` 270°. Each row's answer is whether the
    /// first germ is the nearer; a cosine alone answers the far row the
    /// other way round.
    #[test]
    fn the_strut_order_reads_angles_past_a_half_turn() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (e, n) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let at = |deg: f64| {
            let t = -deg.to_radians();
            Vec3::new(t.cos(), t.sin(), 0.0)
        };
        for (g0, g1, first_nearer, row) in [
            (45.0, 90.0, true, "both in the near half-turn"),
            (90.0, 45.0, false, "both in the near half-turn, swapped"),
            (90.0, 270.0, true, "one in each half-turn"),
            (270.0, 90.0, false, "one in each half-turn, swapped"),
            (
                180.0,
                270.0,
                true,
                "both in the far half-turn, one on its bound",
            ),
            (270.0, 180.0, false, "both in the far half-turn, swapped"),
            (300.0, 225.0, false, "both strictly in the far half-turn"),
        ] {
            assert_eq!(
                strut_order(
                    (up(e), geom_core::test_support::fixture_lever(1.0)),
                    n,
                    (up(at(g0)), up(at(g1))),
                    geom_core::test_support::fixture_lever(1.0),
                    || Ok(None),
                    band
                )
                .unwrap(),
                first_nearer,
                "{row}: germs at {g0}° and {g1}°"
            );
        }
    }

    /// REVIEW (join/reflex-corner-review): two germs decidedly apart in
    /// angle (each germ's side `(g × e)·n` decides at these spacings),
    /// but both beside a half-turn bound, where the cosine is flat: the
    /// cosine difference is second order in the spacing and falls inside
    /// the band. The strut order must then either order them rightly or
    /// escalate; a decided zero read as "the second is nearer" is a
    /// silent wrong pick. The spacing, 0.001°, is 1.7e-5 at the unit
    /// arm: some 17 000 bands; the cross product of the two germs,
    /// `(g0 × g1)·n`, reads it to first order.
    #[test]
    fn review_the_strut_order_never_misorders_germs_beside_a_half_turn_bound() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (e, n) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let at = |deg: f64| {
            let t = -deg.to_radians();
            Vec3::new(t.cos(), t.sin(), 0.0)
        };
        let mut wrong = Vec::new();
        for (g0, g1) in [
            (0.001, 0.002),
            (179.998, 179.999),
            (180.0, 180.001),
            (180.001, 180.002),
            (0.002, 0.001),
            (180.001, 180.0),
        ] {
            let truth = g0 < g1;
            match strut_order(
                (up(e), geom_core::test_support::fixture_lever(1.0)),
                n,
                (up(at(g0)), up(at(g1))),
                geom_core::test_support::fixture_lever(1.0),
                || Ok(None),
                band,
            ) {
                Ok(got) if got != truth => wrong.push(format!("{g0}°/{g1}°: got {got}")),
                _ => {}
            }
        }
        assert!(wrong.is_empty(), "silently misordered: {wrong:?}");
    }

    fn up(d: Vec3<f64>) -> Leaned<f64> {
        Leaned::upright(d)
    }

    /// One physical sector, `x` to `y` about `+z`, and a cut in it at walk
    /// position `p` (`0..100`, the walk running from `y` toward `x`).
    fn strut_sector() -> Vec<BoolSector<f64>> {
        use super::super::sectors::BoundSupport;
        let reach = || BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0));
        vec![BoolSector {
            carried: None,
            he: HalfEdgeKey::default(),
            start: Vec3::new(1.0, 0.0, 0.0),
            end: Vec3::new(0.0, 1.0, 0.0),
            start_reach: reach(),
            end_reach: reach(),
            face: FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(geom_brep::OutwardNormal::from_chart(
                Vec3::new(0.0, 0.0, 1.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        }]
    }

    fn strut_at(p: u32) -> Cut<f64> {
        let t = (90.0 - 0.8 * f64::from(p)).to_radians();
        Cut::beside_none(0, up(Vec3::new(t.cos(), t.sin(), 0.0)))
    }

    /// **Crossing struts hold each other not** (the FULL review on PR 6871,
    /// finding 2): segments `(10, 50)` and `(30, 70)` cross, so neither
    /// holds the other, as on main, and `holds_whole` answers so rather
    /// than refuse; `(10, 70)` holds `(30, 50)` and not the other way.
    /// The shared-vertex mint's innermost-holder search reads each hung
    /// strut through `holds_whole`, so a crossing hung strut is no holder
    /// there either.
    #[test]
    fn crossing_struts_hold_each_other_not() {
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let secs = strut_sector();
        let seg = |lo, hi, code| (strut_at(lo), strut_at(hi), code);
        let (a, b) = (seg(10, 50, SideCode::Out), seg(30, 70, SideCode::Out));
        assert!(
            !holds_whole(&secs, a, b, band).unwrap(),
            "(10,50) does not hold (30,70)"
        );
        assert!(
            !holds_whole(&secs, b, a, band).unwrap(),
            "(30,70) does not hold (10,50)"
        );
        let (outer, inner) = (seg(10, 70, SideCode::Out), seg(30, 50, SideCode::Out));
        assert!(
            holds_whole(&secs, outer, inner, band).unwrap(),
            "(10,70) holds (30,50)"
        );
        assert!(
            !holds_whole(&secs, inner, outer, band).unwrap(),
            "(30,50) holds not (10,70)"
        );
    }

    /// **The struts' end order is total, ties included**: over every set of
    /// three nested-or-apart segments on positions `{10, 30, 50, 70}`,
    /// ends shared freely and a doubly tied pair carrying opposite codes,
    /// [`end_before`] is antisymmetric and transitive on the six ends, so
    /// [`strut_tree`]'s insertion sort reads one order whatever the
    /// segments' order, and the tree it reads nests as containment says.
    #[test]
    fn the_struts_end_order_is_total_with_ties() {
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let secs = strut_sector();
        let ps = [10u32, 30, 50, 70];
        let mut spans = Vec::new();
        for (i, &lo) in ps.iter().enumerate() {
            for &hi in &ps[i + 1..] {
                spans.push((lo, hi));
            }
        }
        // Two spans nest (an end shared counts inside), lie apart (an end
        // shared counts apart), or cross.
        let crosses = |(a, b): (u32, u32), (c, d): (u32, u32)| {
            (a < c && c < b && b < d) || (c < a && a < d && d < b)
        };
        let mut sets = 0;
        for x in 0..spans.len() {
            for y in x..spans.len() {
                for z in y..spans.len() {
                    let set = [spans[x], spans[y], spans[z]];
                    if (0..3).any(|i| (i + 1..3).any(|j| crosses(set[i], set[j]))) {
                        continue;
                    }
                    // Doubly tied pairs alternate codes; a triple tie has
                    // no order, and is skipped.
                    if set[0] == set[1] && set[1] == set[2] {
                        continue;
                    }
                    let codes = [SideCode::Out, SideCode::In, SideCode::Out];
                    let mut segs: Vec<Segment<f64>> = set
                        .iter()
                        .zip(codes)
                        .map(|(&(lo, hi), c)| (strut_at(lo), strut_at(hi), c))
                        .collect();
                    if set[0] == set[2] {
                        segs[2].2 = SideCode::In;
                        segs[1].2 = SideCode::Out;
                        if set[0] == set[1] {
                            continue;
                        }
                    }
                    let before = |p: usize, q: usize| end_before(&secs, &segs, p, q, band).unwrap();
                    for p in 0..6 {
                        for q in 0..6 {
                            if p == q {
                                continue;
                            }
                            assert_ne!(
                                before(p, q),
                                before(q, p),
                                "{set:?}: ends {p}, {q} antisymmetric"
                            );
                            for r in 0..6 {
                                if r != p && r != q && before(p, q) && before(q, r) {
                                    assert!(
                                        before(p, r),
                                        "{set:?}: ends {p} < {q} < {r} transitive"
                                    );
                                }
                            }
                        }
                    }
                    let tree = strut_tree(&secs, &segs, band)
                        .unwrap()
                        .unwrap_or_else(|| panic!("{set:?}: non-crossing segments nest"));
                    assert_eq!(tree.len(), 3, "{set:?}: one strut per segment");
                    sets += 1;
                }
            }
        }
        assert!(sets > 20, "the enumeration reached {sets} sets");
    }

    /// The face line of the plane through the z axis whose normal lies
    /// at `deg`, tipped by `tilt` toward −z, with the upright plane whose
    /// normal lies at 30°, pointing down: their germ, with its lean.
    fn germ_beside_30(deg: f64, tilt: f64) -> Leaned<f64> {
        let at = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            Vec3::new(c, s, 0.0)
        };
        let n_a = (at(deg) + Vec3::new(0.0, 0.0, -tilt)).normalize();
        let g = Leaned::of_line(n_a.cross(at(30.0)));
        if g.dir.z > 0.0 { g.reversed() } else { g }
    }

    /// **A germ's side of the arrival edge decides as upright under a
    /// tilt within the zero**: two faces 10° apart, one tipped 0.2·zero,
    /// their germ read against the edge down their shared bound at its
    /// reach 1.23 (`germ_side`). Read unit, the germ is steeper than
    /// the tilt by `1/sin 10° = 5.76` and the side reads in band; levered
    /// by its lean, it reads the edge's far end off the tilted face, a
    /// quarter of the zero.
    #[test]
    fn a_germ_tilted_within_the_zero_sides_the_arrival_edge_as_upright() {
        let band = Band::linear(Tol::witness()).unwrap();
        let at = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            Vec3::new(c, s, 0.0)
        };
        let down = up(Vec3::new(0.0, 0.0, -1.0));
        let order = |g| {
            strut_order(
                (down, geom_core::test_support::fixture_lever(1.23)),
                at(30.0),
                (g, up(at(120.0))),
                geom_core::test_support::fixture_lever(0.11),
                || Ok(None),
                band,
            )
        };
        let upright = order(germ_beside_30(20.0, 0.0)).unwrap();
        let tilted = germ_beside_30(20.0, 0.2 * band.zero());
        assert_eq!(order(tilted).ok(), Some(upright), "tilted as upright");
        assert!(
            order(up(tilted.dir)).is_err(),
            "the unit germ reads in band"
        );
    }

    /// **Face lines tilted within the zero decide as upright, against an
    /// edge and against each other**. Face `b` is `z = 0`; each germ is
    /// its line with a face leaning `φ` off it about an axis in it, for
    /// `φ` from 1° to 90°, read at levers 0.01, 1.23 and 100. Against an
    /// edge (`strut_order`'s side) the edge lies along the germ (Zero), 30
    /// zeros off it at the lever, or square to it; two germs
    /// (`walks_after`) lie along one line or 30 zeros apart. Each face is
    /// tipped by ±0.2 or ±0.9 of the zero at the lever, about its line
    /// with `b` or square to it, and `b` itself likewise. One tilted
    /// direction decides as upright; two tilted at once may add past the
    /// zero and escalate, as two edges' tilts do, but never read another
    /// definite order. Read unit, 30 zeros at `φ = 1°` would be lost.
    #[test]
    fn face_lines_tilted_within_the_zero_decide_as_upright() {
        let band = Band::linear(Tol::witness()).unwrap();
        let z = band.zero();
        let flat = Vec3::new(0.0, 0.0, 1.0);
        let germ = |n_a: Vec3<f64>, n_b: Vec3<f64>| {
            let g = Leaned::of_line(n_a.normalize().cross(n_b.normalize()));
            if g.dir.x < 0.0 { g.reversed() } else { g }
        };
        let phis = [1.0f64, 5.0, 10.0, 30.0, 90.0];
        let tilts = [0.2, -0.2, 0.9, -0.9];
        let (mut read, mut definite, mut moved) = (0usize, 0usize, Vec::new());
        for &phi in &phis {
            let (sp, cp) = phi.to_radians().sin_cos();
            let a0 = Vec3::new(0.0, -sp, cp);
            for lever in [0.01, 1.23, 100.0] {
                let s30 = 30.0 * z / (lever * sp);
                let mut thetas = vec![0.0, std::f64::consts::FRAC_PI_2];
                if s30 < 0.5 {
                    thetas.extend([s30.asin(), -s30.asin()]);
                }
                for theta in thetas {
                    let e = up(Vec3::new(theta.cos(), theta.sin(), 0.0));
                    let far =
                        up((Vec3::new(theta.sin(), -theta.cos(), 0.0) + e.dir * 0.3).normalize());
                    let side = |g, n_b| {
                        strut_order(
                            (e, geom_core::test_support::fixture_lever(lever)),
                            n_b,
                            (g, far),
                            geom_core::test_support::fixture_lever(lever),
                            || Ok(None),
                            band,
                        )
                        .ok()
                    };
                    let upright = side(germ(a0, flat), flat);
                    definite += usize::from(theta != 0.0 && upright.is_some());
                    for (axis, t) in (0..4).flat_map(|axis| tilts.map(|t| (axis, t))) {
                        let d = t * z / lever;
                        let (n_a, n_b) = match axis {
                            0 => (a0 + Vec3::new(d, 0.0, 0.0), flat),
                            1 => (a0 + Vec3::new(0.0, d * cp, d * sp), flat),
                            2 => (a0, flat + Vec3::new(d, 0.0, 0.0)),
                            _ => (a0, flat + Vec3::new(0.0, d, 0.0)),
                        };
                        read += 1;
                        let tilted = side(germ(n_a, n_b), n_b.normalize());
                        if tilted != upright {
                            moved.push(format!("edge φ {phi} L {lever} θ {theta:e} axis {axis} t {t}: {upright:?} → {tilted:?}"));
                        }
                    }
                }
                for &phi1 in &phis {
                    let (s1, c1) = phi1.to_radians().sin_cos();
                    let s30 = 30.0 * z / (lever * sp.min(s1));
                    let entry = BoolSector {
                        carried: None,
                        he: HalfEdgeKey::default(),
                        start: Vec3::new(1.0, -1.0, 0.0),
                        end: Vec3::new(1.0, 1.0, 0.0),
                        start_reach: crate::boolean::sectors::BoundSupport::Extent(
                            geom_core::test_support::fixture_lever(lever),
                        ),
                        end_reach: crate::boolean::sectors::BoundSupport::Extent(
                            geom_core::test_support::fixture_lever(lever),
                        ),
                        face: FaceKey::default(),
                        at_vertex: crate::star::StarFace::Tangent(
                            geom_brep::OutwardNormal::from_chart(flat, geom_brep::FaceSense::ALONG),
                        ),
                        arm: geom_core::test_support::fixture_lever(lever),
                        bend: crate::bound_side::FaceBend::Plane,
                    };
                    for psi in [0.0, s30.asin()].into_iter().filter(|_| s30 < 0.5) {
                        let (sy, cy) = psi.sin_cos();
                        let turn =
                            |v: Vec3<f64>| Vec3::new(cy * v.x - sy * v.y, sy * v.x + cy * v.y, v.z);
                        let a1 = turn(Vec3::new(0.0, s1, c1));
                        let walk = |d0: f64, d1: f64| {
                            let g0 = germ(a0 + Vec3::new(d0, 0.0, 0.0), flat);
                            let g1 = germ(a1 + turn(Vec3::new(d1, 0.0, 0.0)), flat);
                            walks_after(&entry, g0, g1, band).ok().map(Walk::sign)
                        };
                        let upright = walk(0.0, 0.0);
                        assert!(
                            upright.is_some(),
                            "germs φ {phi}/{phi1} L {lever} ψ {psi:e}: upright decides"
                        );
                        definite += usize::from(psi != 0.0);
                        for (t0, t1) in tilts
                            .iter()
                            .flat_map(|&t0| tilts.map(|t1| (t0, t1)))
                            .chain(tilts.iter().flat_map(|&t| [(t, 0.0), (0.0, t)]))
                        {
                            read += 1;
                            let tilted = walk(t0 * z / lever, t1 * z / lever);
                            let one = t0 == 0.0 || t1 == 0.0;
                            if tilted != upright && (one || tilted.is_some()) {
                                moved.push(format!("germs φ {phi}/{phi1} L {lever} ψ {psi:e} t {t0}/{t1}: {upright:?} → {tilted:?}"));
                            }
                        }
                    }
                }
            }
        }
        assert!(
            moved.is_empty(),
            "{} of {read} readings moved: {:#?}",
            moved.len(),
            &moved[..moved.len().min(20)]
        );
        assert!(definite > 0, "definite upright readings among {read}");
    }

    /// **The strut order and the walk agree within an entry**
    /// ([`walk_faces_first`] reads the one, [`walks_before`] the other). A
    /// physical sector of 60° to 350° from its arrival edge, bisected at
    /// its middle where it is a half-turn or more as `build_sectors`
    /// does: for every two germs on a 7° grid inside one entry,
    /// [`strut_order`] (against the arrival edge) puts first the germ
    /// [`walks_after`] (round the entry) puts first.
    #[test]
    fn the_strut_order_agrees_with_the_walk_within_an_entry() {
        use super::super::sectors::BoundSupport;
        let band = Band::linear(Tol::witness()).unwrap();
        let (e, n) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let at = |deg: f64| {
            let t = -deg.to_radians();
            Vec3::new(t.cos(), t.sin(), 0.0)
        };
        let entry = BoolSector {
            carried: None,
            he: HalfEdgeKey::default(),
            start: at(1.0),
            end: e,
            start_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0)),
            end_reach: BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0)),
            face: FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(geom_brep::OutwardNormal::from_chart(
                n,
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let mut pairs = 0;
        for alpha in [60.0, 179.0, 181.0, 270.0, 350.0] {
            let entries: Vec<(f64, f64)> = if alpha >= 180.0 {
                vec![(0.0, alpha / 2.0), (alpha / 2.0, alpha)]
            } else {
                vec![(0.0, alpha)]
            };
            for (lo, hi) in entries {
                let grid: Vec<f64> = (1..)
                    .map(|k| lo + 7.0 * f64::from(k) - 3.5)
                    .take_while(|&d| d < hi)
                    .filter(|&d| d > lo && (d - 180.0).abs() > 1.0)
                    .collect();
                for &d0 in &grid {
                    for &d1 in grid.iter().filter(|&&d1| d1 != d0) {
                        let walk = walks_after(&entry, up(at(d0)), up(at(d1)), band)
                            .unwrap()
                            .sign();
                        assert_ne!(walk, Sign::Zero, "{alpha}°: {d0}° then {d1}°");
                        let strut = strut_order(
                            (up(e), geom_core::test_support::fixture_lever(1.0)),
                            n,
                            (up(at(d0)), up(at(d1))),
                            geom_core::test_support::fixture_lever(1.0),
                            || Ok(None),
                            band,
                        )
                        .unwrap();
                        assert_eq!(walk == Sign::Negative, strut, "{alpha}°: {d0}° then {d1}°");
                        assert_eq!(strut, d0 < d1, "{alpha}°: {d0}° then {d1}°");
                        pairs += 1;
                    }
                }
            }
        }
        assert!(pairs > 1000, "{pairs} pairs");
    }

    /// **A germ along a curved arrival edge's tangent is met first.** A
    /// corner of a half-turn, bisected as `build_sectors` does, its
    /// arrival bound the edge's departure tangent `e`: a germ leaving
    /// along `e` (a section tangent to the edge there, the pinch of two
    /// rims on tangent walls) lies at the bound, before every germ
    /// inside the entry, and [`walk_faces_first`] says so either way
    /// round. An anchor off the bound, such as the edge's chord, which
    /// lies inside the corner, reads it past a full half-turn.
    #[test]
    fn a_germ_along_the_arrival_tangent_is_met_first() {
        use super::super::sectors::BoundSupport;
        let band = Band::linear(Tol::witness()).unwrap();
        let (e, n) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let at = |deg: f64| {
            let t = -deg.to_radians();
            Vec3::new(t.cos(), t.sin(), 0.0)
        };
        let sector = |end: f64, end_reach, start: f64, start_reach| BoolSector {
            carried: None,
            he: HalfEdgeKey::default(),
            start: at(start),
            end: at(end),
            start_reach,
            end_reach,
            face: FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(geom_brep::OutwardNormal::from_chart(
                n,
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let sectors = [
            sector(
                0.0,
                BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0)),
                90.0,
                BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0)),
            ),
            sector(
                90.0,
                BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(1.0)),
                180.0,
                BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0)),
            ),
        ];
        for inside in [10.0, 45.0, 80.0] {
            let along = Cut::beside_none(0, up(e));
            let other = Cut::beside_none(0, up(at(inside)));
            assert!(
                walk_faces_first(&sectors, along, other, band).unwrap(),
                "along the tangent, then {inside}°"
            );
            assert!(
                !walk_faces_first(&sectors, other, along, band).unwrap(),
                "{inside}°, then along the tangent"
            );
        }
    }

    /// REVIEW (join/reflex-corner-review): an arrival edge along the
    /// face normal (the synthetic sectors of `f12_four_survivor_pairing`)
    /// leaves every germ's side, its along-reading and the cosine
    /// difference a decided zero. Nothing then orders the germs, and
    /// the order must escalate rather than answer.
    #[test]
    fn review_the_strut_order_escalates_when_nothing_orders_the_germs() {
        let band = Band::linear(Tol::witness()).unwrap();
        let n = Vec3::new(0.0, 0.0, 1.0);
        let germs = (up(Vec3::new(1.0, 0.0, 0.0)), up(Vec3::new(0.0, -1.0, 0.0)));
        let got = strut_order(
            (up(n), geom_core::test_support::fixture_lever(1.0)),
            n,
            germs,
            geom_core::test_support::fixture_lever(1.0),
            || Ok(None),
            band,
        );
        assert!(
            got.is_err(),
            "decided with no comparand away from zero: {got:?}"
        );
    }

    /// **Two germs along one direction take the caller's tie, and only
    /// at a decided zero.** Both along `+y`, in one half-turn of
    /// `e = +x` about `+z`: the tie's sign of `(g0 × g1)·n` one order down
    /// orders them (`Negative`: `g0` first), and a tie that reads nothing
    /// or reads them alike refuses as the sectors' coincidence. Two germs
    /// apart, or in band of each other, never read the tie. Red if the
    /// tie's sign is read the other way round, or read away from a zero.
    #[test]
    fn the_strut_order_reads_the_callers_tie_only_at_a_decided_zero() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (e, n) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let y = Vec3::new(0.0, 1.0, 0.0);
        let tie = |sign: Option<Sign>| move || Ok(sign);
        assert_eq!(
            strut_order(
                (up(e), geom_core::test_support::fixture_lever(1.0)),
                n,
                (up(y), up(y)),
                geom_core::test_support::fixture_lever(1.0),
                tie(Some(Sign::Negative)),
                band
            )
            .ok(),
            Some(true),
            "g1 curving clockwise of g0: g0 first"
        );
        assert_eq!(
            strut_order(
                (up(e), geom_core::test_support::fixture_lever(1.0)),
                n,
                (up(y), up(y)),
                geom_core::test_support::fixture_lever(1.0),
                tie(Some(Sign::Positive)),
                band
            )
            .ok(),
            Some(false),
            "g1 curving counterclockwise of g0: g1 first"
        );
        for (what, sign) in [("reads nothing", None), ("curves alike", Some(Sign::Zero))] {
            assert!(
                matches!(
                    strut_order(
                        (up(e), geom_core::test_support::fixture_lever(1.0)),
                        n,
                        (up(y), up(y)),
                        geom_core::test_support::fixture_lever(1.0),
                        tie(sign),
                        band
                    ),
                    Err(BooleanError::Escalated(asked)) if matches!(asked.decision(), super::super::BooleanDecision::Coincidence(Coincide::Sectors, _))
                ),
                "a tie that {what} refuses"
            );
        }
        let unread = || -> Result<Option<Sign>, BooleanError> { panic!("the tie was read") };
        let apart = Vec3::new(0.1, 1.0, 0.0).normalize();
        assert_eq!(
            strut_order(
                (up(e), geom_core::test_support::fixture_lever(1.0)),
                n,
                (up(y), up(apart)),
                geom_core::test_support::fixture_lever(1.0),
                unread,
                band
            )
            .ok(),
            Some(true),
            "germs apart are ordered at first order"
        );
        let near = Vec3::new(-2.0 * band.zero(), 1.0, 0.0).normalize();
        assert!(
            strut_order(
                (up(e), geom_core::test_support::fixture_lever(1.0)),
                n,
                (up(y), up(near)),
                geom_core::test_support::fixture_lever(1.0),
                unread,
                band
            )
            .is_err(),
            "germs in band of each other refuse without the tie"
        );
    }

    /// **A germ `θ` off the arrival edge, the edge long and the entry's
    /// arm short**: `θ` times the arm reads Zero, `θ` times the edge's
    /// reach definite, so the germ's half-turn is read at the edge's
    /// reach. The turn runs clockwise from the edge: just
    /// counterclockwise of it the germ lies at the turn's far end, after a
    /// germ square to the edge; just clockwise, at its near end, before
    /// it. Read at the arm both would lie along the edge, at angle 0,
    /// before it.
    #[test]
    fn a_germ_beside_a_long_arrival_edge_is_placed_at_the_edges_reach() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (e, n) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let arm = 100.0 * band.escalate();
        let theta = band.zero() / (10.0 * arm);
        let square = Vec3::new(0.0, 1.0, 0.0);
        let unread = || -> Result<Option<Sign>, BooleanError> { panic!("the tie was read") };
        for (side, first_nearer) in [(-1.0, true), (1.0, false)] {
            let g = Vec3::new(theta.cos(), side * theta.sin(), 0.0);
            assert_eq!(
                strut_order(
                    (up(e), geom_core::test_support::fixture_lever(1.0)),
                    n,
                    (up(g), up(square)),
                    geom_core::test_support::fixture_lever(arm),
                    unread,
                    band
                )
                .ok(),
                Some(first_nearer),
                "at the edge's reach, side {side}"
            );
            assert_eq!(
                strut_order(
                    (up(e), geom_core::test_support::fixture_lever(arm)),
                    n,
                    (up(g), up(square)),
                    geom_core::test_support::fixture_lever(arm),
                    unread,
                    band
                )
                .ok(),
                Some(true),
                "at the arm, side {side}"
            );
        }
    }

    /// **A germ tangent to a bound of its sector moves to the sector
    /// across that bound, and only there.** A's orbit is a cube's
    /// corner: sectors on `z = 0` (from `+x` to `+y`), `x = 0` (`+y` to
    /// `+z`) and `y = 0` (`+z` to `+x`), each `start` its successor's
    /// `end`. B's sector lies in the plane through `+y` that parts `+x`
    /// from `+z`, so the `z = 0` sector reads its `start` On. A germ there
    /// whose locus is the `x = 0` face moves one sector on; one whose
    /// locus is the `y = 0` face, which lies across no On bound, stays.
    /// Read from the `x = 0` sector, whose `end` is On, the germ moves one
    /// back to `z = 0`. A plane through `+y` that leaves `+x` and `+z` on
    /// one side reads the moved sector's far bound against the record's,
    /// which refuses.
    #[test]
    fn a_germ_tangent_to_a_bound_reads_in_the_sector_across_it() {
        use super::super::sectors::{BoundSupport, pair_codes};
        use crate::boolean::Locus;
        use geom_brep::OutwardNormal;
        use geom_core::Point3;
        let band = Band::linear(Tol::witness()).unwrap();
        let prism = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            Tol::witness(),
        );
        let faces: Vec<FaceKey> = prism.body.faces().map(|(f, _)| f).take(4).collect();
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let sector = |end: Vec3<f64>, start: Vec3<f64>, normal: Vec3<f64>, face| BoolSector {
            carried: None,
            he: HalfEdgeKey::default(),
            start,
            end,
            start_reach: BoundSupport::Chord {
                base: o,
                far: o + start,
            },
            end_reach: BoundSupport::Chord {
                base: o,
                far: o + end,
            },
            face,
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                normal,
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let a = [
            sector(x, y, -z, faces[0]),
            sector(y, z, -x, faces[1]),
            sector(z, x, -y, faces[2]),
        ];
        // Clean the On of a raw tuple to the opposite of its other code.
        let clean = |c: (SideCode, SideCode)| match c {
            (SideCode::On, k) | (k, SideCode::On) => {
                let other = if k == SideCode::In {
                    SideCode::Out
                } else {
                    SideCode::In
                };
                if c.0 == SideCode::On {
                    (other, k)
                } else {
                    (k, other)
                }
            }
            c => c,
        };
        let read = |n: Vec3<f64>, i: usize, locus: FaceKey| {
            let n = n.normalize();
            // B's sector in its plane, straddling A's faces' planes.
            let e = y.cross(n).normalize();
            let b = [sector(y - e, y + e, n, faces[3])];
            let (sa, sb) = pair_codes(&a[i], &b[0], None, band).unwrap();
            let raw = PairRecord {
                a: i,
                b: 0,
                sa,
                sb,
                intersect: true,
                coincident: None,
                ray: None,
                unplaced: None,
                silent: [false; 2],
                membership: false,
            };
            let r = PairRecord {
                sa: clean(sa),
                sb: clean(sb),
                ..raw
            };
            let loci = (Locus::InFace(locus), Locus::InFace(faces[3]));
            (
                raw,
                across_tangent(r, &raw, loci, (&a, &b), |_, _| None, band),
            )
        };
        let parting = Vec3::new(1.0, 0.0, -1.0);
        let (raw, moved) = read(parting, 0, faces[1]);
        assert_eq!(raw.sa.0, SideCode::On, "the z = 0 sector's start is On");
        assert_eq!(moved.unwrap().a, 1, "moved one on, to x = 0");
        let (_, kept) = read(parting, 0, faces[2]);
        assert_eq!(kept.unwrap().a, 0, "no On bound faces y = 0: it stays");
        let (raw, back) = read(parting, 1, faces[0]);
        assert_eq!(raw.sa.1, SideCode::On, "the x = 0 sector's end is On");
        assert_eq!(back.unwrap().a, 0, "moved one back, to z = 0");
        let (_, refused) = read(Vec3::new(1.0, 0.0, 1.0), 0, faces[1]);
        assert!(
            matches!(refused, Err(BooleanError::ClassificationInvariant { .. })),
            "{refused:?}"
        );
    }
}

#[cfg(test)]
#[path = "held_cut_question_rows.rs"]
mod held_cut_question_rows;

#[cfg(test)]
#[path = "overlapping_pieces_rows.rs"]
mod overlapping_pieces_rows;

#[cfg(test)]
#[path = "starts_rows.rs"]
mod starts_rows;
