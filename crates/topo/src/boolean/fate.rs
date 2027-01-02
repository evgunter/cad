//! **A coincident face is divided where its region's fate changes**
//! (`[topology.records]`' lineage clause: one fate per cell).
//!
//! Where two operands' faces coincide and the Eq. 15.3 lump keeps one
//! copy of their shared region, the region of the other copy, the
//! dropped one, has one of two fates: *substituted* (the result holds
//! its interior through the kept copy) or *removed*. The classifier's
//! sites read both: a vertex–vertex site where an edge bounding the
//! kept copy's sector runs into the dropped copy's sector
//! (`recl::recl_sectors`), and a vertex-on-face site where a lumped
//! sector of the kept copy lies on the pierced dropped face
//! (`vtxfac::read_vertex_on_face`). Each records the kept edge
//! ([`FateEdge`]): on its one side the dropped face is substituted, on
//! its other side not.
//!
//! After the join, or once a containment fallback has built its result
//! (`ops::fallback_fates`), [`cut`] divides the dropped face along each
//! such edge with a one-sided chord, between the vertices the dropped
//! operand holds at the edge's two ends: the partner of a vertex–vertex
//! site; the ring vertex of a pierce; where no record names a partner of
//! the end in the face, a vertex of the face's division at its point
//! (the ring vertex of another kept vertex's pierce there, say), read by
//! where the point lies; or, where the face holds no vertex there (a
//! vertex-on-face site the classification did no surgery at, or a
//! partner of the dropped operand's own resting on the face
//! unimprinted), a lone vertex minted there as the ring door mints one.
//! No null edge is paired with the chord: it lies in a face the
//! selection drops, so no section runs along it.
//!
//! **A kept edge is laid along the dropped face as stretches** ([`lay`]).
//! Where the face's division already has an edge along it (a section's
//! chord), the face is divided there and nothing is cut, and the chord
//! covers what is left. The division need not turn where the kept edge
//! ends: two lumps that touch along a line share no vertex on it, so one's
//! corner may rest inside an edge that the other drew. Which kept vertices are
//! at one place is asked once, before anything is put on the face ([`Touched`]).
//! That edge is broken there ([`broken_at`]), on the side whose piece the chord
//! divides and on no other; and where two lumps' edges overlap along one line,
//! each is parted at the other's ends first ([`part`]).
//!
//! A site whose dropped sector lies wholly on the kept copy
//! ([`FateCorner`]) needs no cut: its corner's fragment is substituted.
//!
//! The product ([`FateCuts`]) is each substituted fragment with the
//! kept face holding it, and each chord with the kept edge it runs
//! along, which the carve reads for the removed fragment's border
//! (`finish::discarded`).

use geom_brep::LeverBounds;
use geom_core::ladder::Rung;
use geom_core::period::Period;
use geom_core::{Band, Decide, Lever, Margin, NonzeroSign, Point3, Sign, Tol, Vec3};

use super::sectors::reading_lever;
use super::{BooleanError, BooleanReduction, NullCopies, Operand};
use crate::body::Body;
use crate::chord_join::InsideAsked;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, LoopBoundary, LoopKey, VertexKey};
use crate::euler::{FaceSurface, MefSite};
use crate::euler_ring::MekrSite;
use crate::geometry::PointKey;
use crate::lineage::FaceDivisions;
use crate::loop_side::{
    DivisionSide, ToCome, asked_in_turn, side_of_a_loop_the_division_does_not_cross,
    side_of_what_is_to_come,
};
use crate::loop_winding::{LoopWinding, RunClosing, RunMissesEnd, Unwound};
use crate::rows::FateRead;

/// An edge of a kept coincident copy that bounds its region inside the
/// dropped copy (module docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::boolean) struct FateEdge {
    /// The operand of the kept copy, whose clone holds `edge`.
    pub holder: Operand,
    /// The edge, in `holder`'s clone keys.
    pub edge: EdgeKey,
    /// The kept copy's face beside it, in `holder`'s clone keys.
    pub kept: FaceKey,
    /// The dropped copy, in the other operand's clone keys as the
    /// classification read them.
    pub face: FaceKey,
    /// Whether the two copies' outward normals agree.
    pub aligned: bool,
}

/// A sector the classification read at a vertex, kept as it read it: the
/// join divides its face and re-links its vertex after, so neither the
/// half-edge's face then nor the face's own key names the piece.
#[derive(Debug, Clone, Copy)]
pub(in crate::boolean) struct SectorAt<T: geom_core::Real> {
    /// The orbit half-edge it follows, which starts at its vertex.
    pub he: HalfEdgeKey,
    /// Its face, as the classification read it.
    pub face: FaceKey,
    /// A unit direction inside it.
    pub dir: Vec3<T>,
}

/// Where a kept copy holds a dropped sector's region.
#[derive(Debug, Clone, Copy)]
pub(in crate::boolean) enum KeptAt<T: geom_core::Real> {
    /// At the kept copy's own sector, in the holder's clone, its
    /// direction the dropped sector's, which the kept one holds: the
    /// kept sector's own direction may lie in a piece of its face the
    /// join divides off.
    Sector(SectorAt<T>),
    /// On the pierced face, in the holder's clone keys, at the dropped
    /// operand's piercing vertex, the dropped sector's interior along
    /// the unit direction.
    Pierced(FaceKey, VertexKey, Vec3<T>),
}

impl<T: geom_core::Real> KeptAt<T> {
    /// The kept face, in the holder's clone keys, as the classification
    /// read it.
    pub(in crate::boolean) fn face(&self) -> FaceKey {
        match *self {
            Self::Sector(s) => s.face,
            Self::Pierced(f, ..) => f,
        }
    }
}

/// A dropped sector the kept copy holds wholly (module docs).
#[derive(Debug, Clone, Copy)]
pub(in crate::boolean) struct FateCorner<T: geom_core::Real> {
    /// The operand of the kept copy.
    pub holder: Operand,
    /// The dropped sector, in the other operand's clone: a wide corner
    /// is read as two sectors that follow one half-edge, so the
    /// half-edge alone does not say which; its direction does.
    pub dropped: SectorAt<T>,
    /// Where the kept copy holds it.
    pub kept: KeptAt<T>,
}

/// What the classification owes the dropped copies.
#[derive(Debug, Clone)]
pub(in crate::boolean) struct Fates<T: geom_core::Real> {
    /// The kept edges along which a dropped face's fate changes.
    pub edges: Vec<FateEdge>,
    /// The dropped sectors held wholly.
    pub corners: Vec<FateCorner<T>>,
    /// Pairs of fate edges of one holder that may lie across a slit's
    /// line from each other ([`border_fates`]), as `(holder, dropped
    /// face, the two edges)`.
    pub across: Vec<(Operand, FaceKey, [EdgeKey; 2])>,
}

impl<T: geom_core::Real> Default for Fates<T> {
    fn default() -> Self {
        Self {
            edges: Vec::new(),
            corners: Vec::new(),
            across: Vec::new(),
        }
    }
}

/// **A face a boolean holds through a coincident face**
/// (`BooleanNaming::substituted`): where two operands' faces coincide
/// and the Eq. 15.3 lump keeps one copy of their shared region, the
/// fragment of the dropped copy that region covers, with the kept face
/// holding its interior. The dropped face is cut where the region ends
/// ([`super::fate`]), so the fragment is substituted whole, never in
/// part. Clone keys, as [`super::DiscardRow::face`]: chase
/// `face_fragments_a`/`face_fragments_b` for the operand faces. `by` is
/// a face the selection keeps, never a discard; the output stage may
/// merge it into a neighbour after, so it need not be live in the
/// result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SubstitutedFace {
    /// The dropped copy's operand.
    pub operand: Operand,
    /// The fragment, in its operand's clone keys.
    pub face: FaceKey,
    /// The kept face holding it, in the other operand's clone keys.
    pub by: FaceKey,
}

/// **A dropped coincident face a containment fallback could not divide**
/// (`BooleanNaming::uncut`): a kept face holds part of it, and the cut
/// that would divide it where the held region ends met one of the cut's
/// placement limits (`fate::Limit`). No row names any part of
/// it, neither a [`SubstitutedFace`] nor a discard: the naming says
/// nothing of which part the kept face holds, and a reader meets an
/// absence. The fallback keeps or drops whole shells, so the face's
/// refusal moves no body and no other face's cut. Clone keys, as
/// [`SubstitutedFace`]'s.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UncutFace {
    /// The dropped copy's operand.
    pub operand: Operand,
    /// The dropped face, whole.
    pub face: FaceKey,
    /// The kept face holding part of it, in the other operand's clone
    /// keys.
    pub by: FaceKey,
    /// The cut's refusal.
    pub kind: super::BooleanErrorKind,
    /// Its words.
    pub what: String,
}

/// A one-sided chord and the kept edge it runs along.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::boolean) struct Chord {
    /// The dropped operand, whose clone holds `edge`.
    pub operand: Operand,
    /// The chord.
    pub edge: EdgeKey,
    /// The kept edge, in the other operand's clone keys.
    pub along: EdgeKey,
    /// The chord's two ends, each toward the kept edge's end in `kept_ends`:
    /// at it, or where the kept edge leaves the face's division.
    pub ends: [VertexKey; 2],
    /// The kept edge's two ends, in the other operand's clone keys.
    pub kept_ends: [VertexKey; 2],
    /// Whether it runs to each of `kept_ends`, and not along a part alone.
    pub reaches: [bool; 2],
}

/// [`cut`]'s product (module docs).
#[derive(Debug, Clone, Default)]
pub(in crate::boolean) struct FateCuts {
    /// Every substituted fragment, sorted and deduplicated.
    pub substituted: Vec<SubstitutedFace>,
    /// Every chord, in mint order.
    pub chords: Vec<Chord>,
    /// Each vertex the cut broke an edge of a dropped face's division at, by
    /// the operand whose clone holds it. The section face across that edge
    /// holds it too, and its twin holds no copy of it: the kept side's edge
    /// runs through unbroken.
    pub broken: Vec<(Operand, VertexKey)>,
}

impl FateCuts {
    /// The chord `edge` of `operand`'s clone, if it is one.
    pub(in crate::boolean) fn chord(&self, operand: Operand, edge: EdgeKey) -> Option<&Chord> {
        self.chords
            .iter()
            .find(|c| c.operand == operand && c.edge == edge)
    }

    /// Whether the cut broke an edge at `v` of `operand`'s clone
    /// ([`Self::broken`]).
    pub(in crate::boolean) fn is_broken_at(&self, operand: Operand, v: VertexKey) -> bool {
        self.broken.contains(&(operand, v))
    }

    /// Whether `face` of `operand`'s clone is substituted.
    pub(in crate::boolean) fn is_substituted(&self, operand: Operand, face: FaceKey) -> bool {
        self.substituted
            .iter()
            .any(|s| s.operand == operand && s.face == face)
    }
}

/// The fate edges that bound a dropped region from outside. A null
/// edge is the split's scaffolding, not an edge of the face, and an
/// edge whose two faces both cover the dropped face (a seam between two
/// coplanar faces of the kept copy, or a face meeting itself) lies
/// inside the held region; both are dropped. Sorted and deduplicated.
///
/// Two fate edges of one holder that overlap along a length
/// ([`crate::census::collinear_overlaps`]) over one dropped face, each
/// with the one kept face on its side as the classification read it,
/// are pieces of a slit's or ring's two edges: [`Fates::across`] lists
/// them for [`cut`], which reads after the join whether the kept face
/// still lies on both sides of the line.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for a fate edge that no
/// longer resolves; [`BooleanError::Escalated`] where whether two of the
/// holder's edges overlap reads in band.
pub(super) fn border_fates<T: geom_core::Real>(
    mut fates: Fates<T>,
    covered: &[(FaceKey, FaceKey)],
    null_edges: &[super::BoolNullEdgeRecord<T>],
    (a, b): (&Body<T>, &Body<T>),
    overlaps: impl Fn(&Body<T>) -> Result<Vec<[EdgeKey; 2]>, BooleanError>,
) -> Result<Fates<T>, BooleanError> {
    fates.edges.sort();
    fates.edges.dedup();
    let mut edges = Vec::with_capacity(fates.edges.len());
    for h in fates.edges {
        if null_edges
            .iter()
            .any(|r| r.operand == h.holder && r.edge == h.edge)
        {
            continue;
        }
        let body = match h.holder {
            Operand::A => a,
            Operand::B => b,
        };
        let edge = body
            .get_edge(h.edge)
            .ok_or(BooleanError::ClassificationInvariant {
                what: "a fate edge no longer resolves",
            })?;
        let sides = [edge.he_plus, edge.he_minus].map(|he| body.face_of_half_edge(he));
        let covers = |f: Option<FaceKey>| {
            f.is_some_and(|f| {
                covered.contains(&match h.holder {
                    Operand::A => (f, h.face),
                    Operand::B => (h.face, f),
                })
            })
        };
        if sides[0] == sides[1] || sides.iter().all(|&f| covers(f)) {
            continue;
        }
        edges.push(h);
    }
    let mut across = Vec::new();
    for (holder, body) in [(Operand::A, a), (Operand::B, b)] {
        let mut sides: Vec<(FaceKey, FaceKey)> = edges
            .iter()
            .filter(|h| h.holder == holder)
            .map(|h| (h.face, h.kept))
            .collect();
        let count = sides.len();
        sides.sort();
        sides.dedup();
        if sides.len() == count {
            continue;
        }
        for [e0, e1] in overlaps(body)? {
            let fate = |e: EdgeKey| {
                edges
                    .iter()
                    .filter(move |h| h.holder == holder && h.edge == e)
            };
            for h in fate(e0) {
                if fate(e1).any(|g| (g.face, g.kept) == (h.face, h.kept)) {
                    across.push((holder, h.face, [e0, e1]));
                }
            }
        }
    }
    across.sort();
    across.dedup();
    fates.edges = edges;
    fates.across = across;
    Ok(fates)
}

/// **The cut's placement limits**: the poses where the rules here
/// cannot place a chord or a ring in the dropped face as the face stands.
/// Each is a pose the cut has no rule for, not a defect: a key that does
/// not resolve is [`BooleanError::JoinDesync`], and an Euler operator's
/// refusal is its own; neither is one. A reading in band is
/// [`BooleanError::Escalated`] and none either, but for the middle of an
/// edge that would have placed a ring ([`CutError::Open`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Limit {
    /// A chord's end reads in no corner of the dropped face.
    NoCorner,
    /// A chord's end reads in several corners at once.
    SeveralCorners,
    /// A dropped corner pierced inside an edge of the kept face's
    /// division, at no vertex of it, whose direction no one piece beside
    /// that edge holds: the edge curved, or the direction decided along
    /// it.
    BesideNoPiece,
    /// A ring of a divided face lies on the new piece's boundary at
    /// every vertex, and the edges at them say no side, or two.
    RingUnplaced,
    /// A closed kept edge's one vertex leaves and returns through two
    /// corners no rule here joins.
    ClosedAtOneVertex,
    /// A ring the chord closes, on a face with no one normal to wind it
    /// by.
    RingOnCurved,
    /// A circular edge, on a face with no one normal to wind it by.
    CircleOnCurved,
    /// The winding of a ring the cut closes cannot be read: one of its
    /// edges has an area only as a certified enclosure, and no enclosure
    /// of it can be built, or no curve yet ([`Unwound`]).
    RingUnread,
    /// A chord has one piece on both its sides once every chord is drawn: the
    /// kept face's outline does not close on the dropped face, as where it
    /// passes a point at which two loops of a piece meet and share no vertex.
    DividesNothing,
}

impl Limit {
    /// Its words, as the section path refuses with them.
    const fn what(self) -> &'static str {
        match self {
            Self::NoCorner => "a fate cut's end lies in no corner of the dropped face",
            Self::SeveralCorners => "a fate cut's end lies in several corners of the dropped face",
            Self::BesideNoPiece => {
                "a fate cut's end on an edge of its face's division is held by no one piece beside it"
            }
            Self::RingUnplaced => {
                "no vertex or edge of a ring says which piece of a face that a fate cut divides holds it, \
                 or two edges say two"
            }
            Self::ClosedAtOneVertex => {
                "a fate cut along a closed kept edge has both ends at one vertex of the dropped face"
            }
            Self::RingOnCurved => "a fate cut closes a ring on a curved face",
            Self::CircleOnCurved => "a fate cut closes a circular edge on a curved face",
            Self::RingUnread => "a fate cut closes a ring an edge of which has no certified area",
            Self::DividesNothing => {
                "a fate cut's outline does not close on the dropped face, so one of its chords divides \
                 nothing"
            }
        }
    }
}

/// A refusal of [`cut`]: one of its placement limits, or any other
/// refusal, as it is.
#[derive(Debug)]
pub(super) enum CutError {
    /// A placement limit ([`Limit`]).
    Limit(Limit),
    /// A placement limit met because a reading was left open. The section
    /// path refuses with the reading, which a smaller box may close; a
    /// containment fallback leaves the face uncut, as at any limit. The
    /// reading stays on the record there, so no leaf certifies: over a box
    /// that straddles the band's edge, a member that decides it divides the
    /// face and names its pieces; over one all in band no member does, and
    /// the open leaf is only conservative.
    Open(Limit, BooleanError),
    /// Any other refusal.
    Refused(BooleanError),
}

impl From<Limit> for CutError {
    fn from(limit: Limit) -> Self {
        Self::Limit(limit)
    }
}

impl From<BooleanError> for CutError {
    fn from(e: BooleanError) -> Self {
        Self::Refused(e)
    }
}

impl From<crate::lineage::RowRefusal> for CutError {
    fn from(e: crate::lineage::RowRefusal) -> Self {
        Self::Refused(e.into())
    }
}

impl From<crate::euler::EulerOpError> for CutError {
    fn from(e: crate::euler::EulerOpError) -> Self {
        Self::Refused(e.into())
    }
}

/// A limit refuses the boolean that cannot place its cut as the broken
/// invariant it would be there (the section path).
impl From<CutError> for BooleanError {
    fn from(e: CutError) -> Self {
        match e {
            CutError::Limit(limit) => Self::ClassificationInvariant { what: limit.what() },
            CutError::Open(_, e) | CutError::Refused(e) => e,
        }
    }
}

/// Where a chord meets the dropped face at one of its ends.
#[derive(Debug, Clone, Copy)]
enum Place {
    /// An edge of the face already runs this way from the end.
    Along(HalfEdgeKey),
    /// In the corner before this half-edge, at its start.
    Corner(HalfEdgeKey),
    /// At a lone vertex, in its empty loop.
    Lone(LoopKey, VertexKey),
}

use crate::star::corner::{Aim, Holds, Leaving};

/// How `he` leaves its start along its tangent ([`leaving`]); `None`
/// for null scaffolding.
pub(super) fn departure<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> Option<Leaving<T>> {
    leaving(body, he, false)
}

/// How `he` leaves its start: along its tangent with its bend, or with
/// `secant` along the unit chord from `he`'s start to its edge's
/// midpoint, which tells apart two curves leaving one point tangent to
/// each other, with none. `None` for null scaffolding.
///
/// The direction, its bend and its reach are the departure record's
/// ([`crate::star::Departure::of`]): a line's chord, a curved edge's
/// departure tangent with its bend, each with its reach off its cover
/// from the vertex. What is the cut's own is the secant.
fn leaving<T: Decide>(body: &Body<T>, he: HalfEdgeKey, secant: bool) -> Option<Leaving<T>> {
    let h = body.get_half_edge(he)?;
    let edge = body.linked_edge(h.edge, crate::entity::EntityId::HalfEdge(he), "edge");
    let curve = edge.certified()?;
    let base = body.half_edge_start_point(he)?;
    let departure = crate::star::Departure::of(body, h.start, he)
        .unwrap_or_else(|e| unreachable!("the star refused a certified edge's departure: {e:?}"));
    Some(if secant {
        Leaving::secant(
            &departure,
            geom_core::UnitVec3::along(curve.mid_point() - base),
        )
    } else {
        Leaving::of_departure(&departure)
    })
}

/// The sign of `x`, a dimensionless reading levered at `arm`, known
/// exactly or from both sides: read once where exact, else at both
/// bounds, a verdict only where the two agree and their straddle of the
/// band (`FateRead::CornerStraddle`) refused as an in-band sign is
/// ([`crate::validate::decide_levered`]).
fn sign_at<T: Decide>(x: T, arm: LeverBounds<T>, band: Band) -> Result<Sign, BooleanError> {
    crate::validate::decide_levered((FateRead::Corner, FateRead::CornerStraddle), x, arm, band)
        .map_err(BooleanError::from)
}

/// Every fate reading asks one question, how the sectors at the point
/// coincide.
impl super::refusal_routes::OneQuestion for FateRead {
    fn question(self) -> super::BooleanDecision {
        match self {
            Self::Corner
            | Self::CornerStraddle
            | Self::WedgeAfterLeaving
            | Self::WedgeBeforeArriving
            | Self::WedgeTurn
            | Self::WedgeStraight
            | Self::WedgeStraddle
            | Self::WedgeBend
            | Self::WedgeBendStraddle
            | Self::RingSide
            | Self::RunEnd
            | Self::RunOn
            | Self::RunStands
            | Self::OnePlace => super::BooleanDecision::Coincidence(
                super::Coincide::Sectors,
                super::DeclarationRead::Moot,
            ),
        }
    }
}

/// Whether `dir` lies within `s` or along a bound, on the value channel;
/// not read at a cone's apex.
fn spans<T: Decide>(s: &super::sectors::BoolSector<T>, dir: Vec3<T>) -> bool {
    let turns = |from: Vec3<T>, to: Vec3<T>| {
        let along = s.tangent().vec().dot(from.cross(to)).middle();
        along.is_some_and(|x| x >= 0.0)
    };
    s.apex().is_none() && turns(s.start, dir) && turns(dir, s.end)
}

/// **A unit direction over the dropped sector `s`**, which names the
/// piece of the face kept over it: inside the corner `s` is a piece of,
/// and the corner of the kept sector `kept` where one is known.
///
/// The joined body has edges at the point, so a divider of either corner
/// that stands clear of every edge and plane there
/// ([`crate::star::place()`]) is taken where both sectors hold it: it
/// is inside both corners, and the join makes no edge along it. That is
/// read on the value channel, as one held in the noise of a bound is held
/// by the piece on its other side as well, the bound a divider too.
///
/// Elsewhere it is `s`'s bounds' bisector. The sector reader splits every
/// corner a half-turn wide or wider (`crate::sector_shape`), so `s` is
/// narrower than one and its bounds' sum points inside it; a sum that does
/// not read strictly positive is a sector left a half-turn wide, whose
/// bounds name no inside, and refuses.
pub(super) fn inside<T: Decide>(
    s: &super::sectors::BoolSector<T>,
    kept: Option<&super::sectors::BoolSector<T>>,
    band: Band,
) -> Result<Vec3<T>, BooleanError> {
    let both = || [Some(s), kept].into_iter().flatten();
    let clear = both()
        .flat_map(super::sectors::BoolSector::clear_dividers)
        .find(|&dir| both().all(|sector| spans(sector, dir)));
    if let Some(clear) = clear {
        return Ok(clear);
    }
    let mid = s.middle();
    let (dir, len) = mid.direction_and_length();
    // The bounds' sum, levered at the nearer of the bounds' reaches: the
    // gap between one bound's point there and the other's reflection.
    let [(_, start), (_, end)] = s.reached_bounds();
    match crate::validate::decide(FateRead::Corner, Margin::levered(len, start.min(end)), band)? {
        Sign::Positive => Ok(dir),
        Sign::Zero | Sign::Negative => Err(BooleanError::ClassificationInvariant {
            what: "a sector a half-turn wide reached the fate reading, whose bounds name no inside",
        }),
    }
}

/// A containment read refused at a fate cut: typed where it read in
/// band, else the cut's own refusal `what`, which names the read.
fn contained(e: super::ContainError, what: &'static str) -> BooleanError {
    match e {
        why @ super::ContainError::Escalated { .. } => super::refusal_routes::AskedReading::held(
            super::refusal_routes::AskedReading::of_contain(&why),
        ),
        _ => BooleanError::ClassificationInvariant { what },
    }
}

/// [`crate::star::corner::corner_holds`] under the cut's names, an
/// undecided sign the sectors' coincidence.
pub(super) fn corner_holds<T: Decide>(
    d: Aim<T>,
    bounds: (Leaving<T>, Leaving<T>),
    wraps: impl FnOnce() -> Result<bool, BooleanError>,
    n: Vec3<T>,
    band: Band,
) -> Result<Holds, BooleanError> {
    crate::star::corner::corner_holds(
        &crate::rows::FATE_CORNER,
        d,
        bounds,
        wraps,
        BooleanError::from,
        n,
        band,
    )
}

/// What [`places`] reads at a chord's end.
struct Found {
    /// Every place the chord may start.
    places: Vec<Place>,
    /// Each half-edge of a face that arrives here back along the chord's
    /// tangent: the face holds that edge along it, run the other way.
    arriving: Vec<HalfEdgeKey>,
    /// Whether the chord's tangent reads [`Holds::Tied`] to a bound it
    /// leaves along.
    tied: bool,
}

impl Found {
    /// Each half-edge of a face that leaves here along the chord's tangent, with
    /// the vertex it runs to.
    fn leaving<T: geom_core::Real>(&self, body: &Body<T>) -> Vec<(HalfEdgeKey, VertexKey)> {
        let along = |p: &Place| match *p {
            Place::Along(h) => Some((h, body.half_edge_end(h)?)),
            Place::Corner(_) | Place::Lone(..) => None,
        };
        self.places.iter().filter_map(along).collect()
    }

    /// Each that arrives here back along it, with the vertex it runs from.
    fn arriving<T: geom_core::Real>(&self, body: &Body<T>) -> Vec<(HalfEdgeKey, VertexKey)> {
        let from = |&h: &HalfEdgeKey| Some((h, body.get_half_edge(h)?.start));
        self.arriving.iter().filter_map(from).collect()
    }

    /// The one corner the chord leaves in: this reading's, its tangent's, or
    /// where that finds none or several and nothing ties, its secant's, which
    /// `secant` reads.
    fn corner(
        self,
        secant: impl FnOnce() -> Result<Option<Self>, BooleanError>,
    ) -> Result<Option<Place>, CutError> {
        let corners = |found: Self| -> Vec<Place> {
            let along = |p: &Place| matches!(p, Place::Along(_));
            found.places.into_iter().filter(|p| !along(p)).collect()
        };
        let tied = self.tied;
        let mut read = corners(self);
        if read.len() != 1 && !tied {
            let Some(found) = secant()? else {
                return Ok(None);
            };
            read = corners(found);
        }
        match read.as_slice() {
            [one] => Ok(Some(*one)),
            [] => Err(Limit::NoCorner.into()),
            _ => Err(Limit::SeveralCorners.into()),
        }
    }
}

/// Every place, among the faces of `body` divided from `root`, a chord
/// leaving `at` (or a null-edge copy of it) along `d` may start; `None`
/// where none of those faces holds `at`. A corner whose two bounds
/// leave along one ray wraps the face round it where they are one
/// dangling edge, or two straight edges at a tip ([`tip_wraps`]); two
/// other edges leaving tangent bound a cusp, which holds a direction
/// along them only one order down ([`corner_holds`]). With `secant`,
/// `d` is a secant and the corners' bounds are read by theirs.
fn places<T: Decide>(
    (body, operand): (&Body<T>, Operand),
    at: &[VertexKey],
    root: FaceKey,
    divisions: &FaceDivisions,
    (d, secant): (Aim<T>, bool),
    band: Band,
) -> Result<Option<Found>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let (mut found, mut arriving) = (Vec::new(), Vec::new());
    let (mut held, mut tied) = (false, false);
    for &w in at {
        let vertex = body
            .get_vertex(w)
            .ok_or_else(|| desync("a fate cut's end vertex no longer resolves"))?;
        let Some(_) = vertex.emanating else {
            for (f, face) in body.faces() {
                if divisions.root(f) != root {
                    continue;
                }
                for &l in &face.rings {
                    if let Some(lp) = body.get_loop(l)
                        && lp.boundary == (LoopBoundary::Empty { vertex: w })
                    {
                        held = true;
                        found.push(Place::Lone(l, w));
                    }
                }
            }
            continue;
        };
        for h in body.vertex_orbit_linked(w) {
            let f = body
                .face_of_half_edge(h)
                .ok_or_else(|| desync("a fate cut's corner has no face"))?;
            if divisions.root(f) != root || body.null_face_pair(f).is_some() {
                continue;
            }
            held = true;
            let Some(out) = leaving(body, h, secant) else {
                continue;
            };
            // The corner's other bound is the first edge before `h` that
            // is not null scaffolding.
            let mut p = h;
            let back = loop {
                p = body
                    .get_half_edge(p)
                    .ok_or_else(|| desync("a fate cut's corner does not walk"))?
                    .prev;
                let mate = body
                    .mate(p)
                    .ok_or_else(|| desync("a fate cut's corner edge has no mate"))?;
                if let Some(back) = leaving(body, mate, secant) {
                    break back;
                }
                if p == h {
                    return Err(BooleanError::ClassificationInvariant {
                        what: "a fate cut's corner is bounded by null edges only",
                    });
                }
            };
            let at_point = body
                .half_edge_start_point(h)
                .ok_or_else(|| desync("a fate cut's corner has no point"))?;
            let normal = normal_at(
                ((body, operand), f, at_point),
                "a fate cut's corner face has no normal at its vertex",
                band,
            )?;
            let wraps = || {
                let bounds = [p, h].map(|x| body.get_half_edge(x).map(|x| x.edge));
                if bounds[0] == bounds[1] {
                    return Ok(true);
                }
                if !bounds
                    .iter()
                    .all(|e| e.is_some_and(|e| crate::census::edge_is_line(body, e)))
                {
                    return Ok(false);
                }
                tip_wraps((body, operand), (f, h), band)
            };
            // question-mark: which — the side a corner holds names which corner answers.
            match corner_holds(d.placed_at(at_point), (out, back), wraps, normal, band)? {
                Holds::Along => found.push(Place::Along(h)),
                Holds::Tied { along_out } => {
                    tied = true;
                    if along_out {
                        found.push(Place::Along(h));
                    } else {
                        arriving.push(p);
                    }
                }
                Holds::In => found.push(Place::Corner(h)),
                Holds::Out => {}
            }
        }
    }
    Ok(held.then_some(Found {
        places: found,
        arriving,
        tied,
    }))
}

/// Face `f`'s outward normal at `p`, where a corner is read: a
/// refusal by its own standing ([`crate::face_normal::NormalAtError::standing`]),
/// a kept one in the Boolean's words on `operand`'s face
/// ([`BooleanError::of_pierced_normal`]: an escalation, an apex or a
/// crease) and an abort by its row ([`BooleanError::of_aborted_normal`]:
/// `what`); a face of a kind
/// with no normal at a point is that limit
/// ([`BooleanError::of_declined_normal`]), and one that no longer
/// resolves is `what` too.
fn normal_at<T: Decide>(
    ((body, operand), f, p): ((&Body<T>, Operand), FaceKey, Point3<T>),
    what: &'static str,
    band: Band,
) -> Result<Vec3<T>, BooleanError> {
    match crate::face_normal::face_outward_normal_or_why(body, f, p, band) {
        Ok(Ok(n)) => Ok(n.vec()),
        Ok(Err(why)) => Err(BooleanError::of_declined_normal(
            operand,
            f,
            why,
            BooleanError::ClassificationInvariant { what },
        )),
        Err(why) => Err(match why.standing() {
            Ok(_) => BooleanError::of_pierced_normal(why, operand, f),
            Err(abort) => BooleanError::of_aborted_normal(abort, what),
        }),
    }
}

/// **Whether a corner whose two straight bounds leave along one ray is
/// a tip the face wraps round**, a slit's or zero-area ring's, rather
/// than a spur's, which holds nothing: `operand`'s face `f`, the corner
/// at `h`'s start. The face lies left of each of its loops, so on a
/// plane face the turns of a loop's corners sum to a whole turn,
/// counterclockwise about the outward normal for the outline and
/// clockwise for a ring. A corner whose bounds leave along one ray turns
/// a half-turn: clockwise round a tip the face wraps, counterclockwise
/// round a spur. The loop's other corners fix the sum of those
/// half-turns, which says which they are where all turn one way: a
/// sliver's outline (`slit::sliver_halves`) turns at two spurs, a
/// zero-area ring at two tips, an outline with a slit at the tip.
/// This reads the body as the join left it, not the operand at rest
/// ([`crate::sector_shape::SlitTips`]): the join cuts a slit's two edges into the
/// other operand's flush face too.
///
/// # Errors
///
/// [`BooleanError::SlitFaceGlued`] where the turns are not read: a
/// curved face, a curved edge on the loop, or half-turns both ways; an
/// escalation where a turn reads in band.
fn tip_wraps<T: Decide>(
    (body, operand): (&Body<T>, Operand),
    (f, h): (FaceKey, HalfEdgeKey),
    band: Band,
) -> Result<bool, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let unread = || BooleanError::SlitFaceGlued {
        operand,
        face: f,
        gap: super::SlitFaceGap::TipUnread,
    };
    let Some(normal) = crate::face_normal::face_outward_normal(body, f) else {
        return Err(unread());
    };
    let n = normal.vec();
    let outer = body.get_face(f).map(|x| x.outer) == Some(loop_of(body, h)?);
    let cycle = body
        .loop_cycle(h)
        .ok_or_else(|| desync("a tip's loop does not walk"))?;
    // The loop's straight runs, its null scaffolding skipped.
    let mut runs = Vec::with_capacity(cycle.len());
    for he in cycle {
        let Some(run) = departure(body, he) else {
            continue;
        };
        let edge = body
            .get_half_edge(he)
            .ok_or_else(|| desync("a tip's loop does not walk"))?
            .edge;
        if !crate::census::edge_is_line(body, edge) {
            return Err(unread());
        }
        runs.push(run);
    }
    // The loop's half-turn corners: how many, and the least of their
    // levers, each from below (the count claims a side of each mark).
    let (mut turned, mut halves) = (T::zero(), None::<(i32, Lever<T>)>);
    for (k, b) in runs.iter().enumerate() {
        let a = runs[(k + runs.len() - 1) % runs.len()];
        let (ad, bd) = (a.dir().get(), b.dir().get());
        let (across, ahead) = (n.dot(ad.cross(bd)), ad.dot(bd));
        let arm = reading_lever(
            b.reach().outside_the_arm(),
            Some(a.reach().outside_the_arm()),
        );
        if sign_at(across, arm, band)? == Sign::Zero && sign_at(ahead, arm, band)? == Sign::Negative
        {
            halves = Some(match halves {
                Some((count, least)) => (count + 1, least.min(arm.below())),
                None => (1, arm.below()),
            });
        } else {
            // atan2: turn — the angle between two directions, atan2(cross, dot)
            turned = turned + across.atan2(ahead);
        }
    }
    // A loop with no half-turn corner has no tip to read.
    let Some((halves, least)) = halves else {
        return Err(unread());
    };
    // The runs' turning is an angle by construction: one turn of it is
    // its period. A loop's corners turn one whole turn exactly, and the
    // other corners' turns are summed as they are, so what is left to
    // the half-turn corners is a whole number of half-turns but for
    // their own admission: each lies within the band's zero of a
    // half-turn at its lever, an angle of at most a quarter turn's
    // share `(π/2)·ε/L` (an angle up to a quarter turn is at most `π/2`
    // times its sine), and the `h` of them sum to at most
    // `(π/2)·h·ε/L`, `L` the least of their levers. A mark stands a
    // quarter turn from every whole count, so the count is read
    // (`Period::asked`) on the gap from each mark as a share of a
    // quarter turn among the `h` corners, levered at `L`: a side it
    // claims is past `K·ε` there, more than the sum can move it.
    let turn = Period::<T>::angle();
    let whole = if outer {
        turn.length()
    } else {
        T::zero() - turn.length()
    };
    let shares = T::integer(halves) * turn.half() * T::from_f64(0.5);
    let count = Period::new(turn.half())
        .asked(
            FateRead::Corner,
            whole - turned,
            |off| Margin::levered(off / shares, least),
            band,
        )
        .map_err(|stop| match stop.miss {
            geom_core::period::BranchMiss::Undecided(why) => why.into(),
            geom_core::period::BranchMiss::OnMark(_) => unread(),
        })?;
    if count == -halves {
        Ok(true)
    } else if count == halves {
        Ok(false)
    } else {
        Err(unread())
    }
}

/// The place at `at` of a direction with no edge behind it (`places`): the
/// one corner it lies in, or a lone vertex. `None` where no face divided from
/// `root` holds `at`.
fn place<T: Decide>(
    (body, operand): (&Body<T>, Operand),
    at: &[VertexKey],
    root: FaceKey,
    divisions: &FaceDivisions,
    d: Aim<T>,
    band: Band,
) -> Result<Option<Place>, CutError> {
    let read = |secant| places((body, operand), at, root, divisions, (d, secant), band);
    match read(false)? {
        Some(found) => found.corner(|| read(true)),
        None => Ok(None),
    }
}

/// Whether a face divided from `root` holds one of `at`, a lone vertex
/// in it among them.
fn holds<T: geom_core::Real>(
    body: &Body<T>,
    at: &[VertexKey],
    root: FaceKey,
    divisions: &FaceDivisions,
) -> bool {
    let ours = |f: FaceKey| divisions.root(f) == root && body.null_face_pair(f).is_none();
    at.iter()
        .any(|&w| match body.get_vertex(w).and_then(|v| v.emanating) {
            Some(_) => body
                .vertex_orbit_linked(w)
                .into_iter()
                .any(|h| body.face_of_half_edge(h).is_some_and(ours)),
            None => body.faces().any(|(f, face)| {
                ours(f)
                    && face.rings.iter().any(|&l| {
                        body.get_loop(l)
                            .is_some_and(|lp| lp.boundary == (LoopBoundary::Empty { vertex: w }))
                    })
            }),
        })
}

/// Where the dropped operand meets kept vertex `x`.
enum End {
    /// At these vertices: a vertex–vertex partner or a pierce's ring
    /// vertex, each with its null-edge copies.
    At(Vec<VertexKey>),
    /// At this vertex of the kept operand on the dropped face, where no
    /// record names a partner of it in the face. The face may still hold
    /// a vertex at its point, which [`lies`] reads.
    Touch(VertexKey),
}

/// Where the dropped operand meets kept vertex `x`, which lies in the
/// face divided from `root`.
fn end_at<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    holder: Operand,
    x: VertexKey,
    root: FaceKey,
    divisions: &FaceDivisions,
) -> Result<End, BooleanError> {
    let dropped = holder.other();
    let xs = NullCopies::of_operand(&red.null_edges, holder).of(x);
    let theirs = NullCopies::of_operand(&red.null_edges, dropped);
    // A pinch is several vertices on one point, one per cone, each a
    // partner: every one is offered, and the face's own is placed.
    let mut at = Vec::new();
    for c in red.contacts.vv() {
        let (k, d) = match holder {
            Operand::A => (c.a, c.b),
            Operand::B => (c.b, c.a),
        };
        if xs.contains(&k) {
            at.extend(theirs.of(d));
        }
    }
    for ring in &red.pierce_rings {
        if ring.operand == dropped
            && divisions.root(ring.face) == root
            && ring.pierces.iter().any(|v| xs.contains(v))
        {
            at.extend(theirs.of(ring.ring_vertex));
        }
    }
    if !at.is_empty() {
        at.sort();
        at.dedup();
        // Partners on other faces only (the dropped operand's own vertex
        // resting on the face, unimprinted): `x` touches the face.
        let body = match dropped {
            Operand::A => &red.a,
            Operand::B => &red.b,
        };
        return Ok(if holds(body, &at, root, divisions) {
            End::At(at)
        } else {
            End::Touch(x)
        });
    }
    red.contacts
        .on(holder)
        .find(|c| xs.contains(&c.vertex) && divisions.root(c.face) == root)
        .map(|c| End::Touch(c.vertex))
        .ok_or(BooleanError::ClassificationInvariant {
            what: "a fate cut's end is no contact of the dropped face",
        })
}

/// **A place at which kept vertices touch one dropped face**: all of them that
/// stand together there. Two solids of one body can each have a corner at it, and
/// a slit's open end one per wedge.
struct Touched<T: geom_core::Real> {
    /// The operand that holds the kept vertices.
    holder: Operand,
    /// The dropped face, as the join found it.
    root: FaceKey,
    /// The kept vertices.
    kept: Vec<VertexKey>,
    /// Their points, each record once.
    points: Vec<(PointKey, Point3<T>)>,
}

/// A place with the vertices of the dropped face that stand there.
struct Settled<T: geom_core::Real> {
    place: Touched<T>,
    at: Vec<VertexKey>,
}

impl<T: Decide> Touched<T> {
    /// Whether it is one of `holder`'s on the face divided from `root`.
    fn on(&self, holder: Operand, root: FaceKey) -> bool {
        (self.holder, self.root) == (holder, root)
    }

    /// Whether point record `key` is one of the place's.
    fn has(&self, key: PointKey) -> bool {
        self.points.iter().any(|&(k, _)| k == key)
    }

    /// **Whether a vertex whose point is `p` stands at this place**. One that has a
    /// point record of the place's does, and nothing is measured. Any other is
    /// asked its distance from every point of the place (`FateRead::OnePlace`), so
    /// that the points of one place are at one another, each two of them, and a
    /// chain of points whose ends stand apart is none.
    ///
    /// # Errors
    ///
    /// A distance that reads in band: two chords from there may be one or two, and
    /// neither is taken.
    fn holds(&self, (key, p): (PointKey, Point3<T>), band: Band) -> Result<bool, BooleanError> {
        if self.has(key) {
            return Ok(true);
        }
        let mut held = None;
        for &(_, q) in &self.points {
            let apart = Margin::of((p - q).norm());
            // question-mark: not-a-search — every point of the place is asked.
            let one = crate::validate::decide(FateRead::OnePlace, apart, band)? == Sign::Zero;
            // Nothing comes to this where the band escalates at ten times its zero: two
            // points of a place are one zero apart, so one at the first is two from the
            // second at most, and that reads in band.
            if *held.get_or_insert(one) != one {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a kept vertex stands at one of two points that are one place, and clear of the other",
                });
            }
        }
        Ok(held == Some(true))
    }

    /// **Where the place stands**: the mean of its points, which is within the
    /// band's zero of each. It is a fact of the points: the order they come in moves
    /// it by no more than the rounding of a sum, and a member of a box and the box
    /// sum in one order. Nothing of the result stands there. The vertex of the
    /// dropped face does, and the regions that the face lost have it for a corner.
    fn point(&self) -> Point3<T> {
        let from = |of: fn(&Point3<T>) -> T| {
            let mut sum = T::zero();
            for (_, p) in &self.points {
                sum = sum + of(p);
            }
            sum / T::integer(self.points.len())
        };
        Point3::new(from(|p| p.x), from(|p| p.y), from(|p| p.z))
    }
}

/// Puts kept vertex `t` of `holder`, whose point is `p`, at its place on the
/// dropped face divided from `root`: at the one of `places` that holds it, or at one
/// of its own.
///
/// # Errors
///
/// As [`Touched::holds`].
fn touch<T: Decide>(
    places: &mut Vec<Touched<T>>,
    (holder, root): (Operand, FaceKey),
    (t, key, p): (VertexKey, PointKey, Point3<T>),
    band: Band,
) -> Result<(), BooleanError> {
    let mut home = None;
    for (i, place) in places.iter().enumerate() {
        // Nothing is at two where the band escalates at ten times its zero: the two
        // would be two zeros apart at most, and each was decided clear of the other.
        if place.on(holder, root) && place.holds((key, p), band)? && home.replace(i).is_some() {
            return Err(BooleanError::ClassificationInvariant {
                what: "a kept vertex stands at two places that are apart",
            });
        }
    }
    let Some(home) = home else {
        places.push(Touched {
            holder,
            root,
            kept: vec![t],
            points: vec![(key, p)],
        });
        return Ok(());
    };
    let place = &mut places[home];
    place.kept.push(t);
    if !place.has(key) {
        place.points.push((key, p));
    }
    Ok(())
}

/// The one face divided from `root`, null faces aside, where it is one
/// piece: that piece holds whatever the face held.
fn one_piece<T: geom_core::Real>(
    body: &Body<T>,
    root: FaceKey,
    divisions: &FaceDivisions,
) -> Option<FaceKey> {
    match pieces(body, root, divisions).as_slice() {
        [one] => Some(*one),
        _ => None,
    }
}

/// The faces divided from `root`, null faces aside.
fn pieces<T: geom_core::Real>(
    body: &Body<T>,
    root: FaceKey,
    divisions: &FaceDivisions,
) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| divisions.root(f) == root && body.null_face_pair(f).is_none())
        .collect()
}

/// Where a point lies among the faces divided from one root ([`lies`]).
enum Lies {
    /// Inside this one piece.
    Inside(FaceKey),
    /// Inside none, at these vertices of the pieces' loops, each once, with their
    /// null-edge copies: a vertex of the face's division.
    AtCorners(Vec<VertexKey>),
    /// Inside none and at none of their vertices, on an edge of the
    /// face's division: each piece with the edge of its loops it lies on.
    OnEdge(Vec<(FaceKey, EdgeKey)>),
    /// Placed by no piece ([`Unplaced`]).
    Nowhere(Unplaced),
}

/// Why no one piece of a face, and no vertex or edge of their loops,
/// places a point ([`lies`]).
#[derive(Clone, Copy)]
enum Unplaced {
    /// Inside several pieces.
    InSeveral,
    /// On no piece.
    Off,
}

impl Unplaced {
    /// A fate cut's end placed so.
    const fn refused(self) -> BooleanError {
        BooleanError::ClassificationInvariant {
            what: match self {
                Self::InSeveral => "a fate cut's end lies inside several pieces of its face",
                Self::Off => "a fate cut's end lies on no piece of its face",
            },
        }
    }
}

/// What a held point that reads definitely off its face's surface is, in
/// [`trim_at`].
const HELD_OFF_CARRIER: &str =
    "a fate cut holds a point on a face's surface that reads definitely off it";

/// The trim's word on a point a fate cut holds on a face's surface, `None`
/// where the trim has none.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] on `OffCarrier`: the point is
/// off the whole surface and not only the face, against what settled it
/// there, so it is not outside the face but a defect.
fn trim_at(at: super::CurvedPlacement) -> Result<Option<super::FaceContainment>, BooleanError> {
    match at {
        super::CurvedPlacement::Trim(at) => Ok(at),
        super::CurvedPlacement::OffCarrier => Err(BooleanError::ClassificationInvariant {
            what: HELD_OFF_CARRIER,
        }),
    }
}

/// Where `p` lies among the faces divided from `root`: inside one, at
/// vertices of their loops, or on edges of them.
///
/// The question is where the point is on the face as it is divided, and the
/// answer names a piece, a vertex or an edge of it: [`crate::contain`]'s, from
/// every piece. [`Run::stands`] asks another, of a kept edge that is not on the
/// face yet.
///
/// A piece that passes `p` more than once names one vertex there. The others are
/// `copies` of one that is named, and are given with it.
///
/// *Not yet*: a spline piece that the join divided. Its new edges have no chart
/// image, and its trim is not read without them
/// (`work/sectarms/a-fate-cut-that-ends-inside-a-divided-spline-face-refuses.md`).
///
/// # Errors
///
/// [`BooleanError::CurvedBooleanUnsupported`] at a piece whose trim places no
/// point there, and what the containment door refuses.
fn lies<T: geom_brep::ScalarLanes>(
    (body, operand): (&Body<T>, Operand),
    root: FaceKey,
    (divisions, copies): (&FaceDivisions, &NullCopies),
    p: Point3<T>,
    band: Band,
) -> Result<Lies, BooleanError> {
    if let Some(one) = one_piece(body, root, divisions) {
        return Ok(Lies::Inside(one));
    }
    let unplaced = |e| contained(e, "a fate cut's end is not placed in its face");
    let (mut inside, mut corners, mut on_edge) = (Vec::new(), Vec::new(), Vec::new());
    for f in pieces(body, root, divisions) {
        // A vertex of the other operand, on the face to within its contact.
        let end = crate::held::Held::settled(p);
        let (at, ..) =
            crate::contain::placement_on_carrier(body, f, end, band).map_err(unplaced)?;
        let at = trim_at(at)?.ok_or_else(|| match body.proven_face(f).surface() {
            Ok(surface) => BooleanError::CurvedBooleanUnsupported {
                operand,
                face: f,
                kind: surface.kind(),
            },
            Err(_) => BooleanError::ClassificationInvariant {
                what: "a fate cut's end is asked of a face with no surface",
            },
        })?;
        match at {
            super::FaceContainment::In => inside.push(f),
            super::FaceContainment::OnVertex(v) => corners.extend(copies.of(v)),
            super::FaceContainment::OnEdge(e) => on_edge.push((f, e)),
            super::FaceContainment::Out => {}
        }
    }
    corners.sort();
    corners.dedup();
    Ok(match (inside.as_slice(), corners.is_empty()) {
        ([one], _) => Lies::Inside(*one),
        ([], false) => Lies::AtCorners(corners),
        ([], true) if !on_edge.is_empty() => Lies::OnEdge(on_edge),
        ([], true) => Lies::Nowhere(Unplaced::Off),
        _ => Lies::Nowhere(Unplaced::InSeveral),
    })
}

/// What the vertices a dropped sector is held at are ([`piece_holding`]).
#[derive(Clone, Copy)]
enum HeldAt {
    /// A pierce's ring vertex, with its null-edge copies.
    RingVertex,
    /// A vertex of the kept face's division.
    DivisionVertex,
}

/// **The piece of the kept face divided from `root` that holds a dropped
/// sector at one of `at`**, its interior along unit `d`: the piece whose
/// corner there holds `d`, or whose empty loop is the lone vertex
/// ([`place`]).
fn piece_holding<T: Decide>(
    (body, operand): (&Body<T>, Operand),
    (at, held): (&[VertexKey], HeldAt),
    root: FaceKey,
    divisions: &FaceDivisions,
    d: Vec3<T>,
    band: Band,
) -> Result<FaceKey, CutError> {
    let refused = |ring, division| {
        CutError::from(BooleanError::ClassificationInvariant {
            what: match held {
                HeldAt::RingVertex => ring,
                HeldAt::DivisionVertex => division,
            },
        })
    };
    match place(
        (body, operand),
        at,
        root,
        divisions,
        Aim::bare(geom_core::UnitVec3::along(d)),
        band,
    )? {
        Some(Place::Corner(h)) => Ok(face_of_he(body, h)?),
        Some(Place::Lone(l, _)) => body.get_loop(l).map(|l| l.face).ok_or_else(|| {
            BooleanError::JoinDesync {
                what: "a ring vertex's loop no longer resolves",
            }
            .into()
        }),
        None => Err(refused(
            "a pierce's ring vertex lies off its kept face",
            "a vertex of a kept face's division lies off its pieces",
        )),
        Some(Place::Along(_)) => Err(refused(
            "a dropped sector held at a pierce runs along a kept edge",
            "a dropped sector held at a vertex of its kept face's division runs along a kept edge",
        )),
    }
}

/// A piece of a divided face, and an edge of its loops.
type Side = (FaceKey, EdgeKey);

/// **How a direction out of `p`, a point inside an edge of a face's division,
/// lies against each piece beside that edge**: for each of `sides` (a piece, and
/// the edge of its loops `p` lies on), the edge's half-edge in it read as a
/// straight corner there ([`corner_holds`]), each bound reaching to the end of
/// the edge it runs to. [`Holds::Along`] and [`Holds::Tied`] are directions
/// along the edge: out, the way the piece's own half-edge runs, or back.
///
/// The one reading of a point inside a division's edge: a pierced corner asks
/// it which piece holds it ([`piece_beside`]), and a chord's end which piece's
/// edge it breaks ([`broken_at`]).
///
/// # Errors
///
/// [`Limit::BesideNoPiece`] on an edge other than a line, whose direction at
/// `p` is not read here. A side of the edge that reads in band escalates as
/// the corner reading does ([`corner_holds`]: the sectors' coincidence), and a
/// piece with no normal at `p` refuses as [`normal_at`] does.
fn beside<T: Decide>(
    (body, operand): (&Body<T>, Operand),
    sides: &[Side],
    p: Point3<T>,
    d: Aim<T>,
    band: Band,
) -> Result<Vec<(Side, Holds)>, CutError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let mut out = Vec::new();
    for &(f, e) in sides {
        if !crate::census::edge_is_line(body, e) {
            return Err(Limit::BesideNoPiece.into());
        }
        let edge = body
            .edge(e)
            .ok_or_else(|| desync("a division edge no longer resolves"))?;
        let plus = edge.record().he_plus;
        let curve = edge.certified().unwrap_or_else(|| {
            unreachable!("{e:?} was read a line above, so its curve is certified")
        });
        let (carrier, (t0, t1)) = (curve.carrier(), curve.params());
        let at = carrier
            .param_near(p, geom::mid_param(t0, t1))
            .ok_or_else(|| desync("a division edge's line does not place its cut point"))?;
        let normal = normal_at(
            ((body, operand), f, p),
            "a piece of a fate cut's kept face has no normal on its division's edge",
            band,
        )?;
        for h in [Some(plus), body.mate(plus)].into_iter().flatten() {
            if body.face_of_half_edge(h) != Some(f) {
                continue;
            }
            let ends =
                [Some(h), body.mate(h)].map(|x| x.and_then(|x| body.half_edge_start_point(x)));
            let (Some(run), [Some(start), Some(end)]) = (departure(body, h), ends) else {
                return Err(desync("a division edge's half-edge does not walk").into());
            };
            let straight = straight_corner(
                carrier,
                (at, (t0, t1)),
                h == plus,
                p,
                (start, end),
                run.ray(),
            );
            let holds = corner_holds(d.placed_at(p), straight, || Ok(false), normal, band)?;
            out.push(((f, e), holds));
        }
    }
    Ok(out)
}

/// **The piece of the kept face beside an edge of its division that
/// holds a dropped sector**, its interior along unit `d`, its vertex at
/// `p` inside that edge ([`beside`]).
///
/// # Errors
///
/// [`Limit::BesideNoPiece`] where no one piece holds `d`, decided along the
/// edge among them; and [`beside`]'s.
fn piece_beside<T: Decide>(
    of: (&Body<T>, Operand),
    sides: &[(FaceKey, EdgeKey)],
    p: Point3<T>,
    d: Vec3<T>,
    band: Band,
) -> Result<FaceKey, CutError> {
    let aim = Aim::bare(geom_core::UnitVec3::along(d));
    let mut holding: Vec<FaceKey> = beside(of, sides, p, aim, band)?
        .into_iter()
        .filter_map(|((f, _), holds)| (holds == Holds::In).then_some(f))
        .collect();
    holding.sort();
    holding.dedup();
    match holding.as_slice() {
        [one] => Ok(*one),
        _ => Err(Limit::BesideNoPiece.into()),
    }
}

/// **The edges of `sides` that the kept edges leaving `p` break there**
/// ([`beside`]): the edge of a piece that one of them runs into, and, for one
/// that runs along the division, the edge of the piece on the side its kept
/// face holds. `leaving` is each kept edge's direction, and whether its kept
/// face lies on its left.
///
/// **One side of a division is broken, and the other not.** The join set a null
/// face between two pieces, so the division is two edges, one bounding each
/// piece, and the finish parts the null face into two section faces, one to a
/// side. A chord of a fate cut lies in a face the selection drops, so the edge
/// it breaks bounds the section face that goes with it. The zip pairs the kept
/// sides' section faces and the null pairs' vertices, and reads neither. The
/// discarded side's record is the one reader of both sides at once, and it reads a
/// broken edge as the edge it was ([`FateCuts::broken`]).
fn broken_at<T: Decide>(
    of: (&Body<T>, Operand),
    sides: &[(FaceKey, EdgeKey)],
    p: Point3<T>,
    leaving: &[(Aim<T>, bool)],
    band: Band,
) -> Result<Vec<EdgeKey>, CutError> {
    let mut broken = Vec::new();
    for &(d, on_left) in leaving {
        for ((_, e), holds) in beside(of, sides, p, d, band)? {
            // A piece lies on the left of its own half-edges.
            let breaks = match holds {
                Holds::In => true,
                Holds::Out => false,
                Holds::Along | Holds::Tied { along_out: true } => on_left,
                Holds::Tied { along_out: false } => !on_left,
            };
            if breaks {
                broken.push(e);
            }
        }
    }
    broken.sort();
    broken.dedup();
    Ok(broken)
}

/// **The straight corner at `p`, a point inside a line edge**, of the
/// half-edge that runs along `run` from `start` to `end` (`forward`
/// where it runs the carrier's `t0` to `t1`): its bound ahead and its
/// bound behind. Each runs along the edge from `p`, at the carrier's
/// parameter `at`, to one of the half-edge's ends, and its reach is
/// that half's, read from `p` ([`crate::cover::halves_reach`]).
/// A straight corner's bounds leave apart: it never wraps.
fn straight_corner<T: Decide>(
    carrier: &geom::Curve3<T>,
    (at, (t0, t1)): (T, (T, T)),
    forward: bool,
    p: Point3<T>,
    (start, end): (Point3<T>, Point3<T>),
    run: Aim<T>,
) -> (Leaving<T>, Leaving<T>) {
    let ends = if forward { (start, end) } else { (end, start) };
    // cover-reader: refuses — a straight corner's two bounds reach, each its own half, along the line edge from the cut point to each end, read as bounds, and the corner holds only where both bounds agree (decide_levered); the margin is monotone in the arm, so a bigger cover can only turn agreement into a straddle, which refuses, never a different sign
    let reaches = crate::cover::halves_reach(carrier, (at, (t0, t1)), p, ends);
    Leaving::halves(run.dir(), run.bend(), reaches, forward)
}

/// The loop half-edge `he` belongs to.
fn loop_of<T: geom_core::Real>(body: &Body<T>, he: HalfEdgeKey) -> Result<LoopKey, BooleanError> {
    body.get_half_edge(he)
        .map(|h| h.parent_loop)
        .ok_or(BooleanError::JoinDesync {
            what: "a fate cut's half-edge no longer resolves",
        })
}

/// A chord the cut has still to draw, as [`rehome`] reads it.
#[derive(Clone)]
struct Owed<T: geom_core::Real> {
    /// The vertices of the dropped face that may hold each end.
    ends: [Vec<VertexKey>; 2],
    /// Points inside it: the middle of what it runs along, and one past that
    /// ([`InsideAsked`]).
    inside: [Point3<T>; 2],
}

/// A kept edge [`cut`] runs, or a stretch of one between two places where the
/// kept edges of another face end on it ([`part`]), its ends settled.
#[derive(Clone)]
struct Run<T: Decide> {
    /// The edge, as the classification recorded it.
    fe: FateEdge,
    /// Whether one kept face lies on both its sides, so that a chord
    /// along it would divide nothing and none is drawn.
    across: bool,
    /// The vertices of the dropped face that may hold each of its ends.
    ends: [Vec<VertexKey>; 2],
    /// The start and end of the edge's kept half, in the holder's clone keys.
    kept_ends: [VertexKey; 2],
    /// Whether it runs to each of them, and is not a stretch that starts or ends
    /// where the edge was parted.
    reaches: [bool; 2],
    /// Its departure from each, the tangent and then the secant.
    leaving: [[Aim<T>; 2]; 2],
    /// Its two ends' points.
    points: [Point3<T>; 2],
    /// Its kept half, and whether that is the edge's plus half.
    kept_he: HalfEdgeKey,
    forward: bool,
    /// The edge's curve, and the parameters of it that it runs over, ascending.
    curve: geom_brep::EdgeCurve<T>,
    over: (T, T),
}

impl<T: Decide> Run<T> {
    /// The chord along it, as one still to be drawn.
    fn owed(&self) -> Owed<T> {
        Owed {
            ends: self.ends.clone(),
            inside: [InsideAsked::OtherMiddles, InsideAsked::PastTheMiddle]
                .map(|asked| self.curve.carrier().eval(asked.of_span(self.over))),
        }
    }

    /// Whether it lies along a line, which alone is read at a point inside it.
    fn is_line(&self) -> bool {
        self.curve.carrier().as_line().is_some()
    }

    /// The direction from its end `1 - toward` to its end `toward`, for a line.
    fn dir(&self, toward: usize) -> Vec3<T> {
        self.leaving[1 - toward][0].dir().get()
    }

    /// Whether `p`, on its line, lies short of its end `toward`
    /// (`FateRead::RunEnd`).
    fn short_of(&self, p: Point3<T>, toward: usize, band: Band) -> Result<bool, BooleanError> {
        let left = (self.points[toward] - p).dot(self.dir(toward));
        let read = crate::validate::decide(FateRead::RunEnd, Margin::of(left), band)?;
        Ok(read == Sign::Positive)
    }

    /// **Whether `p` stands on its line, and short of its ends as `short` asks**
    /// (`FateRead::RunStands`): each of them an end and whether `p` is to be short
    /// of it. One that is decided against says no, whatever the others leave open:
    /// a point clear past an end is not on the edge, however near its line it is.
    /// No is said too of an edge that is no line. It is asked of an edge that is to
    /// be laid, before the face holds it, where [`lies`] asks the division.
    ///
    /// # Errors
    ///
    /// None is decided against, and one reads in band.
    fn stands<const N: usize>(
        &self,
        p: Point3<T>,
        short: [(usize, bool); N],
        band: Band,
    ) -> Result<bool, BooleanError> {
        let Some(line) = self.curve.carrier().as_line() else {
            return Ok(false);
        };
        let asked = core::iter::once(None).chain(short.into_iter().map(Some));
        // any-climb: pin — wedges_a_gap_apart_and_in_band_of_one_line_build
        geom_core::ladder::climb_every(
            FateRead::RunStands,
            asked,
            |ask| match ask {
                None => {
                    let off = Margin::of(line.distance(p));
                    let on = crate::validate::decide(FateRead::RunOn, off, band);
                    on.map(|on| on == Sign::Zero).map_err(BooleanError::from)
                }
                Some((toward, short)) => self.short_of(p, toward, band).map(|is| is == short),
            },
            BooleanError::refusal,
        )
    }

    /// **How it leaves `p`, a point inside it, for its end `toward`**, by its
    /// tangent and then its secant, which a line's both are; and the parameter
    /// of its curve there.
    fn leaving_inside(
        &self,
        p: Point3<T>,
        toward: usize,
    ) -> Result<([Aim<T>; 2], T), BooleanError> {
        let (carrier, (t0, t1)) = (self.curve.carrier(), self.over);
        let t = carrier
            .param_near(p, geom::mid_param(t0, t1))
            .ok_or(BooleanError::JoinDesync {
                what: "a fate cut's kept line does not place a point on it",
            })?;
        let ends = (self.points[1 - toward], self.points[toward]);
        let onward = (toward == 1) == self.forward;
        let from = self.leaving[1 - toward][0];
        let (ahead, _) = straight_corner(carrier, (t, (t0, t1)), onward, p, ends, from);
        Ok(([ahead.ray(); 2], t))
    }
}

/// **Parts each kept line where another kept edge ends inside it**, so
/// that two kept edges that overlap run over the same stretches: the first of
/// them to be drawn divides the face along the stretch, and the other finds it
/// divided ([`lay`]). Two lumps that touch along a line overlap there and share no
/// vertex. Drawn whole, the two chords would lie on each other, and where the two
/// edges end at one point there would be a corner of no angle between them.
///
/// Each end is asked whether it lies on the edge's line and short of both ends of
/// the edge ([`Run::stands`]). The distance is the line's and not the edge's own:
/// that one's foot is held between the edge's ends, and is no expression that is
/// zero.
///
/// An edge that the face `held` already, from end to end, is not parted: other
/// edges may run along parts of it there, and it is divided along its own.
///
/// # Errors
///
/// Whether an end lies on a line, or which of two comes first along it, read in
/// band.
fn part<T: Decide>(
    runs: Vec<Run<T>>,
    root: impl Fn(&FateEdge) -> FaceKey,
    held: impl Fn(&Run<T>) -> Result<bool, BooleanError>,
    band: Band,
) -> Result<Vec<Run<T>>, BooleanError> {
    let meet = |a: &[VertexKey], b: &[VertexKey]| a.iter().any(|v| b.contains(v));
    let mut out = Vec::with_capacity(runs.len());
    for run in &runs {
        // The places inside it, from its start on, each with its vertices.
        let mut stops: Vec<(Vec<VertexKey>, Point3<T>)> = Vec::new();
        let others = runs
            .iter()
            .filter(|o| o.fe.holder == run.fe.holder && root(&o.fe) == root(&run.fe));
        let ends: Vec<_> = others.flat_map(|o| o.ends.iter().zip(&o.points)).collect();
        if !ends.is_empty() && held(run)? {
            out.push(run.clone());
            continue;
        }
        for (ws, &p) in ends {
            let known = run.ends.iter().chain(stops.iter().map(|(ws, _)| ws));
            if known.into_iter().any(|known| meet(known, ws)) {
                continue;
            }
            // question-mark: not-a-search — every other edge's end is read, on the edge or off it.
            if !run.stands(p, [(0, true), (1, true)], band)? {
                continue;
            }
            let mut at = stops.len();
            for (i, (_, q)) in stops.iter().enumerate() {
                let past = Margin::of((p - *q).dot(run.dir(1)));
                // question-mark: which — two stops in order: which of them the end falls before.
                match crate::validate::decide(FateRead::RunEnd, past, band)? {
                    Sign::Positive => {}
                    // Ends at one place have its vertices, and were met above. Two of
                    // other names are each one zero off the line at most and one apart
                    // along it, so where the band escalates at ten times its zero they
                    // are no two places that [`touch`] told apart.
                    Sign::Zero => {
                        return Err(BooleanError::ClassificationInvariant {
                            what: "two kept edges end at one place of a dropped face, at vertices of two names",
                        });
                    }
                    Sign::Negative => {
                        at = i;
                        break;
                    }
                }
            }
            stops.insert(at, (ws.clone(), p));
        }
        // Each stretch from the last stop to the next, then on to the end.
        let mut left = run.clone();
        for (ws, p) in stops {
            let (ahead, t) = run.leaving_inside(p, 1)?;
            let (back, _) = run.leaving_inside(p, 0)?;
            let mut done = left.clone();
            let (t0, t1) = left.over;
            (done.over, left.over) = if run.forward {
                ((t0, t), (t, t1))
            } else {
                ((t, t1), (t0, t))
            };
            (done.ends[1], left.ends[0]) = (ws.clone(), ws);
            (done.points[1], left.points[0]) = (p, p);
            (done.leaving[1], left.leaving[0]) = (back, ahead);
            (done.reaches[1], left.reaches[0]) = (false, false);
            out.push(done);
        }
        out.push(left);
    }
    Ok(out)
}

/// **A kept edge laid along its dropped face** ([`lay`]).
struct Laid<T> {
    /// The half-edges of the face's pieces that it runs along already, each
    /// with its piece on the side the kept face holds.
    along: Vec<HalfEdgeKey>,
    /// Whether some of those run from each of its ends.
    walked: [bool; 2],
    /// Where the rest of it starts and ends, from the kept half's start to its
    /// end: inside one piece all the way, so one chord. `None` where the face
    /// is divided along all of it.
    rest: Option<[Place; 2]>,
    /// The parameters of the edge's curve that the chord runs over, ascending.
    over: (T, T),
}

/// **Whether a piece's boundary leads from `h` to one of `end` along the kept
/// edge's line**: on from `h`'s end (`onward`), or back from its start, through
/// vertices that all stand on the line past that end, which is its end `toward`.
/// `h` runs past it, so the boundary turns back on itself there, with nothing
/// between. A vertex short of the end says no however near the line it is: the
/// boundary has gone by the end and not to it.
fn back_to<T: Decide>(
    body: &Body<T>,
    h: HalfEdgeKey,
    end: &[VertexKey],
    (run, toward, onward): (&Run<T>, usize, bool),
    band: Band,
) -> Result<bool, BooleanError> {
    let desync = || BooleanError::JoinDesync {
        what: "a fate cut's piece does not walk",
    };
    let mut at = h;
    loop {
        let here = body.get_half_edge(at).ok_or_else(desync)?;
        at = if onward { here.next } else { here.prev };
        let half = body.get_half_edge(at).ok_or_else(desync)?;
        if at == h || !crate::census::edge_is_line(body, half.edge) {
            return Ok(false);
        }
        let v = if onward {
            body.half_edge_end(at).ok_or_else(desync)?
        } else {
            half.start
        };
        if end.contains(&v) {
            return Ok(true);
        }
        let p = body
            .get_vertex(v)
            .and_then(|v| body.get_point(v.point))
            .ok_or_else(desync)?;
        // question-mark: not-a-search — a walk: every vertex up to the end has to stand on the line.
        if !run.stands(*p, [(toward, false)], band)? {
            return Ok(false);
        }
    }
}

/// **Lays a kept edge along its dropped face**: the stretches at its two ends
/// that run along the face's division, where nothing is to be cut, and the one
/// between them, where a chord is.
///
/// A kept edge need not match an edge of the division. The division is what the
/// other lumps of the kept operand drew on the face, and two lumps that touch
/// along a line share no vertex on it: the edge can run along a part of one of
/// the division's edges, along several, or along some and then on into a piece.
///
/// **It is walked on the side the kept face holds**, whose pieces are the ones
/// that are substituted: their half-edges run with it from the end that has that
/// side on its left. From there the walk goes on through each half-edge that
/// leaves along it, and from the other end back through each that arrives along
/// it, until the edge's other end is reached, or the face holds no edge that
/// way. Each step goes by the keys and the corner readings of the vertex it is
/// at, and asks one thing more, whether that vertex lies short of the end
/// (`FateRead::RunEnd`).
///
/// **An edge that runs past the end has no vertex there.** The piece's boundary may
/// run on and turn back along the line to the end's own vertex ([`back_to`]): the
/// kept face's outline, which goes on from there, is joined to the edge already.
/// Where it does not, the end is on another loop of the piece, which touches the
/// edge at that point, and the last stretch takes a chord to it, beside the edge
/// and on the side the kept face holds, with nothing between the two.
///
/// **What is left between is one chord**, though the edge may meet the division
/// again inside it. No two edges of the kept operand cross, so it does not cross
/// the division: it touches it there, or runs along the far side of an edge,
/// with nothing between them.
///
/// Only a line is walked past a vertex inside it. Any other edge runs along the
/// division from end to end or not at all.
fn lay<T: Decide>(
    (body, operand): (&Body<T>, Operand),
    run: &Run<T>,
    root: FaceKey,
    (divisions, copies): (&FaceDivisions, &NullCopies),
    band: Band,
) -> Result<Laid<T>, CutError> {
    /// How the rest leaves an end of the walk.
    enum Leaves {
        /// By the corner that its direction reads.
        Read(Found),
        /// By this corner, beside an edge that runs past the kept edge's end.
        Beside(HalfEdgeKey),
    }
    let desync = |what| BooleanError::JoinDesync { what };
    let left = || {
        CutError::from(BooleanError::ClassificationInvariant {
            what: "a fate cut's end left the dropped face as it was cut",
        })
    };
    let read = |at: &[VertexKey], d, secant| {
        places((body, operand), at, root, divisions, (d, secant), band)
    };
    let point = |v| {
        body.get_vertex(v)
            .and_then(|v| body.get_point(v.point))
            .copied()
            .ok_or_else(|| desync("a fate cut's division vertex has no point"))
    };
    // The end with the kept side on its left, and the other.
    let first = usize::from(!run.fe.aligned);
    let last = 1 - first;
    let mut at = run.ends.clone();
    let mut aims = run.leaving;
    let mut along = Vec::new();
    let mut walked = [false; 2];
    let mut found = [None, None];
    // Where the rest starts and ends on the curve, by the kept half's ends.
    let mut over = {
        let (t0, t1) = run.over;
        if run.forward { [t0, t1] } else { [t1, t0] }
    };
    let ascending = |[a, b]: [T; 2]| if run.forward { (a, b) } else { (b, a) };
    for (from, toward) in [(first, last), (last, first)] {
        loop {
            let here = read(&at[from], aims[from][0], false)?.ok_or_else(left)?;
            // The next vertex along the edge, by the half-edge on the kept
            // side: it leaves here at the first end, and arrives at the last.
            let next = if from == first {
                here.leaving(body)
            } else {
                here.arriving(body)
            };
            let ended = |v| run.ends[toward].contains(&v);
            let next = next.first().copied();
            let Some((h, v)) = next.filter(|&(_, v)| run.is_line() || ended(v)) else {
                found[from] = Some(Leaves::Read(here));
                break;
            };
            // question-mark: not-a-search — the walk goes on from this vertex only where it is short.
            let past = !ended(v) && !run.short_of(point(v)?, toward, band)?;
            let end = &run.ends[toward];
            // question-mark: not-a-search — how the walk ends here: the edge is laid either way.
            if past && !back_to(body, h, end, (run, toward, from == first), band)? {
                // The corner on the left of `h` at this end: a corner is named
                // by the half-edge that leaves it.
                let leaves = if from == first {
                    h
                } else {
                    body.get_half_edge(h)
                        .ok_or_else(|| desync("a fate cut's edge no longer resolves"))?
                        .next
                };
                found[from] = Some(Leaves::Beside(leaves));
                break;
            }
            along.push(h);
            walked[from] = true;
            if past || ended(v) {
                return Ok(Laid {
                    along,
                    walked,
                    rest: None,
                    over: ascending(over),
                });
            }
            at[from] = copies.of(v);
            (aims[from], over[from]) = run.leaving_inside(point(v)?, toward)?;
        }
    }
    let [Some(start), Some(end)] = found else {
        unreachable!("both ends were walked to where the face holds no edge")
    };
    let corner = |leaves: Leaves, k: usize| match leaves {
        Leaves::Beside(h) => Ok(Place::Corner(h)),
        Leaves::Read(found) => found
            .corner(|| read(&at[k], aims[k][1], true))?
            .ok_or_else(left),
    };
    Ok(Laid {
        along,
        walked,
        rest: Some([corner(start, 0)?, corner(end, 1)?]),
        over: ascending(over),
    })
}

/// Moves each ring of `old` that the division's new face `new` holds
/// into it (Mäntylä's `laringmv`): a lone vertex minted for a later cut,
/// or a cut's dangling run; the division's own `remainder`, where it
/// split a ring, stays. A ring is read at its
/// vertices and then at points of its own edges
/// ([`side_of_a_loop_the_division_does_not_cross`]), and one that is on the
/// division all along at the middles of the chords the cut has still to draw
/// from it (`owed`), which a lone vertex is there for
/// ([`side_of_what_is_to_come`]), and where those are on it too, at a point past
/// each middle ([`asked_in_turn`]). Two wedges may touch along a line and share no
/// vertex on it, so that a corner of the one stands inside an edge of the
/// other, divided off first.
///
/// The division crosses none of these. A fate cut's edges and the division
/// itself run along the kept copy's edges, and two edges of one valid body
/// never cross; a parting divides the face along an edge that the join left
/// lying in it, which meets the face's loops at its ends alone
/// (`slit::divide`). **Under that premise no ring is given a wrong home**, and
/// without it a completed ring put on the wrong piece is not always loud. A
/// vertex that several kept corners share can hold chords on both sides, and
/// no one piece is then the ring's ([`Limit::RingUnplaced`]).
///
/// One that nothing decides refuses, as the reading's escalation where one
/// read in band. A ring moves through `ring_move_minting`, which mints the
/// rows `new` owes where the ring's own rows do not stand on it.
fn rehome<T: geom_brep::ScalarLanes>(
    body: &mut Body<T>,
    (old, remainder): (FaceKey, LoopKey),
    new: FaceKey,
    owed: &[Owed<T>],
    (band, tol): (Band, Tol),
) -> Result<(), CutError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let rings = body
        .get_face(old)
        .ok_or_else(|| desync("a divided face no longer resolves"))?
        .rings
        .clone();
    // Every ring is read before any moves: the reading cannot walk a
    // lone vertex's loop in `new`.
    let mut moved = Vec::new();
    for ring in rings.into_iter().filter(|&r| r != remainder) {
        let vertices = body
            .loop_vertices(ring)
            .ok_or_else(|| desync("a ring does not walk"))?;
        let side = |p| ring_vertex_rung(body, new, p, band);
        // The premise's residual, a vertex the cut did not identify:
        // `chord_join::paths_rung`. A point on the boundary passes; a limit and
        // one in band are kept, ranked, and refuse only where none places the
        // ring.
        let points = vertices
            .iter()
            .map(|&v| {
                body.get_vertex(v)
                    .and_then(|v| body.get_point(v.point))
                    .copied()
                    .ok_or_else(|| desync("a ring's vertex has no point"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let edges = crate::chord_join::ring_edge_points(body, ring).map_err(BooleanError::from)?;
        let its = points.into_iter().chain(edges);
        let inside =
            match side_of_a_loop_the_division_does_not_cross(FateRead::RingSide, its, side)? {
                DivisionSide::Inside => true,
                DivisionSide::Outside => false,
                DivisionSide::Unsaid => {
                    let owed: Vec<_> = owed
                        .iter()
                        .filter(|o| o.ends.iter().flatten().any(|w| vertices.contains(w)))
                        .map(|o| o.inside)
                        .collect();
                    let margin = |e: &BooleanError| match e {
                        BooleanError::Escalated(asked) => Some(asked.reading()),
                        _ => None,
                    };
                    let questions = [0, 1].into_iter().map(|asked| {
                        let inside = owed.iter().map(|inside| inside[asked]);
                        let said = side_of_what_is_to_come::<T, _, _>;
                        Ok::<_, CutError>(said(FateRead::RingSide, inside, side, margin))
                    });
                    match asked_in_turn(questions)? {
                        ToCome::Side(inside) => inside,
                        ToCome::OnDivision | ToCome::Parted => {
                            return Err(Limit::RingUnplaced.into());
                        }
                        ToCome::Open(e) => return Err(CutError::Open(Limit::RingUnplaced, e)),
                        ToCome::Refused(e) => return Err(e.into()),
                    }
                }
            };
        if inside {
            moved.push(ring);
        }
    }
    for ring in moved {
        body.ring_move_minting(ring, new, tol)?;
    }
    Ok(())
}

/// **Moves each ring of `old` that `new`, a piece divided off it, holds into
/// it** ([`rehome`]), where nothing is still to be cut from any: a hole of the
/// face, or a slit that an edge parted before left ([`super::slit`]).
/// `remainder`, the loop of `old` that the division left there, stays unread:
/// the circle round a disc, or the outline that a line divided.
///
/// # Errors
///
/// [`rehome`]'s: a ring that no point of it places refuses.
pub(super) fn home_whole_rings<T: geom_brep::ScalarLanes>(
    body: &mut Body<T>,
    (old, remainder): (FaceKey, LoopKey),
    new: FaceKey,
    (band, tol): (Band, Tol),
) -> Result<(), BooleanError> {
    Ok(rehome(body, (old, remainder), new, &[], (band, tol))?)
}

/// One ring vertex `p` placed in `new`, as [`rehome`]'s rung: inside or
/// outside answers, a vertex on the boundary passes, and a refusal stands by
/// its own standing.
fn ring_vertex_rung<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    new: FaceKey,
    p: Point3<T>,
    band: Band,
) -> Rung<Result<bool, BooleanError>, BooleanError> {
    // On the carrier `new` shares as closely as the operand's own
    // reading, or the contact that minted it, puts it.
    let held = crate::held::Held::settled(p);
    let at = match crate::contain::placement_on_carrier(body, new, held, band) {
        Ok((at, ..)) => match trim_at(at) {
            Ok(at) => Ok(at),
            Err(defect) => return Rung::Aborts(Err(defect)),
        },
        Err(e) => Err(e),
    };
    match at {
        Ok(Some(super::FaceContainment::In)) => Rung::Answers(Ok(true)),
        Ok(Some(super::FaceContainment::Out)) => Rung::Answers(Ok(false)),
        // The face was just made by the driver: one that does not
        // resolve is a desync.
        Err(super::ContainError::StaleFace(face)) => crate::contain::driver_face_stale(face),
        // Every other refusal is kept, or aborts, as the door's
        // refusal states it is ([`super::ContainError::refusal`]).
        Err(e) => geom_core::ladder::rung_or_abort(e.refusal(), contained(e, ""), Err),
        // On the new face's boundary, or a curved region with no
        // verdict: the vertex says nothing.
        Ok(_) => Rung::Passes,
    }
}

/// The stretch of the kept edge's `curve` over `(t0, t1)` as a chord's spec, run
/// in its own sense (`along`) or back: a line or a circle as the scaffold the join mints
/// its chords on, any other carrier, or a closed one, as an image in
/// `chart`, the dropped face's surface, which the kept one coincides
/// with.
fn along_spec<T: Decide>(
    curve: &geom_brep::EdgeCurve<T>,
    chart: crate::geometry::SurfaceKey,
    (t0, t1): (T, T),
    (along, closed): (bool, bool),
) -> Result<geom_brep::EdgeCurveSpec<T>, BooleanError> {
    let refuse = || BooleanError::ClassificationInvariant {
        what: "a fate cut's kept edge does not restate as a chord on the dropped face's surface",
    };
    let own = curve.restated_in_chart(chart);
    let (carrier, t0, t1) = if along {
        (own.carrier, t0, t1)
    } else {
        (own.carrier.reversed(), T::zero() - t1, T::zero() - t0)
    };
    match carrier.curve() {
        geom::Curve3::Line(_) => geom_brep::EdgeCurveSpec::segment_of_line(carrier, t0, t1),
        geom::Curve3::Circle(..) if !closed => {
            geom_brep::EdgeCurveSpec::arc_of_circle(carrier, t0, t1)
        }
        _ => Some(geom_brep::EdgeCurveSpec {
            description: own.description,
            carrier,
            param_start: t0,
            param_end: t1,
        }),
    }
    .ok_or_else(refuse)
}

/// Joins `from` to `to` in their face along the stretch `over` of the kept
/// edge's `curve` (`forward` where `from` lies toward its plus half's start), returning the half
/// running from `from`'s vertex to `to`'s; a division it makes is
/// recorded in `divisions`, and reads `owed`, the chords still to draw
/// ([`rehome`]).
fn chord<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    (from, to): (Place, Place),
    (curve, over, forward): (&geom_brep::EdgeCurve<T>, (T, T), bool),
    (divisions, owed): (&mut FaceDivisions, &[Owed<T>]),
    band: Band,
    tol: Tol,
) -> Result<HalfEdgeKey, CutError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let start_of = |body: &Body<T>, p: Place| -> Result<VertexKey, BooleanError> {
        match p {
            Place::Corner(h) | Place::Along(h) => body
                .get_half_edge(h)
                .map(|h| h.start)
                .ok_or_else(|| desync("a fate cut's corner no longer resolves")),
            Place::Lone(_, w) => Ok(w),
        }
    };
    let face_of = |body: &Body<T>, p: Place| -> Result<FaceKey, BooleanError> {
        let l = match p {
            Place::Corner(h) | Place::Along(h) => loop_of(body, h)?,
            Place::Lone(l, _) => l,
        };
        body.get_loop(l)
            .map(|l| l.face)
            .ok_or_else(|| desync("a fate cut's loop no longer resolves"))
    };
    let (u, w) = (start_of(body, from)?, start_of(body, to)?);
    let face = face_of(body, from)?;
    if face != face_of(body, to)? {
        return Err(BooleanError::ClassificationInvariant {
            what: "a fate cut's two ends lie in different pieces of the dropped face",
        }
        .into());
    }
    // The kept edge's curve, run from `v`, one of the chord's ends.
    let chart = body
        .get_face(face)
        .map(|f| f.surface)
        .ok_or_else(|| desync("a fate cut's face no longer resolves"))?;
    let run = |v: VertexKey| along_spec(curve, chart, over, (forward == (v == u), false));
    let outer = body
        .get_face(face)
        .map(|f| f.outer)
        .ok_or_else(|| desync("a fate cut's face no longer resolves"))?;
    if u == w {
        // A closed kept edge, both of whose ends are one vertex of the
        // face: a circular edge there (Fig. 9.8b), in one corner of it or
        // lone, or, leaving and returning through two corners of the
        // outer loop, a chord splitting that loop.
        let (site, along) = match (from, to) {
            (Place::Lone(l, _), Place::Lone(m, _)) if l == m => (
                MefSite::Lone { r#loop: l },
                circular(body, face, (curve.carrier(), curve.params()), band)?,
            ),
            (Place::Corner(h0), Place::Corner(h1)) if h0 == h1 => (
                MefSite::Chords { he1: h0, he2: h0 },
                circular(body, face, (curve.carrier(), curve.params()), band)?,
            ),
            (Place::Corner(h0), Place::Corner(h1))
                if loop_of(body, h0)? == outer && loop_of(body, h1)? == outer =>
            {
                (MefSite::Chords { he1: h0, he2: h1 }, forward)
            }
            _ => {
                return Err(Limit::ClosedAtOneVertex.into());
            }
        };
        let made = body.mef(
            site,
            along_spec(curve, chart, over, (along, true))?,
            FaceSurface::Inherit,
            tol,
        )?;
        divisions.push((made.face, face))?;
        let remainder = loop_of(body, made.he_plus)?;
        rehome(body, (face, remainder), made.face, owed, (band, tol))?;
        // The half run in the kept edge's own sense along `forward`.
        return Ok(if along == forward {
            made.he_plus
        } else {
            made.he_minus
        });
    }
    let made = match (from, to) {
        (Place::Corner(h0), Place::Corner(h1)) if loop_of(body, h0)? == loop_of(body, h1)? => {
            // A ring the chord closes splits into the new face's outer
            // loop, which must wind counterclockwise, and the rest.
            let (he1, he2) = if loop_of(body, h0)? == outer {
                (h0, h1)
            } else {
                let normal = crate::face_normal::face_outward_normal(body, face)
                    .ok_or(Limit::RingOnCurved)?;
                // The run `h0 → h1`, back from `w` to `u` along the kept
                // edge.
                let last = body
                    .get_half_edge(h1)
                    .ok_or_else(|| desync("a fate cut's ring does not walk"))?
                    .prev;
                let closing = run(w)?;
                let wound = body
                    .planar_run_winding(
                        (h0, last),
                        RunClosing::of(Some(&closing)),
                        normal.vec(),
                        band,
                    )
                    .map_err(|RunMissesEnd| desync("a fate cut's ring does not walk"))?;
                if winds_ccw(wound)? {
                    (h0, h1)
                } else {
                    (h1, h0)
                }
            };
            let made = body.mef(
                MefSite::Chords { he1, he2 },
                run(start_of(body, Place::Corner(he1))?)?,
                FaceSurface::Inherit,
                tol,
            )?;
            divisions.push((made.face, face))?;
            let remainder = loop_of(body, made.he_plus)?;
            rehome(body, (face, remainder), made.face, owed, (band, tol))?;
            [made.he_plus, made.he_minus]
        }
        (Place::Corner(h0), Place::Corner(h1)) => {
            let (target, ring) = if loop_of(body, h1)? == outer {
                (h1, h0)
            } else {
                (h0, h1)
            };
            let made = body.mekr(
                MekrSite::Cycles { target, ring },
                run(start_of(body, Place::Corner(target))?)?,
                tol,
            )?;
            [made.he_plus, made.he_minus]
        }
        (Place::Corner(target), Place::Lone(ring, _))
        | (Place::Lone(ring, _), Place::Corner(target)) => {
            let made = body.mekr(
                MekrSite::EmptyRing { target, ring },
                run(start_of(body, Place::Corner(target))?)?,
                tol,
            )?;
            [made.he_plus, made.he_minus]
        }
        (Place::Lone(target, _), Place::Lone(ring, _)) => {
            let made = body.mekr(MekrSite::BothEmpty { target, ring }, run(u)?, tol)?;
            [made.he_plus, made.he_minus]
        }
        (Place::Along(_), _) | (_, Place::Along(_)) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "a fate cut runs along an edge at one end only",
            }
            .into());
        }
    };
    Ok(made
        .into_iter()
        .find(|&he| body.get_half_edge(he).is_some_and(|h| h.start == u))
        .ok_or_else(|| desync("a fate cut's chord does not start at its end"))?)
}

/// The sense, the kept edge's own (`true`) or back, in which a circular
/// edge along closed `curve` runs in plane `face`: its minus half bounds
/// the new face's outer loop, which winds counterclockwise, so the plus
/// half runs the way the curve winds clockwise.
fn circular<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    (carrier, params): (&geom::Curve3<T>, (T, T)),
    band: Band,
) -> Result<bool, CutError> {
    let normal =
        crate::face_normal::face_outward_normal(body, face).ok_or(Limit::CircleOnCurved)?;
    let wound = Body::closed_curve_winding((carrier, params), normal.vec(), band);
    Ok(!winds_ccw(wound)?)
}

/// A ring the cut closes with no edge it does not run back along.
const RING_NO_AREA: &str = "a fate cut closes a ring of no area";

/// Whether a ring the cut closes winds counterclockwise, as its own
/// edges read it (`crate::loop_winding`).
///
/// # Errors
///
/// [`super::loop_turn_refused`]'s where its turn does not read;
/// [`Limit::RingUnread`] where an edge of the ring has no reading; a ring
/// that encloses nothing, the broken invariant it is.
fn winds_ccw(wound: LoopWinding) -> Result<bool, CutError> {
    match wound {
        LoopWinding::Wound(turn) => {
            Ok(turn.map_err(super::loop_turn_refused)? == NonzeroSign::Positive)
        }
        LoopWinding::Unsupported(Unwound::Uncertified | Unwound::Undescribed) => {
            Err(Limit::RingUnread.into())
        }
        LoopWinding::EnclosesNothing => {
            Err(BooleanError::ClassificationInvariant { what: RING_NO_AREA }.into())
        }
    }
}

/// The piece of the sector's face, as divided since, that holds the
/// sector's direction at its vertex ([`place`]); the face itself where
/// it is one piece.
///
/// # Errors
///
/// [`place`]'s, the reading in band among them; a vertex no piece of
/// the face holds, or whose direction runs along an edge of it, refuses
/// [`BooleanError::ClassificationInvariant`].
fn sector_piece<T: Decide>(
    (body, operand): (&Body<T>, Operand),
    s: SectorAt<T>,
    (divisions, copies): (&FaceDivisions, &NullCopies),
    band: Band,
) -> Result<FaceKey, CutError> {
    let (he, face, d) = (s.he, s.face, s.dir);
    if let Some(one) = one_piece(body, divisions.root(face), divisions) {
        return Ok(one);
    }
    let v = body
        .get_half_edge(he)
        .ok_or(BooleanError::JoinDesync {
            what: "a sector's half-edge no longer resolves",
        })?
        .start;
    let placed = place(
        (body, operand),
        &copies.of(v),
        divisions.root(face),
        divisions,
        Aim::bare(geom_core::UnitVec3::along(d)),
        band,
    );
    let piece: Result<FaceKey, BooleanError> = match placed? {
        Some(Place::Corner(h)) => face_of_he(body, h),
        Some(Place::Lone(l, _)) => {
            body.get_loop(l)
                .map(|l| l.face)
                .ok_or(BooleanError::JoinDesync {
                    what: "a lone vertex's loop no longer resolves",
                })
        }
        None => Err(BooleanError::ClassificationInvariant {
            what: "a sector's vertex lies on no piece of its divided face",
        }),
        Some(Place::Along(_)) => Err(BooleanError::ClassificationInvariant {
            what: "a sector's bisector runs along an edge of its divided face",
        }),
    };
    Ok(piece?)
}

/// The face holding `he`, in `body`.
fn face_of_he<T: geom_core::Real>(
    body: &Body<T>,
    he: HalfEdgeKey,
) -> Result<FaceKey, BooleanError> {
    body.face_of_half_edge(he).ok_or(BooleanError::JoinDesync {
        what: "a fate cut's half-edge has no face",
    })
}

/// The two bodies of one holder's kept faces, and their division rows: the one that
/// holds them, and the one that dropped faces flush with them.
struct Flush<'a, T: geom_core::Real> {
    kept: &'a Body<T>,
    div_k: &'a FaceDivisions,
    dropped: &'a Body<T>,
    div_d: &'a FaceDivisions,
}

/// [`Flush`] of `holder`; `divisions` are A's rows, then B's.
fn flush<'a, T: Decide + crate::props::AtRestPolicy>(
    red: &'a BooleanReduction<T>,
    [div_a, div_b]: [&'a FaceDivisions; 2],
    holder: Operand,
) -> Flush<'a, T> {
    let (kept, div_k, dropped, div_d) = match holder {
        Operand::A => (&red.a, div_a, &red.b, div_b),
        Operand::B => (&red.b, div_b, &red.a, div_a),
    };
    Flush {
        kept,
        div_k,
        dropped,
        div_d,
    }
}

/// `operand`'s clone.
fn clone_of<T: Decide + crate::props::AtRestPolicy>(
    red: &mut BooleanReduction<T>,
    operand: Operand,
) -> &mut Body<T> {
    match operand {
        Operand::A => &mut red.a,
        Operand::B => &mut red.b,
    }
}

/// Whether one kept face holds the dropped one on both sides of a slit's line that
/// `fe` runs along. A chord along it divides nothing, so none is minted. Its touching
/// ends are not placed, so it is passed over before they are read.
fn runs_across<T: Decide + crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    divisions: [&FaceDivisions; 2],
    fe: &FateEdge,
) -> bool {
    let Flush {
        kept: kept_body,
        div_k,
        ..
    } = flush(red, divisions, fe.holder);
    let root = div_k.root(fe.kept);
    let kept = |e: EdgeKey| {
        kept_body.get_edge(e).and_then(|edge| {
            [edge.he_plus, edge.he_minus]
                .into_iter()
                .filter_map(|he| kept_body.face_of_half_edge(he))
                .find(|&f| div_k.root(f) == root)
        })
    };
    red.fates.across.iter().any(|&(holder, face, pair)| {
        holder == fe.holder
            && face == fe.face
            && pair.contains(&fe.edge)
            && kept(pair[0]).is_some()
            && kept(pair[0]) == kept(pair[1])
    })
}

/// The half of a kept edge that bounds its kept face.
fn kept_half<T: Decide>(
    (kept_body, div_k): (&Body<T>, &FaceDivisions),
    fe: &FateEdge,
) -> Result<HalfEdgeKey, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let kept_root = div_k.root(fe.kept);
    let edge = kept_body
        .get_edge(fe.edge)
        .ok_or_else(|| desync("a fate edge no longer resolves"))?;
    [edge.he_plus, edge.he_minus]
        .into_iter()
        .find(|&he| {
            kept_body
                .face_of_half_edge(he)
                .is_some_and(|f| div_k.root(f) == kept_root)
        })
        .ok_or_else(|| desync("a fate edge does not bound its kept face"))
}

/// **Every place that the kept edges' ends touch a dropped face at.** Those of
/// `skipped`, one for each of the fate edges, are passed over.
///
/// # Errors
///
/// As [`end_at`] and [`touch`].
fn touches<T: Decide + crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    divisions: [&FaceDivisions; 2],
    skipped: &[bool],
    band: Band,
) -> Result<Vec<Touched<T>>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let mut touched = Vec::new();
    for fe in red
        .fates
        .edges
        .iter()
        .zip(skipped)
        .filter_map(|(fe, &skip)| (!skip).then_some(fe))
    {
        let Flush {
            kept: kept_body,
            div_d,
            ..
        } = flush(red, divisions, fe.holder);
        let root = div_d.root(fe.face);
        let edge = kept_body
            .get_edge(fe.edge)
            .ok_or_else(|| desync("a fate edge no longer resolves"))?;
        for he in [edge.he_plus, edge.he_minus] {
            let x = kept_body
                .get_half_edge(he)
                .ok_or_else(|| desync("a fate edge's half-edge no longer resolves"))?
                .start;
            match end_at(red, fe.holder, x, root, div_d)? {
                End::At(_) => {}
                End::Touch(t) => {
                    let known = |p: &Touched<T>| p.on(fe.holder, root) && p.kept.contains(&t);
                    if touched.iter().any(known) {
                        continue;
                    }
                    let no_point = || desync("a fate cut's touching vertex has no point");
                    let key = kept_body.get_vertex(t).ok_or_else(no_point)?.point;
                    let p = *kept_body.get_point(key).ok_or_else(no_point)?;
                    touch(&mut touched, (fe.holder, root), (t, key, p), band)?;
                }
            }
        }
    }
    Ok(touched)
}

/// **Puts a vertex of the dropped face at each place that is touched**, or finds the
/// ones that stand there: the settled places, and each vertex that an edge of a
/// division was broken at ([`FateCuts::broken`]).
///
/// Every edge is broken before any lone vertex is minted, each place read once, on
/// the edges as those before it left them: the containment reading cannot walk an
/// empty loop.
///
/// # Errors
///
/// As [`lies`] and [`broken_at`]; [`Limit::BesideNoPiece`] inside an edge of the
/// division that no kept edge breaks.
#[allow(clippy::type_complexity)]
fn settle<T: Decide + crate::props::AtRestPolicy>(
    red: &mut BooleanReduction<T>,
    divisions: [&FaceDivisions; 2],
    (touched, skipped): (Vec<Touched<T>>, &[bool]),
    copies: &[NullCopies; 2],
    (band, tol): (Band, Tol),
) -> Result<(Vec<Settled<T>>, Vec<(Operand, VertexKey)>), CutError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let (mut settled, mut lone, mut out) = (Vec::new(), Vec::new(), Vec::new());
    for place in touched {
        let (holder, root, p) = (place.holder, place.root, place.point());
        let Flush {
            kept: kept_body,
            div_k,
            dropped: body,
            div_d,
        } = flush(red, divisions, holder);
        let dropped = holder.other();
        // The point is read, not the records: at a vertex of the face's
        // division (such as another kept vertex's ring vertex there, which
        // no record pairs with this one) the chord ends there, its corner
        // read by its direction (`places`); inside an edge of it, at a vertex
        // that breaks the edge; inside one piece, at a lone vertex.
        let sides = match lies(
            (body, dropped),
            root,
            (div_d, &copies[dropped.index()]),
            p,
            band,
        )? {
            Lies::Inside(face) => {
                lone.push((place, face, p));
                continue;
            }
            Lies::AtCorners(corners) => {
                settled.push(Settled { place, at: corners });
                continue;
            }
            Lies::OnEdge(sides) => sides,
            Lies::Nowhere(unplaced) => return Err(unplaced.refused().into()),
        };
        let mut ws = Vec::new();
        let mut leave = Vec::new();
        for (fe, &skip) in red.fates.edges.iter().zip(skipped) {
            if skip || fe.holder != holder || div_d.root(fe.face) != root {
                continue;
            }
            let he = kept_half((kept_body, div_k), fe)?;
            let mate = kept_body
                .mate(he)
                .ok_or_else(|| desync("a fate edge has no mate"))?;
            for (he, starts) in [(he, true), (mate, false)] {
                let start = kept_body
                    .get_half_edge(he)
                    .and_then(|h| kept_body.get_vertex(h.start));
                if start.is_some_and(|v| place.has(v.point)) {
                    let d = departure(kept_body, he)
                        .ok_or_else(|| desync("a fate edge has no direction"))?;
                    leave.push((d.ray(), starts == fe.aligned));
                }
            }
        }
        let broken = broken_at((body, dropped), &sides, p, &leave, band)?;
        let body = clone_of(red, dropped);
        for e in broken {
            let curve = body
                .edge(e)
                .and_then(|e| e.certified())
                .ok_or_else(|| desync("a division edge to break has no certified curve"))?;
            let (t0, t1) = curve.params();
            let at = curve
                .carrier()
                .param_near(p, geom::mid_param(t0, t1))
                .ok_or_else(|| desync("a division edge's line does not place its cut point"))?;
            let w = body.split_edge(e, at, tol)?.vertex;
            out.push((dropped, w));
            ws.push(w);
        }
        if ws.is_empty() {
            return Err(Limit::BesideNoPiece.into());
        }
        settled.push(Settled { place, at: ws });
    }
    for (place, face, p) in lone {
        let body = clone_of(red, place.holder.other());
        let at = vec![super::vtxfac::ring_vertex_in(body, face, p, tol)?.0];
        settled.push(Settled { place, at });
    }
    Ok((settled, out))
}

/// **The kept edges to lay, their ends settled**, each parted where another ends
/// inside it ([`part`]).
///
/// Every end is settled before any chord is drawn: a division reads the chords still
/// owed at a ring's vertices ([`rehome`]). No end depends on the chords drawn before
/// it. [`end_at`] reads the reduction's records, which the cut leaves alone, and
/// whether a face divided from `root` holds one of the vertices they name; a chord
/// adds an edge or divides such a face into two such, so a vertex one of them held
/// stays held, and one none held stays out.
///
/// # Errors
///
/// As [`end_at`], [`places`] and [`part`].
fn runs_of<T: Decide + crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    divisions: [&FaceDivisions; 2],
    (settled, skipped): (&[Settled<T>], &[bool]),
    band: Band,
) -> Result<Vec<Run<T>>, CutError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let mut done = std::collections::BTreeSet::new();
    let mut runs = Vec::new();
    for (&fe, &across) in red.fates.edges.iter().zip(skipped) {
        let Flush {
            kept: kept_body,
            div_k,
            div_d,
            ..
        } = flush(red, divisions, fe.holder);
        let root = div_d.root(fe.face);
        if !done.insert((fe.holder, fe.edge, root)) {
            continue;
        }
        let edge = kept_body
            .edge(fe.edge)
            .ok_or_else(|| desync("a fate edge no longer resolves"))?;
        let kept_he = kept_half((kept_body, div_k), &fe)?;
        let curve = edge
            .certified()
            .cloned()
            .ok_or_else(|| desync("a fate edge has no certified curve"))?;
        let forward = kept_he == edge.record().he_plus;
        let kept_mate = kept_body
            .mate(kept_he)
            .ok_or_else(|| desync("a fate edge has no mate"))?;
        // Each end's tangent, then its chord to the kept edge's midpoint.
        let ends = [kept_he, kept_mate].map(|he| {
            let x = kept_body.get_half_edge(he)?.start;
            let read = |secant| leaving(kept_body, he, secant).map(Leaving::ray);
            Some((x, [read(false)?, read(true)?]))
        });
        let [Some((x0, r0)), Some((x1, r1))] = ends else {
            return Err(desync("a fate edge has no direction").into());
        };
        let at = |x| match end_at(red, fe.holder, x, root, div_d)? {
            End::At(ws) => Ok(ws),
            End::Touch(t) => settled
                .iter()
                .find(|s| s.place.on(fe.holder, root) && s.place.kept.contains(&t))
                .map(|p| p.at.clone())
                .ok_or(BooleanError::JoinDesync {
                    what: "a touching fate cut end is not placed",
                }),
        };
        if across
            && [x0, x1].into_iter().try_fold(false, |touch, x| {
                Ok::<_, BooleanError>(
                    touch || matches!(end_at(red, fe.holder, x, root, div_d)?, End::Touch(_)),
                )
            })?
        {
            continue;
        }
        runs.push(Run {
            fe,
            across,
            ends: [at(x0)?, at(x1)?],
            kept_ends: [x0, x1],
            reaches: [true; 2],
            leaving: [r0, r1],
            points: {
                let point = |x| {
                    kept_body
                        .get_vertex(x)
                        .and_then(|v| kept_body.get_point(v.point))
                        .copied()
                        .ok_or_else(|| desync("a fate edge's end has no point"))
                };
                [point(x0)?, point(x1)?]
            },
            kept_he,
            forward,
            over: curve.params(),
            curve,
        });
    }
    let root = |fe: &FateEdge| flush(red, divisions, fe.holder).div_d.root(fe.face);
    // Whether the dropped face holds an edge along `run` from end to end, its
    // piece on the kept side.
    let held = |run: &Run<T>| {
        let Flush {
            dropped: body,
            div_d,
            ..
        } = flush(red, divisions, run.fe.holder);
        let first = usize::from(!run.fe.aligned);
        let (at, to) = (&run.ends[first], &run.ends[1 - first]);
        let read = (run.leaving[first][0], false);
        let of = (body, run.fe.holder.other());
        let found = places(of, at, root(&run.fe), div_d, read, band)?;
        Ok(found.is_some_and(|f| f.leaving(body).iter().any(|(_, v)| to.contains(v))))
    };
    Ok(part(runs, root, held, band)?)
}

/// What [`draw`] drew.
struct Drawn {
    /// Each half whose face is substituted, by the operand that holds it, with the
    /// kept half whose face holds that.
    halves: Vec<(Operand, HalfEdgeKey, HalfEdgeKey)>,
    chords: Vec<Chord>,
}

/// **Lays each of `runs` along its dropped face** ([`lay`]), and draws the chord
/// that each leaves.
///
/// # Errors
///
/// As [`lay`] and [`chord`]; a kept edge whose side that the kept face holds is no
/// piece's.
fn draw<T: Decide + crate::props::AtRestPolicy>(
    red: &mut BooleanReduction<T>,
    divisions: &mut [&mut FaceDivisions; 2],
    runs: &[Run<T>],
    copies: &[NullCopies; 2],
    (band, tol): (Band, Tol),
) -> Result<Drawn, CutError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let mut out = Drawn {
        halves: Vec::new(),
        chords: Vec::new(),
    };
    let mut rest = runs;
    while let Some((run, after)) = rest.split_first() {
        rest = after;
        let Run {
            fe,
            across,
            forward,
            kept_he,
            ..
        } = *run;
        let [x0, x1] = run.kept_ends;
        let dropped = fe.holder.other();
        let div_d = &mut *divisions[dropped.index()];
        let root = div_d.root(fe.face);
        let body = clone_of(red, dropped);
        let Laid {
            along,
            walked,
            rest: free,
            over,
        } = lay(
            (body, dropped),
            run,
            root,
            (div_d, &copies[dropped.index()]),
            band,
        )?;
        // The dropped face's side of the kept edge that the kept face holds:
        // the kept half's own side where the copies' normals agree, the other
        // where they are opposed.
        let reaches = [0, 1].map(|k| run.reaches[k] && !walked[k]);
        out.halves
            .extend(along.into_iter().map(|h| (dropped, h, kept_he)));
        let Some([p0, p1]) = free else {
            continue;
        };
        if across {
            continue;
        }
        // A run that will draw no chord, since the face holds an edge
        // along it by then, is among them: its edge does not cross the
        // division either, and it is asked only where the ring would
        // refuse without it.
        let owed: Vec<Owed<T>> = rest
            .iter()
            .filter(|r| !r.across && r.fe.holder == fe.holder && div_d.root(r.fe.face) == root)
            .map(Run::owed)
            .collect();
        let c = chord(
            body,
            (p0, p1),
            (&run.curve, over, forward),
            (div_d, &owed),
            band,
            tol,
        )?;
        let h = body
            .get_half_edge(c)
            .cloned()
            .ok_or_else(|| desync("a fate cut's chord no longer resolves"))?;
        let end = body
            .half_edge_end(c)
            .ok_or_else(|| desync("a fate cut's chord has no end"))?;
        out.chords.push(Chord {
            operand: dropped,
            edge: h.edge,
            along: fe.edge,
            ends: [h.start, end],
            kept_ends: [x0, x1],
            reaches,
        });
        let mate = body
            .mate(c)
            .ok_or_else(|| desync("a fate cut's chord has no mate"))?;
        let half = if fe.aligned { c } else { mate };
        let face = face_of_he(body, half)?;
        if div_d.root(face) != root || body.null_face_pair(face).is_some() {
            return Err(BooleanError::ClassificationInvariant {
                what: "the side of a fate edge the kept face holds lies in no piece of the dropped face",
            }
            .into());
        }
        out.halves.push((dropped, half, kept_he));
    }
    Ok(out)
}

/// Checks that each chord has two pieces beside it.
///
/// # Errors
///
/// [`Limit::DividesNothing`].
fn each_divides<T: Decide + crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    chords: &[Chord],
) -> Result<(), CutError> {
    let desync = |what| BooleanError::JoinDesync { what };
    for chord in chords {
        let body = match chord.operand {
            Operand::A => &red.a,
            Operand::B => &red.b,
        };
        let edge = body.get_edge(chord.edge);
        let c = edge
            .ok_or_else(|| desync("a fate cut's chord no longer resolves"))?
            .he_plus;
        let mate = body
            .mate(c)
            .ok_or_else(|| desync("a fate cut's chord has no mate"))?;
        if face_of_he(body, c)? == face_of_he(body, mate)? {
            return Err(Limit::DividesNothing.into());
        }
    }
    Ok(())
}

/// **Every substituted fragment**, sorted and once each: the piece beside each of
/// `halves`, and the one at each dropped sector that a kept copy holds wholly.
///
/// # Errors
///
/// As [`sector_piece`], [`lies`], [`piece_holding`] and [`piece_beside`].
fn substituted<T: Decide + crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    divisions: [&FaceDivisions; 2],
    halves: &[(Operand, HalfEdgeKey, HalfEdgeKey)],
    copies: &[NullCopies; 2],
    band: Band,
) -> Result<Vec<SubstitutedFace>, CutError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let mut corners: Vec<(Operand, FaceKey, FaceKey)> = Vec::new();
    for &(operand, half, kept_he) in halves {
        let Flush {
            kept: kept_body,
            dropped: body,
            ..
        } = flush(red, divisions, operand.other());
        corners.push((
            operand,
            face_of_he(body, half)?,
            face_of_he(kept_body, kept_he)?,
        ));
    }
    for fc in &red.fates.corners {
        let dropped = fc.holder.other();
        let Flush {
            kept: kept_body,
            div_k,
            dropped: body,
            div_d,
        } = flush(red, divisions, fc.holder);
        let [theirs, ours] = [dropped, fc.holder].map(|o| &copies[o.index()]);
        let face = sector_piece((body, dropped), fc.dropped, (div_d, theirs), band)?;
        let by = match fc.kept {
            KeptAt::Sector(s) => sector_piece((kept_body, fc.holder), s, (div_k, ours), band)?,
            KeptAt::Pierced(f, at, d) => {
                let root = div_k.root(f);
                let ring = red.pierce_rings.iter().find(|r| {
                    r.operand == fc.holder && div_k.root(r.face) == root && r.pierces.contains(&at)
                });
                match (one_piece(kept_body, root, div_k), ring) {
                    (Some(one), _) => one,
                    (None, Some(ring)) => {
                        let copies = ours.of(ring.ring_vertex);
                        let held = (kept_body, fc.holder);
                        piece_holding(held, (&copies, HeldAt::RingVertex), root, div_k, d, band)?
                    }
                    // No ring serves the pierce where the point lies on the
                    // kept face's division: the piece is the one whose
                    // corner there holds the sector, at a vertex of the
                    // division or inside an edge of it.
                    (None, None) => {
                        let p = body
                            .get_vertex(at)
                            .and_then(|v| body.get_point(v.point))
                            .copied()
                            .ok_or_else(|| desync("a piercing vertex has no point"))?;
                        match lies((kept_body, fc.holder), root, (div_k, ours), p, band)? {
                            Lies::Inside(one) => one,
                            Lies::AtCorners(corners) => piece_holding(
                                (kept_body, fc.holder),
                                (&corners, HeldAt::DivisionVertex),
                                root,
                                div_k,
                                d,
                                band,
                            )?,
                            Lies::OnEdge(sides) => {
                                piece_beside((kept_body, fc.holder), &sides, p, d, band)?
                            }
                            Lies::Nowhere(unplaced) => return Err(unplaced.refused().into()),
                        }
                    }
                }
            }
        };
        corners.push((dropped, face, by));
    }
    let mut substituted: Vec<SubstitutedFace> = corners
        .into_iter()
        .map(|(operand, face, by)| SubstitutedFace { operand, face, by })
        .collect();
    substituted.sort();
    substituted.dedup();
    Ok(substituted)
}

/// **Divides each dropped coincident face where its fate changes**
/// (module docs), after the join: `divisions` are each operand's face
/// division rows, A's then B's, which each chord that divides a face
/// extends.
///
/// # Errors
///
/// The Euler operators' refusals; a cut that cannot be placed (an end in
/// no one piece or corner of the dropped face) or that divides nothing;
/// [`BooleanError::Escalated`] where a placement reads in band (a ring
/// of a divided face that no vertex and no edge at one places, one of them
/// left open); and any
/// refusal past the cuts (a corner's kept face, a key that no longer
/// resolves).
pub(super) fn cut<T: Decide + crate::props::AtRestPolicy>(
    red: &mut BooleanReduction<T>,
    divisions: [&mut FaceDivisions; 2],
    band: Band,
    tol: Tol,
) -> Result<FateCuts, CutError> {
    let [div_a, div_b] = divisions;
    let copies = [Operand::A, Operand::B].map(|o| NullCopies::of_operand(&red.null_edges, o));
    let before = [&*div_a, &*div_b];
    let across = |fe| runs_across(red, before, fe);
    let skipped: Vec<bool> = red.fates.edges.iter().map(across).collect();
    let touched = touches(red, before, &skipped, band)?;
    let (settled, broken) = settle(red, before, (touched, &skipped), &copies, (band, tol))?;
    let runs = runs_of(red, before, (&settled, &skipped), band)?;
    let mut divisions = [div_a, div_b];
    let Drawn { halves, chords } = draw(red, &mut divisions, &runs, &copies, (band, tol))?;
    each_divides(red, &chords)?;
    let divided = divisions.map(|d| &*d);
    Ok(FateCuts {
        substituted: substituted(red, divided, &halves, &copies, band)?,
        chords,
        broken,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use core::f64::consts::TAU;
    use std::sync::Arc;

    use geom::{Curve3, NurbsCurve3};
    use geom_core::spline::{KnotVector, Knots};
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{CutError, Limit, circular, winds_ccw};
    use crate::body::Body;
    use crate::boolean::{BooleanDecision, BooleanError, Operand};
    use crate::entity::FaceKey;
    use crate::loop_winding::{LoopWinding, Unwound};

    /// The places of `x`, each a point on the x axis, in band zeros, and a vertex
    /// with a point of its own; how many stand at each.
    fn places_of<T: geom_core::Decide>(x: &[T]) -> Result<Vec<usize>, BooleanError> {
        let band = Band::linear(Tol::witness()).unwrap();
        let mut places = Vec::new();
        for (i, &x) in (1..).zip(x) {
            let raw = slotmap::KeyData::from_ffi((1 << 32) | i);
            let p = Point3::new(x * T::from_f64(Tol::witness().eps()), T::zero(), T::zero());
            let on = (Operand::A, FaceKey::from(raw));
            let on = (
                on.0,
                places.first().map_or(on.1, |p: &super::Touched<T>| p.root),
            );
            super::touch(&mut places, on, (raw.into(), raw.into(), p), band)?;
        }
        Ok(places.iter().map(|p| p.kept.len()).collect())
    }

    /// **One place is points that are each within the band's zero of every other**,
    /// in whatever order they come: a row of them whose ends are in band of each
    /// other is refused, and never one place or two by which came first.
    #[test]
    fn a_place_is_points_that_are_pairwise_at_one_another() {
        for (x, places) in [
            ([0.0, 0.0, 0.0], vec![3]),
            ([0.0, 0.45, 0.9], vec![3]),
            ([0.0, 0.5, 40.0], vec![2, 1]),
        ] {
            assert_eq!(places_of(&x).unwrap(), places, "{x:?}");
        }
        for x in [[0.0, 0.8, 1.6], [0.8, 0.0, 1.6], [1.6, 0.0, 0.8]] {
            let row = places_of(&x);
            assert!(
                matches!(row, Err(BooleanError::Escalated(_))),
                "{x:?}: {row:?}"
            );
        }
    }

    /// **Two corners whose distance moves with a box** are at one place or apart
    /// where every member says so. Where members differ a split may decide it, and
    /// where every one is in band none does.
    #[test]
    fn two_corners_over_a_box_are_told_apart_as_their_members_are() {
        use geom_core::{Interval, Real as _};
        let over = |lo, hi| places_of(&[Interval::from_f64(0.0), Interval::from_bounds(lo, hi)]);
        assert_eq!(over(-0.5, 0.5).unwrap(), [2]);
        assert_eq!(over(20.0, 40.0).unwrap(), [1, 1]);
        for (ends, fin) in [((0.0, 40.0), false), ((3.0, 5.0), true)] {
            let read = over(ends.0, ends.1);
            let Err(BooleanError::Escalated(asked)) = &read else {
                panic!("{ends:?}: {read:?}");
            };
            assert_eq!(asked.reading().terminal_sliver, fin, "{ends:?}");
        }
    }

    /// A brick and its face facing `+z`.
    fn upward_face() -> (Body<f64>, FaceKey) {
        let body = crate::test_support_fixtures::brick::<f64>(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            Tol::witness(),
        );
        let up = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                crate::face_normal::face_outward_normal(&body, f).is_some_and(|n| n.vec().z > 0.5)
            })
            .unwrap();
        (body, up)
    }

    /// A closed polyline as a degree-1 spline, corner `i` at `knots[i]`.
    fn polyline(knots: &[f64], pts: &[(f64, f64)]) -> (Curve3<f64>, (f64, f64)) {
        let (first, last) = (knots[0], knots[knots.len() - 1]);
        let row = [&[first], knots, &[last]].concat();
        let curve = NurbsCurve3::new(
            Knots::from(KnotVector::clamped(row, 1).unwrap()),
            pts.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
            vec![1.0; pts.len()],
        )
        .unwrap();
        (Curve3::Nurbs(Arc::new(curve)), (first, last))
    }

    /// **A closed kept edge is wound by its whole curve, wherever its
    /// parameter runs slowly**: the unit square with its left side dented
    /// in to (0.3, 0.5), counterclockwise about `+z`, area 0.85. Nine
    /// tenths of the parameter is spent on the dent, so points at eighths
    /// of it see the dent alone, which winds clockwise.
    #[test]
    fn a_closed_kept_edge_is_wound_by_its_whole_curve() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, up) = upward_face();
        let corners = [
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (0.3, 0.5),
            (0.0, 0.0),
        ];
        let mut back = corners;
        back.reverse();
        let (ccw, span) = polyline(&[0.0, 0.03, 0.06, 0.1, 0.55, 1.0], &corners);
        assert!(!circular(&body, up, (&ccw, span), band).unwrap(), "ccw");
        let (cw, span) = polyline(&[0.0, 0.45, 0.9, 0.94, 0.97, 1.0], &back);
        assert!(circular(&body, up, (&cw, span), band).unwrap(), "cw");
    }

    /// **A ring whose turn a movement could reverse refuses naming its
    /// edge**, not as a broken invariant: a circle turns whichever way
    /// its centre reads, so one of radius 2.5 ε reads, and one of 0.9 ε
    /// does not. A ring with an edge that has no reading is a limit of the
    /// cut.
    #[test]
    fn a_ring_winding_in_band_escalates_as_its_own_decision() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (body, up) = upward_face();
        let circle = |r: f64| {
            Curve3::circle(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(r),
                Vec3::unit_x(),
            )
        };
        let err =
            circular(&body, up, (&circle(0.9 * tol.eps()), (0.0, TAU)), band).expect_err("unread");
        assert!(!circular(&body, up, (&circle(2.5 * tol.eps()), (0.0, TAU)), band).unwrap());
        assert!(
            matches!(
                err,
                CutError::Refused(BooleanError::Escalated(asked)) if matches!(asked.decision(), BooleanDecision::LoopTurn(crate::LoopTurnWhy::Together([
                        crate::LoopTurnEdge::Closing,
                        crate::LoopTurnEdge::Closing,
                    ])))
            ),
            "{err:?}"
        );
        assert!(matches!(
            winds_ccw(LoopWinding::Unsupported(Unwound::Uncertified)),
            Err(CutError::Limit(Limit::RingUnread))
        ));
    }

    /// **A kept edge leaving along a corner's bound is read one order
    /// down**: in `z = 0` about `+z`, the cusp a crescent narrows to,
    /// from the outer rim `r = 0.5` leaving `+y` round to the inner rim
    /// `r = 0.3` arriving along it, both bending toward `−x`. An arc
    /// leaving `+y` with the curvature `1/r` lies inside the cusp for
    /// `0.3 < r < 0.5`, and outside it bending harder or straight; the
    /// outer rim's own curvature ties with it. At a half-plane corner, an
    /// arc leaving along the bound it arrives by lies in the corner iff it
    /// bends into it.
    #[test]
    fn a_kept_edge_tangent_to_a_bound_reads_its_side_one_order_down() {
        use super::{Holds, Leaving, corner_holds};
        use geom_brep::LeverBounds;
        let band = Band::linear(Tol::witness()).unwrap();
        let (up, y) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0));
        let edge = |dir, k: f64| {
            Leaving::fixture(
                dir,
                LeverBounds::Exact(geom_core::test_support::fixture_lever(0.6)),
                Some(Vec3::new(-k, 0.0, 0.0)),
            )
        };
        let at = |k: f64, ((out, back), (ko, kb)): ((Vec3<f64>, Vec3<f64>), (f64, f64))| {
            corner_holds(
                edge(y, k).ray(),
                (edge(out, ko), edge(back, kb)),
                || Ok(false),
                up,
                band,
            )
            .unwrap()
        };
        let cusp = ((y, y), (2.0, 1.0 / 0.3));
        assert_eq!(at(1.0 / 0.4, cusp), Holds::In, "r = 0.4 runs into the cusp");
        assert_eq!(
            at(5.0, cusp),
            Holds::Out,
            "r = 0.2 bends past the inner rim"
        );
        assert_eq!(
            at(0.0, cusp),
            Holds::Out,
            "a line runs outside the outer rim"
        );
        assert_eq!(
            at(2.0, cusp),
            Holds::Tied { along_out: true },
            "the outer rim's own curvature ties with it"
        );
        let half = ((-y, y), (0.0, 0.0));
        assert_eq!(
            at(-1.0, half),
            Holds::In,
            "bending toward +x, into the corner"
        );
        assert_eq!(at(1.0, half), Holds::Out, "bending toward -x, out of it");
        assert_eq!(
            at(0.0, half),
            Holds::Tied { along_out: false },
            "straight along the bound it arrives by"
        );
    }
}

/// **A fate corner whose arm is known only from both sides refuses
/// where its two readings disagree**: the arm a spline edge's reach from
/// its start gives, on a window where its parameter crawls (clustered
/// knots, weights 1e±3), read from below by the samples and from above
/// through the whole carrier's speed bound about 90 times over. A cut
/// `θ = 1e-6` off the corner's first bound reads along it at the bound
/// from below and strictly inside at the bound from above, so the corner
/// places it neither way: it refuses as the sectors' coincidence, its
/// diagnosis the straddle, as an in-band corner reading refuses.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod corner_bounds_rows {
    use geom_brep::LeverBounds;
    use geom_core::{Band, Point3, Vec3};

    use super::{Aim, Holds, Leaving, corner_holds};
    use crate::boolean::{BooleanDecision, BooleanError};

    use geom_core::test_support::fixture_lever;

    /// A straight bound leaving along `dir`, reaching `reach`.
    fn bound(dir: Vec3<f64>, reach: LeverBounds<f64>) -> Leaving<f64> {
        Leaving::fixture(dir, reach, Some(Vec3::new(0.0, 0.0, 0.0)))
    }

    /// The straddle a corner refuses with, under `name`.
    fn straddles(got: Result<Holds, BooleanError>, name: geom_core::Predicate) {
        match got {
            Err(BooleanError::Escalated(diag))
                if matches!(diag.decision(), BooleanDecision::Coincidence(..)) =>
            {
                assert_eq!(diag.predicate, name)
            }
            other => panic!("the corner refuses with {name}, got {other:?}"),
        }
    }

    #[test]
    fn a_corner_whose_arm_is_known_from_both_sides_refuses_where_they_disagree() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let p = Point3::new;
        let wild = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(
                    vec![
                        0.0,
                        0.0,
                        0.0,
                        0.0,
                        0.5,
                        0.500_000_1,
                        0.500_000_2,
                        1.0,
                        1.0,
                        1.0,
                        1.0,
                    ],
                    3,
                )
                .unwrap(),
                vec![
                    p(0.0, 0.0, 0.0),
                    p(1.0, 2.0, 0.0),
                    p(2.0, -1.0, 1.0),
                    p(3.0, 0.5, 0.0),
                    p(4.0, 1.0, 0.0),
                    p(5.0, 0.0, 2.0),
                    p(6.0, 0.0, 0.0),
                ],
                vec![1.0, 1e3, 1e-3, 1e3, 1e-3, 1e3, 1.0],
            )
            .unwrap(),
        ));
        let (t0, t1) = (0.2, 0.2001);
        // A bound from above that passes the reach many times over: the
        // whole carrier's net, which a reader with no window would read.
        let start = wild.eval(t0);
        let loose = geom_brep::ExtentBall::of_cover_from(Some(&wild.cover().unwrap()), start)
            .lever_from(start);
        let arm = geom_brep::edge_reach_bounds(&wild, (t0, t1), start, loose);
        let LeverBounds::Between { below, above } = arm else {
            panic!("a spline's reach is known from both sides, got {arm:?}");
        };
        let theta = 1e-6_f64;
        let d = Vec3::new(theta.cos(), theta.sin(), 0.0);
        let bounds = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let n = Vec3::new(0.0, 0.0, 1.0);
        let at = |arm| {
            let bounds = (bound(bounds.0, arm), bound(bounds.1, arm));
            corner_holds(
                Aim::bare(geom_core::UnitVec3::along(d)),
                bounds,
                || Ok(false),
                n,
                band,
            )
        };
        // Each bound alone places the cut, and they differ.
        assert!(matches!(at(LeverBounds::Exact(above)), Ok(Holds::In)));
        assert!(matches!(at(LeverBounds::Exact(below)), Ok(Holds::Along)));
        // Read at both, the corner refuses with the straddle.
        straddles(at(arm), crate::rows::FateRead::WedgeStraddle.erased());
    }

    /// **A kept edge tangent to a bound is read one order down at both
    /// ends of a reach known from both sides**: a quarter corner from
    /// `x̂` to `ŷ` about `+z`, the edge leaving along `x̂`, the straight
    /// bound with it, bending into the corner by `κ = 1.2e-9`. Its
    /// parting `κ·l²/2` reads Zero at the reach from below, `l = 1`, and
    /// past the band at the reach from above, `l = 5`: from below alone
    /// the edge ties with the bound, from above alone it lies in the
    /// corner, and read at both the corner refuses with the straddle.
    #[test]
    fn a_tangent_edge_read_one_order_down_refuses_where_its_reach_straddles() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (x, y, n) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let at = |reach| {
            let edge = Leaving::fixture(x, reach, Some(Vec3::new(0.0, 1.2e-9, 0.0)));
            let bounds = (
                bound(x, reach),
                bound(y, LeverBounds::Exact(fixture_lever(1.0))),
            );
            corner_holds(edge.ray(), bounds, || Ok(false), n, band)
        };
        assert!(matches!(
            at(LeverBounds::Exact(fixture_lever(1.0))),
            Ok(Holds::Tied { along_out: true })
        ));
        assert!(matches!(
            at(LeverBounds::Exact(fixture_lever(5.0))),
            Ok(Holds::In)
        ));
        straddles(
            at(LeverBounds::Between {
                below: fixture_lever(1.0),
                above: fixture_lever(5.0),
            }),
            crate::rows::FateRead::WedgeBendStraddle.erased(),
        );
    }

    /// **A cut `θ` inside a corner beside its long bound**, the short
    /// bound setting the corner's arm: `θ` times the short bound reads
    /// Zero, `θ` times the long one definite. Read at the long bound's
    /// reach, a cut with no reach of its own or a long one lies in the
    /// corner, where the arm would read it along the bound; a cut no
    /// longer than the short bound lies along it.
    #[test]
    fn a_cut_beside_a_long_bound_is_read_at_the_shorter_of_their_reaches() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (long, short) = (
            LeverBounds::Exact(fixture_lever(1.0)),
            LeverBounds::Exact(fixture_lever(1e-6)),
        );
        let theta = 1e-4_f64;
        let d = Vec3::new(theta.cos(), theta.sin(), 0.0);
        let bounds = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let n = Vec3::new(0.0, 0.0, 1.0);
        let at = |reach: Option<LeverBounds<f64>>, (out, back)| {
            let d = Aim::aim_fixture(
                d,
                reach.map_or(crate::star::corner::AimReach::Bare, |r| {
                    crate::star::corner::AimReach::Edge(geom_brep::EdgeReach::fixture(r))
                }),
                None,
            );
            let bounds = (bound(bounds.0, out), bound(bounds.1, back));
            corner_holds(d, bounds, || Ok(false), n, band)
        };
        assert!(
            matches!(at(None, (long, short)), Ok(Holds::In)),
            "no reach of its own"
        );
        assert!(
            matches!(at(Some(long), (long, short)), Ok(Holds::In)),
            "a long cut"
        );
        assert!(
            matches!(at(Some(short), (long, short)), Ok(Holds::Along)),
            "a short cut"
        );
        assert!(
            matches!(at(None, (short, short)), Ok(Holds::Along)),
            "at the arm"
        );
    }
}

/// **A tangent tied with a corner's bound places no corner**: the top
/// face of the unit brick at its corner `(0, 0, 1)`, bounded there by
/// its edges along `+x` and `+y`, one leaving the vertex and one
/// arriving. A straight cut leaving along either edge ties with it, both
/// bending by zero, and its secant, pointed into the face, lies in the
/// face's corner: `Found::corner` refuses rather than read that secant, at the
/// bound the face's edge leaves by and at the one it arrives by. The
/// same cut bending into the face places in the corner.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tie_rows {
    use geom_brep::LeverBounds;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{Aim, CutError, Limit, Place, places};
    use crate::boolean::Operand;
    use crate::lineage::{FaceDivisions, LineageRows};

    use geom_core::test_support::fixture_lever;

    #[test]
    fn a_tangent_tied_with_either_bound_places_no_corner() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let top = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                crate::face_normal::face_outward_normal(&body, f).is_some_and(|n| n.vec().z > 0.5)
            })
            .expect("the top face");
        let corner = body
            .vertices()
            .find(|(_, v)| {
                body.get_point(v.point)
                    .is_some_and(|p| (*p - Point3::new(0.0, 0.0, 1.0)).norm() < 1e-12)
            })
            .map(|(k, _)| k)
            .expect("the corner");
        let divisions = FaceDivisions::new(LineageRows::FaceDivisions);
        let diagonal = Vec3::new(1.0, 1.0, 0.0).normalize();
        let at = |dir: Vec3<f64>, bend: Vec3<f64>| {
            let reach = crate::star::corner::AimReach::Edge(geom_brep::EdgeReach::fixture_at(
                LeverBounds::Exact(fixture_lever(0.5)),
                Point3::new(0.0, 0.0, 1.0),
            ));
            let tangent = Aim::aim_fixture(dir, reach, Some(bend));
            let secant = Aim::aim_fixture(diagonal, reach, None);
            let read = |d, secant| {
                let of = (&body, Operand::A);
                places(of, &[corner], top, &divisions, (d, secant), band)
            };
            match read(tangent, false)? {
                Some(found) => found.corner(|| read(secant, true)),
                None => Ok(None),
            }
        };
        let straight = Vec3::new(0.0, 0.0, 0.0);
        for (dir, into) in [
            (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
            (Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
        ] {
            assert!(
                matches!(at(dir, straight), Err(CutError::Limit(Limit::NoCorner))),
                "tied along {dir:?}: {:?}",
                at(dir, straight)
            );
            assert!(
                matches!(at(dir, into), Ok(Some(Place::Corner(_)))),
                "bending into the face along {dir:?}: {:?}",
                at(dir, into)
            );
        }
    }
}

#[cfg(test)]
mod held_off_rows {
    use super::{HELD_OFF_CARRIER, trim_at};
    use crate::boolean::BooleanError;
    use crate::contain::{CurvedPlacement, FaceContainment};

    /// **A point that a fate cut holds on a surface and that reads off it is
    /// a defect, not a point outside the face** ([`trim_at`]). The trim's
    /// own word passes as it is.
    #[test]
    fn a_held_point_off_its_surface_is_not_outside_the_face() {
        assert!(matches!(
            trim_at(CurvedPlacement::OffCarrier),
            Err(BooleanError::ClassificationInvariant {
                what: HELD_OFF_CARRIER
            })
        ));
        for at in [None, Some(FaceContainment::In), Some(FaceContainment::Out)] {
            let read = trim_at(CurvedPlacement::Trim(at));
            assert!(matches!(read, Ok(read) if read == at), "{at:?}: {read:?}");
        }
    }
}

/// **A point the reduction put on a face within its contact's band is
/// placed among the face's pieces**, its residual half a band past the
/// zero band: a cut's end ([`lies`]) and a ring's vertex ([`rehome`]).
///
/// Red (a panic in `Held::check`) where either is held as constructed on
/// the carrier.
#[cfg(test)]
mod held_in_band_rows {
    #![allow(clippy::unwrap_used)]

    use geom_brep::EdgeCurveSpec;
    use geom_core::{Band, Point3, Tol};

    use super::{Lies, NullCopies, lies, rehome};
    use crate::body::Body;
    use crate::entity::{FaceKey, HalfEdgeKey, LoopBoundary, LoopKey};
    use crate::euler::{MefSite, MevSite};
    use crate::lineage::FaceDivisions;

    /// The half of `face`'s outer loop that starts at `(x, y, 1)`.
    pub(super) fn outer_from(body: &Body<f64>, face: FaceKey, (x, y): (f64, f64)) -> HalfEdgeKey {
        let outer = body.get_face(face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            unreachable!("a brick's face has a cycle")
        };
        body.loop_cycle(first)
            .unwrap()
            .into_iter()
            .find(|&he| {
                let p = body.half_edge_start_point(he).unwrap();
                (p - Point3::new(x, y, 1.0)).norm() < 0.1
            })
            .unwrap()
    }

    /// A lone-vertex ring of `face` at `p`.
    pub(super) fn lone_ring(
        body: &mut Body<f64>,
        face: FaceKey,
        p: Point3<f64>,
        tol: Tol,
    ) -> LoopKey {
        let he = outer_from(body, face, (0.0, 0.0));
        let line = EdgeCurveSpec::line_between(body.half_edge_start_point(he).unwrap(), p);
        let site = MevSite::Fan { he1: he, he2: he };
        let chord = body.mev(site, p, line, tol).unwrap();
        body.kemr(chord.he_plus, chord.he_minus).unwrap().ring
    }

    #[test]
    fn a_point_a_hair_past_the_band_off_a_divided_face_is_placed() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body =
            crate::test_support_fixtures::brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol);
        let top = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                crate::face_normal::face_outward_normal(&body, f).is_some_and(|n| n.vec().z > 0.5)
            })
            .unwrap();
        let z = 1.0 + 1.5 * band.zero();
        // One point on each side of the diagonal the face is divided along.
        let points = [(1.5, 0.5), (0.5, 1.5)].map(|(x, y)| Point3::new(x, y, z));
        let rings = points.map(|p| lone_ring(&mut body, top, p, tol));
        let (he1, he2) = (
            outer_from(&body, top, (0.0, 0.0)),
            outer_from(&body, top, (2.0, 2.0)),
        );
        let made = body.mef_chord(MefSite::Chords { he1, he2 }, tol).unwrap();
        let remainder = body.get_half_edge(he2).unwrap().parent_loop;
        assert!(rehome(&mut body, (top, remainder), made.face, &[], (band, tol)).is_ok());
        let homes = rings.map(|r| body.get_loop(r).unwrap().face);
        assert!(
            homes == [made.face, top] || homes == [top, made.face],
            "one ring moves: {homes:?}"
        );

        let divisions = FaceDivisions::from_rows([(made.face, top)]).unwrap();
        for (p, home) in points.into_iter().zip(homes) {
            // The rings' own vertices are not what places a cut's end.
            let p = Point3::new(p.x + 0.1, p.y + 0.1, p.z);
            let at = lies(
                (&body, crate::Operand::A),
                top,
                (&divisions, &NullCopies::default()),
                p,
                band,
            );
            assert!(matches!(at, Ok(Lies::Inside(f)) if f == home), "at {p:?}");
        }
    }
}

/// **A lone vertex on the edge of the piece a cut divides off goes with
/// the chords it waits for** ([`rehome`]). The brick's top is divided
/// along its diagonal, and the vertex stands at the middle of it.
#[cfg(test)]
mod owed_rows {
    #![allow(clippy::unwrap_used)]

    use geom_core::{Band, Point3, Tol};

    use super::held_in_band_rows::{lone_ring, outer_from};
    use super::{BooleanError, CutError, Limit, Owed, rehome};
    use crate::euler::MefSite;

    /// A chord's middle, by where it stands.
    #[derive(Clone, Copy)]
    enum Middle {
        /// Beside the diagonal, on the side of `(2, 0)` or of `(0, 2)`.
        Beside { low: bool },
        /// On the diagonal, and the point past it beside.
        On,
        /// On the diagonal, and the point past it too.
        Along,
        /// Off it by half a band past the zero band.
        InBand,
    }

    /// Whether the vertex ends on the side of `(2, 0)`, where the chords
    /// owed at it have these `middles`; `at_it` is whether they end there.
    fn low(middles: &[Middle], at_it: bool) -> Result<bool, CutError> {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body =
            crate::test_support_fixtures::brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol);
        let top = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                crate::face_normal::face_outward_normal(&body, f).is_some_and(|n| n.vec().z > 0.5)
            })
            .unwrap();
        let ring = lone_ring(&mut body, top, Point3::new(1.0, 1.0, 1.0), tol);
        let vertex = body.loop_vertices(ring).unwrap();
        let (he1, he2) = (
            outer_from(&body, top, (0.0, 0.0)),
            outer_from(&body, top, (2.0, 2.0)),
        );
        let elsewhere = vec![body.get_half_edge(he1).unwrap().start];
        let made = body.mef_chord(MefSite::Chords { he1, he2 }, tol).unwrap();
        let remainder = body.get_half_edge(he2).unwrap().parent_loop;
        let owed: Vec<Owed<f64>> = middles
            .iter()
            .map(|&m| {
                let (x, y) = match m {
                    Middle::Beside { low: true } => (1.5, 0.5),
                    Middle::Beside { low: false } => (0.5, 1.5),
                    Middle::On | Middle::Along => (1.5, 1.5),
                    Middle::InBand => (1.5 + 1.5 * band.zero() * 2f64.sqrt(), 1.5),
                };
                // The point past the middle is on the side of `(2, 0)`, but of one
                // along the diagonal.
                let along = matches!(m, Middle::Along);
                let past = Point3::new(1.5, if along { 1.5 } else { 0.5 }, 1.0);
                Owed {
                    ends: [
                        elsewhere.clone(),
                        if at_it {
                            vertex.clone()
                        } else {
                            elsewhere.clone()
                        },
                    ],
                    inside: [Point3::new(x, y, 1.0), past],
                }
            })
            .collect();
        rehome(&mut body, (top, remainder), made.face, &owed, (band, tol))?;
        let home = body.get_loop(ring).unwrap().face;
        let outer = body.get_face(home).unwrap().outer;
        Ok(body.loop_vertices(outer).unwrap().into_iter().any(|v| {
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            (*p - Point3::new(2.0, 0.0, 1.0)).norm() < 0.1
        }))
    }

    /// Red where only the vertex is read. A chord that runs along the
    /// diagonal says nothing beside one that leaves it, and neither does
    /// one whose middle reads in band, whichever is asked first.
    #[test]
    fn a_lone_vertex_on_the_new_pieces_edge_goes_with_the_chords_it_is_owed() {
        for side in [true, false] {
            let beside = Middle::Beside { low: side };
            for middles in [
                vec![beside],
                vec![Middle::Along, beside],
                vec![Middle::On, beside],
                vec![Middle::InBand, beside],
                vec![beside, Middle::InBand, beside],
            ] {
                assert!(matches!(low(&middles, true), Ok(l) if l == side));
            }
        }
    }

    /// **The points past the middles are asked only where every middle is on the
    /// division** ([`asked_in_turn`]): each lies on the side of `(2, 0)`, and a
    /// middle on the other side is believed, one in band refuses.
    ///
    /// Red where they are asked beside the middles, in their place, or not at
    /// all.
    #[test]
    fn a_lone_vertex_goes_by_points_past_the_middles_only_where_those_are_on_the_edge() {
        let other = Middle::Beside { low: false };
        assert!(matches!(low(&[Middle::On], true), Ok(true)));
        assert!(matches!(low(&[Middle::On, other], true), Ok(false)));
        for middles in [vec![Middle::InBand], vec![Middle::On, Middle::InBand]] {
            let got = low(&middles, true);
            assert!(
                matches!(got, Err(CutError::Open(Limit::RingUnplaced, _))),
                "{got:?}"
            );
        }
    }

    /// **A finished ring whose vertices are both on the division is read by
    /// its own edge**: an arc from one point of the diagonal to another,
    /// bulging to either side of it, with no chord owed.
    ///
    /// Red where the ring's own edges are not asked.
    #[test]
    fn a_ring_with_its_vertices_on_the_new_pieces_edge_goes_with_its_own_edge() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        for side in [1.0, -1.0] {
            let mut body =
                crate::test_support_fixtures::brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol);
            let top = body
                .faces()
                .map(|(f, _)| f)
                .find(|&f| {
                    crate::face_normal::face_outward_normal(&body, f)
                        .is_some_and(|n| n.vec().z > 0.5)
                })
                .unwrap();
            let (from, to) = (Point3::new(0.7, 0.7, 1.0), Point3::new(1.3, 1.3, 1.0));
            let ring = lone_ring(&mut body, top, from, tol);
            // The half circle on the chord, which a quarter turn from its start
            // takes to `(1, -1)`'s side of the diagonal, or the other.
            let circle = geom::Curve3::circle(
                Point3::new(1.0, 1.0, 1.0),
                geom_core::Vec3::new(0.0, 0.0, side),
                geom_core::Size::fixture(0.3 * 2f64.sqrt()),
                geom_core::Vec3::new(-1.0, -1.0, 0.0).normalize(),
            );
            let arc = geom_brep::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(circle),
                0.0,
                core::f64::consts::PI,
            )
            .unwrap();
            let site = crate::euler::MevSite::Lone { r#loop: ring };
            body.mev(site, to, arc, tol).unwrap();
            let (he1, he2) = (
                outer_from(&body, top, (0.0, 0.0)),
                outer_from(&body, top, (2.0, 2.0)),
            );
            let made = body.mef_chord(MefSite::Chords { he1, he2 }, tol).unwrap();
            let remainder = body.get_half_edge(he2).unwrap().parent_loop;
            rehome(&mut body, (top, remainder), made.face, &[], (band, tol)).unwrap();
            let home = body.get_loop(ring).unwrap().face;
            let corner = Point3::new(1.0 + side, 1.0 - side, 1.0);
            let outer = body.get_face(home).unwrap().outer;
            assert!(body.loop_vertices(outer).unwrap().into_iter().any(|v| {
                let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                (*p - corner).norm() < 0.1
            }));
        }
    }

    /// Red where the first chord that decides is taken.
    #[test]
    fn a_lone_vertex_whose_chords_leave_on_two_sides_is_no_one_pieces() {
        let sides = [true, false].map(|low| Middle::Beside { low });
        let back = [sides[1], sides[0]];
        for middles in [&sides, &back] {
            assert!(matches!(
                low(middles, true),
                Err(CutError::Limit(Limit::RingUnplaced))
            ));
        }
    }

    /// Red where the chords are not held to end at the vertex.
    #[test]
    fn a_lone_vertex_no_chord_places_refuses() {
        let unplaced = |got| matches!(got, Err(CutError::Limit(Limit::RingUnplaced)));
        assert!(unplaced(low(&[], true)));
        assert!(unplaced(low(&[Middle::Along], true)));
        assert!(unplaced(low(&[Middle::Beside { low: true }], false)));
        assert!(matches!(
            low(&[Middle::Along, Middle::InBand], true),
            Err(CutError::Open(
                Limit::RingUnplaced,
                BooleanError::Escalated { .. }
            ))
        ));
    }
}

/// **A point held on a divided spline face is placed by the piece that
/// holds it, and one definitely off the face's surface is a defect**: a
/// spline face reads its carrier always, and `Held::check` passes a spline
/// by, so this reading alone finds the broken premise there.
///
/// Red where `OffCarrier` is read as outside the piece: the cut's end is
/// then nowhere, and the ring stays where it is, both without a word.
#[cfg(test)]
mod held_on_a_spline_rows {
    #![allow(clippy::unwrap_used)]

    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{HELD_OFF_CARRIER, Lies, NullCopies, lies, rehome};
    use crate::body::Body;
    use crate::entity::{FaceKey, HalfEdgeKey, LoopKey};
    use crate::lineage::FaceDivisions;
    use crate::spline_region::rows::{holed_sheet, twisted};

    const TWIST: f64 = 0.6;

    /// The patch's square less a square inside it, `more` cut out of the
    /// face round it: the body, the outer piece, and the one in the hole.
    ///
    /// Every hole's bridge runs from the outer turn's third corner to the
    /// hole's first, along a row of the patch, where it is straight.
    fn divided(more: &[&[(f64, f64)]]) -> (Body<f64>, FaceKey, FaceKey) {
        let hole = [(0.6, 0.6), (0.6, 0.8), (0.4, 0.8), (0.4, 0.4), (0.6, 0.4)];
        let outer = [(0.1, 0.1), (0.9, 0.1), (0.9, 0.6), (0.9, 0.9), (0.1, 0.9)];
        let holes = [&[&hole[..]][..], more].concat();
        let (body, around) = holed_sheet(&twisted(TWIST), &outer, &holes);
        // The hole's sides bound the two pieces and no other face.
        let first = side_of(&body, body.get_face(around).unwrap().rings[0]);
        let inner = body.face_of_half_edge(body.mate(first).unwrap()).unwrap();
        (body, around, inner)
    }

    /// The first side of `ring`.
    fn side_of(body: &Body<f64>, ring: LoopKey) -> HalfEdgeKey {
        match body.get_loop(ring).unwrap().boundary {
            crate::entity::LoopBoundary::Cycle { first } => first,
            _ => unreachable!("a hole has sides"),
        }
    }

    /// The patch's point at `(u, v)`, `off` along its normal there.
    fn at(u: f64, v: f64, off: f64) -> Point3<f64> {
        let normal = Vec3::new(-TWIST * v, -TWIST * u, 1.0).normalize();
        twisted(TWIST).eval(u, v) + normal * off
    }

    #[test]
    fn a_cuts_end_off_a_spline_face_is_a_defect_and_not_outside_it() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, around, inner) = divided(&[]);
        let divisions = FaceDivisions::from_rows([(inner, around)]).unwrap();
        let read = |p| {
            lies(
                (&body, crate::Operand::A),
                around,
                (&divisions, &NullCopies::default()),
                p,
                band,
            )
        };
        for (p, home) in [(at(0.25, 0.5, 0.0), around), (at(0.5, 0.45, 0.0), inner)] {
            let read = read(p);
            assert!(matches!(read, Ok(Lies::Inside(f)) if f == home), "at {p:?}");
        }
        for off in [2.0 * band.escalate(), 0.1] {
            let read = read(at(0.25, 0.5, off));
            assert!(
                matches!(
                    read,
                    Err(super::BooleanError::ClassificationInvariant {
                        what: HELD_OFF_CARRIER
                    })
                ),
                "{off} off is a defect"
            );
        }
    }

    /// The second hole is stored on the patch and then moved off it: no
    /// operator makes an edge that leaves its face's surface.
    #[test]
    fn a_ring_off_a_spline_face_is_a_defect_and_does_not_move() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        // A square about `v = 0.55` from `u` on, moved `off` along `z`.
        let ring_at = |u: f64, off: f64| {
            let hole = [(u + 0.1, 0.6), (u, 0.6), (u, 0.5), (u + 0.1, 0.5)];
            let (mut body, around, inner) = divided(&[&hole]);
            let rings = &body.get_face(around).unwrap().rings;
            let (remainder, ring) = (rings[0], rings[1]);
            for v in body.loop_vertices(ring).unwrap() {
                let point = body.get_vertex(v).unwrap().point;
                body.points.get_mut(point).unwrap().z += off;
            }
            let read = rehome(&mut body, (around, remainder), inner, &[], (band, tol));
            (read, body.get_loop(ring).unwrap().face == inner)
        };
        for (u, moves) in [(0.2, false), (0.45, true)] {
            let (read, moved) = ring_at(u, 0.0);
            assert!(read.is_ok(), "from u = {u}: {read:?}");
            assert_eq!(moved, moves, "from u = {u}");
        }
        let (read, moved) = ring_at(0.45, 0.1);
        assert!(
            read.as_ref()
                .is_err_and(|e| format!("{e:?}").contains(HELD_OFF_CARRIER)),
            "{read:?}"
        );
        assert!(!moved, "a ring with no place moves nowhere");
    }
}

/// **A spline leaves a vertex along its tangent, not its chord**: the
/// sweep rows' Bézier sheet, whose arc leaves `(0, 0, 0)` along
/// `(1, 2, 0)` while its chord runs along `x̂`
/// (`sectors::spline_departure_rows`, the sector walk's twin).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_departure_rows {
    use crate::test_support_fixtures::bezier_arc_sheet;
    use geom_core::Vec3;

    #[test]
    fn a_fate_cut_reads_a_splines_tangent() {
        let (body, edge) = bezier_arc_sheet(1.0, 1.0, geom_core::Tol::witness());
        let he = body.get_edge(edge).unwrap().he_plus;
        let leaving = super::departure(&body, he).unwrap();
        let (dir, len) = (leaving.dir().get(), leaving.reach().outside_the_arm());
        let tangent = Vec3::new(1.0, 2.0, 0.0).normalize();
        assert!(
            (dir - tangent).norm() < 1e-12,
            "the arc leaves along its tangent (1, 2, 0)/√5, got {dir:?}"
        );
        // The arc's farthest point from its start is its end, 2 off: the
        // samples read it from below (the end is one), and the edge's
        // cover from above, its pieces' nets over quarters of the span,
        // within a few percent of it and short of the control net's reach
        // √5.
        let geom_brep::LeverBounds::Between { below, above } = len else {
            panic!("a spline's reach is known from both sides, got {len:?}");
        };
        assert!(
            (below.length() - 2.0).abs() < 1e-12 && (2.0..2.2).contains(&above.length()),
            "with its reach from the start between 2 and the bound's slack: {below:?}, {above:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod straight_corner_rows {
    use geom_core::{Point3, Vec3};

    use super::{Leaving, straight_corner};

    /// **A straight corner's bounds each reach to their own end.** The
    /// unit edge along `x`, cut at `0.1`: run with the carrier, the bound
    /// ahead reaches `0.9` to the edge's end and the bound behind `0.1`
    /// to its start; run against it, the other way about. Each bound read
    /// over the other's piece would reach the farther end both ways.
    #[test]
    fn a_straight_corners_bounds_each_reach_to_their_own_end() {
        let line = geom::Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let p = Point3::new(0.1, 0.0, 0.0);
        let (a, b) = (Point3::origin(), Point3::new(1.0, 0.0, 0.0));
        for (forward, (start, end), (ahead, behind)) in
            [(true, (a, b), (0.9, 0.1)), (false, (b, a), (0.1, 0.9))]
        {
            let run = Leaving::fixture(
                if forward {
                    Vec3::unit_x()
                } else {
                    -Vec3::unit_x()
                },
                geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(1.0)),
                None,
            );
            let (there, back) = straight_corner(
                &line,
                (0.1, (0.0, 1.0)),
                forward,
                p,
                (start, end),
                run.ray(),
            );
            for (what, bound, want) in [("ahead", there, ahead), ("behind", back, behind)] {
                let got = bound.reach().outside_the_arm().above().length();
                assert!(
                    (got - want).abs() < 1e-12,
                    "forward {forward}, the bound {what} reaches {want}, got {got}"
                );
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod bisector_rows {
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Vec3};

    use super::inside;
    use crate::boolean::BooleanError;
    use crate::boolean::sectors::{BoolSector, BoundSupport};
    use crate::entity::{FaceKey, HalfEdgeKey};

    /// A planar sector between `x̂` and a bound `δ` short of its
    /// opposite, its bounds reaching `0.01` and `0.1`.
    fn sector(delta: f64) -> BoolSector<f64> {
        let (near, far) = (fixture_lever(0.01), fixture_lever(0.1));
        BoolSector {
            carried: None,
            he: HalfEdgeKey::default(),
            start: Vec3::new(1.0, 0.0, 0.0),
            end: Vec3::new(-delta.cos(), delta.sin(), 0.0),
            start_reach: BoundSupport::Extent(near),
            end_reach: BoundSupport::Extent(far),
            face: FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(geom_brep::OutwardNormal::from_chart(
                Vec3::new(0.0, 0.0, 1.0),
                geom_brep::FaceSense::ALONG,
            )),
            bend: crate::bound_side::FaceBend::Plane,
            // The departures' metering arm, which this reading does not use.
            arm: fixture_lever(1.0),
        }
    }

    /// **The bisector's length is read at its bounds' nearer reach.**
    /// Bounds `5e-8` short of opposite read `5e-10` at the nearer reach
    /// `0.01`, half the band's zero: a sector a half-turn wide, no inside,
    /// an invariant refusal. A unit arm would read `5e-8`, past the
    /// escalation, and the farther reach `5e-9`, in band. Bounds `3e-7`
    /// short read `3e-9`, in band: the corner's coincidence refusal. Bounds
    /// `1e-5` short read `1e-7`, an inside.
    #[test]
    fn a_sector_a_half_turn_wide_at_its_nearer_reach_has_no_bisector() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        assert!(
            matches!(
                inside(&sector(5e-8), None, band),
                Err(BooleanError::ClassificationInvariant { .. })
            ),
            "5e-8 short of a half-turn: no inside at the nearer reach"
        );
        assert!(
            matches!(
                inside(&sector(3e-7), None, band),
                Err(BooleanError::Escalated(asked)) if matches!(asked.decision(), crate::boolean::BooleanDecision::Coincidence(..))
            ),
            "3e-7 short of a half-turn: in band at the nearer reach"
        );
        let dir = inside(&sector(1e-5), None, band).expect("1e-5 short: an inside");
        assert!(
            dir.y > 0.99,
            "the bisector points between the bounds: {dir:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tip_count_rows {
    use geom_core::{Band, Decide, ErrorTextReading, Interval, Point3, Tol};

    use super::tip_wraps;
    use crate::body::Body;
    use crate::boolean::{BooleanError, Operand, SlitFaceGap};
    use crate::entity::{FaceKey, HalfEdgeKey, LoopBoundary, LoopKey};
    use crate::euler::{MefSite, MevSite};
    use crate::props::AtRestPolicy;
    use crate::test_support_fixtures::{plane_every_face, plant_ring_face};

    /// The tips' opening: `0.9e-6 rad`, so over a `1 mm` side the two
    /// sides part by `0.9e-9 m`, one ray within a band of `1e-9 m`.
    const OPENING: f64 = 0.9e-6;

    /// A spike whose two sides leave its tip, the origin, [`OPENING`]
    /// apart, one `1 mm` long and the other a metre. Its shortest run, a
    /// `0.2 mm` jog, is far from the tip, and every other corner is
    /// square. Counterclockwise about `+z`, the tip first.
    fn spike() -> Vec<(f64, f64)> {
        let far = 1.0 + 2e-4;
        vec![
            (0.0, 0.0),
            (1e-3, 0.0),
            (1e-3, -1.0),
            (1.0, -1.0),
            (1.0, -0.5),
            (far, -0.5),
            (far, OPENING * far),
        ]
    }

    /// An outline with two such tips, at the origin and at `(3, −1)`,
    /// each with a `1 mm` side, and no run shorter. Counterclockwise
    /// about `+z`, the first tip first.
    fn two_spikes() -> Vec<(f64, f64)> {
        two_spikes_with(1e-3)
    }

    /// [`two_spikes`] with the second tip's short side `side` long, its
    /// two sides still `0.9e-9 m` apart at that lever.
    fn two_spikes_with(side: f64) -> Vec<(f64, f64)> {
        vec![
            (0.0, 0.0),
            (1e-3, 0.0),
            (1e-3, -1.0),
            (3.0, -1.0),
            (3.0 - side, -1.0 + OPENING * 1e-3),
            (3.0 - side, 1.0),
            (1.0, 1.0),
            (1.0, OPENING),
        ]
    }

    /// A square lamina holding `rim` as a ring of one face and as the
    /// outline of the face that covers it: `[host, cover, plain]`, the
    /// first two with their half-edge leaving the rim's first corner,
    /// the third the lamina's other face, a plain square, with a
    /// half-edge of its outline.
    fn lamina_with<T: Decide + AtRestPolicy>(
        rim: &[(f64, f64)],
    ) -> (Body<T>, [(FaceKey, HalfEdgeKey); 3]) {
        let tol = Tol::witness();
        let lift = |&(x, y): &(f64, f64)| Point3::new(x, y, 0.0).map(T::from_f64);
        let outer = [(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)];
        let mut body = Body::<T>::new();
        let seed = body
            .mvfs(lift(&outer[0]), geom_brep::FaceSense::ALONG)
            .unwrap();
        let first = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                lift(&outer[1]),
                tol,
            )
            .unwrap();
        let mut chain = vec![first];
        for p in &outer[2..] {
            let prev = chain.last().unwrap().he_minus;
            chain.push(
                body.mev_line(
                    MevSite::Fan {
                        he1: prev,
                        he2: prev,
                    },
                    lift(p),
                    tol,
                )
                .unwrap(),
            );
        }
        let n = chain.len();
        let close = body
            .find_half_edge(seed.face, chain[n - 1].vertex, chain[n - 2].vertex)
            .unwrap();
        let front = body
            .mef_chord(
                MefSite::Chords {
                    he1: close,
                    he2: first.he_plus,
                },
                tol,
            )
            .unwrap();
        let rim: Vec<Point3<T>> = rim.iter().map(lift).collect();
        let tip = plant_ring_face(&mut body, front.he_plus, &rim, tol)
            .strut
            .vertex;
        plane_every_face(&mut body, tol);
        let first_of = |l: LoopKey| {
            let LoopBoundary::Cycle { first } = body.get_loop(l).unwrap().boundary else {
                panic!("a walked loop");
            };
            first
        };
        let leaving_tip = |l: LoopKey| {
            body.loop_cycle(first_of(l))
                .unwrap()
                .into_iter()
                .find(|&he| body.get_half_edge(he).unwrap().start == tip)
        };
        let (mut host, mut cover, mut plain) = (None, None, None);
        for (f, face) in body.faces() {
            if let [ring] = face.rings.as_slice() {
                host = Some((f, leaving_tip(*ring).unwrap()));
            } else if let Some(he) = leaving_tip(face.outer) {
                cover = Some((f, he));
            } else {
                plain = Some((f, first_of(face.outer)));
            }
        }
        (body, [host.unwrap(), cover.unwrap(), plain.unwrap()])
    }

    /// `tip_wraps` on each lane, as text: `wraps`, `spur`, `unread`, or
    /// the escalated margin's enclosure.
    fn read<T: Decide + AtRestPolicy>(
        rim: &[(f64, f64)],
        face: usize,
        band: Band,
    ) -> Result<bool, Option<(f64, f64)>> {
        let (body, faces) = lamina_with::<T>(rim);
        match tip_wraps((&body, Operand::A), faces[face], band) {
            Ok(wraps) => Ok(wraps),
            Err(BooleanError::SlitFaceGlued {
                gap: SlitFaceGap::TipUnread,
                ..
            }) => Err(None),
            Err(BooleanError::Escalated(diag))
                if diag.predicate == super::FateRead::Corner.erased() =>
            {
                Err(Some(match diag.margin.diagnostic_f64_for_error_text() {
                    ErrorTextReading::Value(m) => (m, m),
                    ErrorTextReading::Enclosure { lo, hi } => (lo, hi),
                    ErrorTextReading::Invalid => panic!("an unreadable margin: {diag:?}"),
                }))
            }
            Err(other) => panic!("{other:?}"),
        }
    }

    const HOST: usize = 0;
    const COVER: usize = 1;
    const PLAIN: usize = 2;

    /// **A half-turn corner admitted within the band still counts as
    /// one.** The spike's tip turns [`OPENING`] short of a half-turn,
    /// which leaves the loop's other corners `2.9e-7` half-turns off a
    /// whole count: the face the spike is a ring of wraps the tip, and
    /// the face it outlines holds a spur there. So with two tips. On
    /// both lanes.
    #[test]
    fn a_tip_admitted_at_a_millimetre_reach_is_counted_as_its_half_turn() {
        fn row<T: Decide + AtRestPolicy>(lane: &str) {
            let band = Band::new(1e-9, 1e-8).unwrap();
            for (name, rim) in [("one tip", spike()), ("two tips", two_spikes())] {
                assert_eq!(
                    read::<T>(&rim, HOST, band),
                    Ok(true),
                    "{lane}, {name}: the ring's tip, wrapped"
                );
                assert_eq!(
                    read::<T>(&rim, COVER, band),
                    Ok(false),
                    "{lane}, {name}: the outline's spur"
                );
            }
        }
        row::<f64>("f64");
        row::<Interval>("Interval");
    }

    /// **The count is metered at its half-turn corners' levers, not at
    /// the loop's shortest run.** In a band whose zero holds a quarter
    /// turn at the spike's `0.2 mm` jog, the one tip, read at its `1 mm`
    /// lever, is still counted. On both lanes.
    #[test]
    fn a_run_shorter_than_the_tips_lever_does_not_meter_the_count() {
        let band = Band::new(2.5e-4, 9e-4).unwrap();
        assert_eq!(read::<f64>(&spike(), COVER, band), Ok(false), "f64");
        assert_eq!(
            read::<Interval>(&spike(), COVER, band),
            Ok(false),
            "Interval"
        );
    }

    /// **The half-turn corners share the meter, at the least of their
    /// levers.** Two tips admitted at `1 mm` each leave the count's gap
    /// from a mark levered at half a millimetre: in a band that holds
    /// `0.5 mm` the count escalates as a corner does, quoting it, and in
    /// a band whose zero holds it the tip is unread, where either tip's
    /// own corner is a half-turn at its `1 mm` lever and one tip alone
    /// would count. A second tip admitted at `4 mm` changes nothing: the
    /// shorter lever meters both. On both lanes.
    #[test]
    fn two_admitted_tips_are_counted_at_half_their_least_lever() {
        fn row<T: Decide + AtRestPolicy>(lane: &str) {
            for (name, rim) in [
                ("both at 1 mm", two_spikes()),
                ("one at 1 mm, one at 4 mm", two_spikes_with(4e-3)),
            ] {
                let in_band = Band::new(3e-4, 7e-4).unwrap();
                let Err(Some((lo, hi))) = read::<T>(&rim, COVER, in_band) else {
                    panic!(
                        "{lane}, {name}: a count in band: {:?}",
                        read::<T>(&rim, COVER, in_band)
                    );
                };
                assert!(
                    lo - 1e-9 < 5e-4 && 5e-4 < hi + 1e-9 && hi - lo < 1e-9,
                    "{lane}, {name}: half a millimetre, [{lo:e}, {hi:e}]"
                );
                let on_mark = Band::new(6e-4, 9e-4).unwrap();
                assert_eq!(
                    read::<T>(&rim, COVER, on_mark),
                    Err(None),
                    "{lane}, {name}: on the mark"
                );
            }
        }
        row::<f64>("f64");
        row::<Interval>("Interval");
    }

    /// **A loop with no half-turn corner has no tip.** The lamina's
    /// plain square face turns a whole turn at its four corners, which
    /// leaves a count of none: unread, never a tip wrapped. The caller
    /// asks only at a corner it has read as a half-turn by the same two
    /// runs at the same lever, so this is reached by a direct call
    /// alone.
    #[test]
    fn a_loop_with_no_half_turn_corner_is_unread() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        assert_eq!(read::<f64>(&spike(), PLAIN, band), Err(None));
        assert_eq!(read::<Interval>(&spike(), PLAIN, band), Err(None));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod declined_normal_rows {
    use super::super::{BooleanError, Operand};
    use geom_core::{Band, Tol};

    /// **A corner face the point door reads no normal on is told apart
    /// by why** ([`super::normal_at`], over
    /// [`BooleanError::of_declined_normal`]):
    /// - a spline sheet is the corner reading's limit,
    ///   `CurvedBooleanUnsupported` naming the operand, the face and its
    ///   kind;
    /// - a key that resolves to no face is the caller's defect, `what`.
    ///
    /// Red where a spline face reads as a classification invariant, as
    /// every declined normal did.
    #[test]
    fn a_spline_corner_face_is_a_limit_and_a_lost_one_the_callers_defect() {
        use crate::test_support_fixtures::{dome, domed_cube};
        let band = Band::linear(Tol::witness()).unwrap();
        let (body, top) = domed_cube();
        let p = dome().eval(0.25, 0.5);
        const WHAT: &str = "the row's corner face has no normal";
        for operand in [Operand::A, Operand::B] {
            let got = super::normal_at(((&body, operand), top, p), WHAT, band);
            assert!(
                matches!(
                    got,
                    Err(BooleanError::CurvedBooleanUnsupported { operand: o, face, kind: geom::SurfaceKind::Nurbs })
                        if o == operand && face == top
                ),
                "{operand:?}: the dome, the reading's limit: {got:?}"
            );
        }
        // Ten faces against the cube's six, so one key resolves to none.
        let octagon: Vec<(f64, f64)> = (0..8)
            .map(|k| {
                let t = f64::from(k) * core::f64::consts::FRAC_PI_4;
                (t.cos(), t.sin())
            })
            .collect();
        let prism =
            crate::test_support_fixtures::prism_z::<f64>(&octagon, 0.0, 1.0, Tol::witness());
        let stale = prism
            .body
            .faces()
            .map(|(f, _)| f)
            .find(|f| body.face(*f).is_none())
            .expect("the prism has a face key the cube does not resolve");
        let got = super::normal_at(((&body, Operand::A), stale, p), WHAT, band);
        assert!(
            matches!(got, Err(BooleanError::ClassificationInvariant { what }) if what == WHAT),
            "a key that resolves to no face, the caller's defect: {got:?}"
        );
    }
}

#[cfg(test)]
#[path = "ring_side_question_rows.rs"]
mod ring_side_question_rows;
