//! `vtxfacclassify` — the vertex-on-face classifier the book never
//! prints ("for space reasons", §15.6.1): the ch. 14 classifier with
//! the three deltas, DESIGNED here:
//!
//! 1. **datum := the pierced face's TANGENT plane at the pierce
//!    point**; classes are [`SideCode`]s with OUT/IN derived from the
//!    F3 chain (a chord's class is its signed elevation off that plane
//!    against the OUTWARD normal — `sectors::pierce_side`; 15.7's
//!    printed `IN = +1` is never consulted).
//!
//!    The datum is a DIRECTION, never an origin: `pierce_side`
//!    (`sectors.rs`) takes `(dir, reach, OutwardNormal, shape, lever,
//!    band)` and the germ direction takes a cross product. Both are
//!    first-order readings (charged for the face's curvature through
//!    `lever`), except that a conic tied with a plane face is read by
//!    its bend, one order down; and both generalize to a curved pierced
//!    face by substituting
//!    the per-point outward normal
//!    ([`crate::face_normal::face_outward_normal_at`]). On a plane that
//!    normal is the plane's own, so the planar lane's arithmetic is
//!    bit-identical. What does NOT generalize is Delta 2's carrier
//!    algebra, which needs an origin — it refuses typed on a curved
//!    pierced face rather than inventing one.
//! 2. **On-sectors reclassify per Eq. 15.3** (op-dependent), behind
//!    [`geom_brep::oriented_plane_eq`] — a coplanar sector must be
//!    *declaredly* coplanar with the pierced face or the op refuses.
//! 3. **The ring insertion** (the unprinted Euler sequence, designed):
//!    in the pierced body (and, for a pierce point inside a face of the
//!    piercing body's own, in that face too: [`faces_holding_pierce`]),
//!    `mev(Fan{anchor, anchor})` a **chord strut** from a deterministic
//!    boundary vertex of the face to the pierce point (a real,
//!    certified line edge, dangling — structurally legal mid-op), then
//!    `kemr(chord.he_plus, chord.he_minus)` kills the chord and leaves
//!    the pierce vertex as an **empty-loop ring** inside the face
//!    (KemrResult: he1's strictly-between side is empty ⇒ the ring is
//!    the lone new vertex — the dangling chord exists only between the
//!    two ops), then one `mev_null` **strut per piercing-side run**
//!    hangs the paired null edges as a tree from the ring vertex
//!    ([`crate::star::hang_ring`]). One ring serves every pierce of the
//!    face at one point ([`ring_groups`], [`mint_ring`]): its tree holds
//!    a strut per run of each, and the pass mints it once every pierce
//!    is read. Dangling
//!    ring null edges are the documented ch. 15 transient; joining
//!    consumes them in PR 5. Tier 1 holds after every op (pinned by the
//!    acceptance test).
//! 4. **The node** ([`mint_node`], called from [`super::node`]): a
//!    crossing of an equal cylinder pair's two section ellipses inside
//!    a face of each operand has no operand vertex, so one is minted:
//!    `A`'s face gets a lone ring vertex with a strut per run, and that
//!    vertex then pierces `B`'s face through the same [`RingPlan`] as
//!    any other, its struts paired with `B`'s across the operands. The
//!    runs and their sides are fixed by construction once the walls'
//!    senses are read ([`mint_node`] states the rule). An operand's own
//!    vertex at the node (a seam or a rim through it) is its site
//!    instead, read as a star against the other's material, the null
//!    edges landing in its fan; no germ at all is a point touch.
//!
//! **On-edges** (an edge through the pierce vertex lying IN the face's
//! plane): resolved by the flanking classes — `(In,·,In) → In`,
//! `(Out,·,Out) → Out`, mixed → `In`, the one fold rule
//! ([`super::sectors::fold_on_bound`]) the vertex-vertex attribution
//! shares. The split lane's F4 table agrees for a convex edge and
//! deliberately DIVERGES for a reflex one
//! (`BOB → ABOVE`): the split must mint copies to keep the two pieces'
//! fans representable, but a boolean tangential contact is a *legal 3′
//! touching* (edge-on-face, both flanking faces the same side) already
//! carried by the contact records — TOG Table II rows 5/9
//! (`(In,In)`/`(Out,Out)` ⇒ no intersection) confirm no crossing is
//! recorded. Mixed keeps the In side (both witnesses' choice for the
//! split analogue).
//!
//! **Read twice.** A piercing vertex that also pairs with a vertex of
//! the other solid — which then holds its own contact at the point — is
//! read by both passes ([`pierced_and_paired`]). It is read again
//! only where its pierce touches the face, so its orbit is unwritten;
//! a pierce that would cross refuses before it writes, and so does a
//! second pierce of a face no area record declares one wall with the
//! first. The pair's partner must lie on one side of the face,
//! meeting it along rays at most ([`partner_side`]). The vertex's edges
//! are then classed against one cone of the other solid at the point,
//! the face and its partners together ([`cone_classes`]); an edge it
//! cannot class refuses. A vertex in pairs alone is read through the
//! same cone, its partners' faces alone.
//!
//! **A declared wall.** Two faces of the other solid that an area record
//! of its declares one wall, each face holding the material on its own
//! side, are pierced at one point by a vertex crossing them: the vertex
//! is read once, each face's crossing minted at it ([`Wall`],
//! [`WallRead`]). [`cone_classes`]' gathered cone is not that reading:
//! it classes a vertex that touches what it gathers and writes nothing,
//! while a crossing of a wall mints a strut run against each face's ring.

use crate::boolean::reduce::VertexFaceRead;
use geom_brep::{OutwardNormal, SectionPick};
use geom_core::k_stats::{CandidateRead, SearchSite, mark_search, read_candidate};
use geom_core::ladder::{Answering, Differing, Evidence, Rung, climb_differing, climb_evidence};
use geom_core::{Band, Decide, Margin, Point3, Sign, Vec3};

use crate::contain::FaceContainment;
use crate::face_normal::face_plane;
use std::collections::{BTreeMap, BTreeSet};

use super::sectors::{BoolSector, Leaned, PierceLever, Unparted, build_sectors, pierce_side};
use super::tables::eq15_3_lump;
use super::{AlongFace, Coincide, DeclarationRead};
use super::{
    BoolNullEdgeRecord, BooleanError, BooleanOp, EdgeInBand, NullEdgePairRecord, Operand, PairSite,
    PierceRingRecord, ReductionContacts, SectorRead, SideCode, VfContact,
};
use crate::PlaneSide;
use crate::body::Body;
use crate::bound_side::Side;
use crate::corner_pass::{CornerStand, Entry as Place, sides_through};
use crate::entity::{EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::link::arc::{End, way_past};
use crate::live::{Proven, linked, proven};
use crate::null::NewVertexSide;
use crate::plane_side::EdgeSide;
use crate::star::{CutEnd, Star, StarFace, StarFault};
use crate::validate::decide;
use geom_brep::sector_shape::{CornerTurn, corner_turn};
use geom_core::Tol;
use geom_core::scalar_map::MapScalar as _;

geom_core::decisions! {
    /// How a vertex on the other solid's face is joined to it.
    pub enum VertexGlueRead {
        /// A cap's line has a direction.
        NodeCapLine,
        /// Two caps at a node are one plane.
        NodeCapsParallel,
        /// An edge leaves inside the corner.
        NodeEdgeSector,
        /// A cap's rim is convex at the node.
        NodeRimWedge,
        /// Two faces' planes meet in a line.
        GermLine,
        /// A piercing edge's sector's plane meets the pierced face's in a
        /// line.
        PierceGermLine,
        /// A curved face crosses at the pierce point.
        HeldPierceCurved,
        /// The pierced vertex is on a curved face of the piercing solid.
        HeldOnCurved,
        /// A corner whose two edges lie in the pierced face's plane lies in it.
        CornerStand,
        /// Which side of the plane an edge that lies in it at its own length is
        /// on at its corner's reach.
        CornerBearing,
        /// Which side of the plane a corner goes to past an edge lying in it.
        CornerSweep,
    }
}

geom_core::decisions! {
    /// Where a paired vertex's link lies to a pierced face, asked of its
    /// bounds together ([`partner_side`]).
    pub enum PartnerSideRead {
        /// The side it is on: Positive outside the face, Negative inside,
        /// Zero neither.
        Side,
        /// Whether it runs along the face: Negative nowhere, Zero at a
        /// bound, Positive so that its side is not read.
        Along,
        /// How it runs along where that is why its side is not read:
        /// Positive a curved face, Negative a face on the face, Zero a face
        /// of the touching vertex on it, or no such run.
        AlongHow,
    }
}

geom_core::decisions! {
    /// The pierce's reading that no site raises: undecided, it is refused
    /// as the kernel's fault, so the family has no question.
    pub enum VertexGlueUnraisedRead {
        /// The pierced face's normal is a direction.
        PierceApexPlane,
    }
}

/// Each reading asks one question: how the sectors at the point coincide,
/// whether a corner whose edges lie in the face's plane leaves it, whether the pierce's crossing stands past the face's bend, or whether
/// the vertex is on a face.
impl super::refusal_routes::OneQuestion for VertexGlueRead {
    fn question(self) -> super::BooleanDecision {
        match self {
            Self::NodeCapLine
            | Self::NodeCapsParallel
            | Self::NodeEdgeSector
            | Self::NodeRimWedge
            | Self::GermLine
            | Self::PierceGermLine => {
                super::BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot)
            }
            Self::CornerStand | Self::CornerBearing | Self::CornerSweep => {
                super::BooleanDecision::Coincidence(Coincide::CornerBound, DeclarationRead::Moot)
            }
            Self::HeldPierceCurved => super::BooleanDecision::PierceCurvature,
            Self::HeldOnCurved => {
                super::BooleanDecision::Coincidence(Coincide::VertexOnFace, DeclarationRead::Moot)
            }
        }
    }
}

/// **Each vertex that pierces a face and pairs with a vertex too**, with
/// its first pair, and **each vertex that pierces a declared wall**: the
/// two faces of an area record of the other operand's
/// ([`crate::contact::area_record`]), in pierce order ([`Walls`]).
///
/// Refuses [`BooleanError::VertexReadTwice`] before any pass writes
/// where a vertex pierces two faces no area record of the other operand
/// declares a wall, pierces a third, or pierces a wall and pairs with a
/// vertex too. A pierce hangs struts at its vertex only where it
/// crosses the face, so a vertex that pairs is read again only where its
/// pierce touches ([`read_vertex_on_face`] refuses before it writes,
/// and [`partner_side`] and [`cone_classes`] read the touch). A vertex in
/// several pairs and in no pierce is not returned, since the
/// vertex-vertex passes read every pair before the first writes.
pub(super) fn pierced_and_paired<T: Decide>(
    contacts: &ReductionContacts,
    claims: &super::node::Claims,
    records: [&super::OperandRecords; 2],
    bodies: [&Body<T>; 2],
) -> Result<(Rereads, Walls), BooleanError> {
    let mut rereads = BTreeMap::new();
    let mut walls = Walls::new();
    for operand in Operand::BOTH {
        let pierced = contacts
            .on(operand)
            .filter(|c| !claims.holds(operand, c.vertex));
        let theirs = operand.other().index();
        let declared = |x: FaceKey, y: FaceKey| {
            records[theirs].face_face().any(|(_, a, b)| {
                (a, b) == (x.min(y), x.max(y)) && crate::contact::area_record(bodies[theirs], x, y)
            })
        };
        let mut pierces = BTreeMap::new();
        for c in pierced {
            let Some(&face) = pierces.get(&c.vertex) else {
                pierces.insert(c.vertex, c.face);
                continue;
            };
            let twice = BooleanError::pierced_twice(operand, c.vertex, [face, c.face]);
            if !declared(face, c.face) {
                return Err(twice);
            }
            let wall = Wall {
                faces: [face, c.face],
            };
            if walls.insert((operand, c.vertex), wall).is_some() {
                return Err(twice);
            }
        }
        for c in contacts.vv() {
            let (own, other) = match operand {
                Operand::A => (c.a, c.b),
                Operand::B => (c.b, c.a),
            };
            if let Some(&face) = pierces.get(&own) {
                if walls.contains_key(&(operand, own)) {
                    return Err(BooleanError::VertexReadTwice {
                        operand,
                        vertex: own,
                        reads: [SectorRead::Pierce(face), SectorRead::Pair(other)],
                        in_band: None,
                    });
                }
                rereads
                    .entry((operand, own))
                    .or_insert(SectorRead::Pair(other));
            }
        }
    }
    Ok((rereads, walls))
}

/// **A declared wall a vertex pierces**: the two faces of an area record
/// of the pierced operand ([`crate::contact::area_record`]), which the
/// vertex pierces at one point, in pierce order. The record declares
/// them one two-sided wall, each face holding the material on its own
/// side, so the vertex is read once against both: the first face's run
/// mints as any pierce's, the second face reads the orbit as no pierce
/// wrote it and mints its runs on the other side ([`WallRead`]), and an
/// edge of the vertex is In where either face reads it In
/// ([`gathered`]). Where the two reads do not mirror each other it
/// refuses when the second face is read, before any pierce writes; where
/// the second face's runs would mint a strut, an invariant, it refuses
/// at that face's mint ([`mint_pierce`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Wall {
    /// The pierced faces, in pierce order.
    pub faces: [FaceKey; 2],
}

/// Each vertex that pierces a declared wall ([`Wall`]).
pub(super) type Walls = BTreeMap<(Operand, VertexKey), Wall>;

/// Each vertex that pierces a face and pairs too, with its first pair
/// ([`pierced_and_paired`]).
pub(super) type Rereads = BTreeMap<(Operand, VertexKey), SectorRead>;

/// **What a wall's first face read leaves its second** ([`WallRead`]):
/// the real halves each run moved, in run order, and the classes it read
/// for the vertex's edges.
#[derive(Clone, Debug, Default)]
pub(super) struct FirstFace {
    pub moved: Vec<Vec<HalfEdgeKey>>,
    pub classes: Vec<(HalfEdgeKey, SideCode)>,
}

/// **A wall's second face, read at its vertex** ([`Wall`]).
///
/// Every pierce is read before any is minted, so the second face reads
/// its sectors on the vertex's orbit as no pierce has written it, beside
/// what its first face read. Its In runs are the halves the first face's Out
/// runs moved, by the mirror the record declares (each face holds the
/// material on its own side); they mint at the first face's copy, so the
/// vertex's two sides each take one face's crossing and the copy between
/// them holds neither.
#[derive(Clone, Copy)]
pub(super) struct WallRead<'a> {
    /// The wall.
    pub wall: Wall,
    /// The wall's first face's read.
    pub first: &'a FirstFace,
}

/// **The classes a wall vertex's edges take**: In where either face
/// reads them In, each face holding the material on its own side; the
/// second face's otherwise.
pub(super) fn gathered(
    first: &[(HalfEdgeKey, SideCode)],
    second: &[(HalfEdgeKey, SideCode)],
) -> Vec<(HalfEdgeKey, SideCode)> {
    second
        .iter()
        .map(|&(he, class)| {
            let in_first = first.iter().any(|&(h, c)| h == he && c == SideCode::In);
            (he, if in_first { SideCode::In } else { class })
        })
        .collect()
}

/// **A wall's second face mints where its read stands** ([`WallRead`]):
/// each half the first face's runs moved now leaves one copy of
/// `vertex`, and every other half of `vertex`'s orbit as the read walked
/// it on the body still leaves `vertex` itself, in the operand as it
/// stands.
#[cfg(debug_assertions)]
fn debug_assert_unwritten<T: geom_core::Real>(
    live: &Body<T>,
    vertex: VertexKey,
    second: &SecondFace,
) {
    let start = |he: HalfEdgeKey| live.get_half_edge(he).map(|h| h.start);
    let moved: BTreeSet<HalfEdgeKey> = second.first_moved.iter().flatten().copied().collect();
    let copies: BTreeSet<_> = moved.iter().map(|&he| start(he)).collect();
    debug_assert!(
        moved.is_empty() || (copies.len() == 1 && !copies.contains(&Some(vertex))),
        "a wall's first face moved its runs to one copy of {vertex:?}: {copies:?}"
    );
    debug_assert!(
        !second.orbit.is_empty(),
        "{vertex:?}'s orbit was walked when its wall's second face read it"
    );
    for &he in second.orbit.iter().filter(|he| !moved.contains(he)) {
        debug_assert_eq!(
            start(he),
            Some(vertex),
            "a half of {vertex:?}'s orbit left it before its wall's second face minted"
        );
    }
}

/// The pierced face's oriented datum at a pierce point: its outward
/// normal, its shape, and the lever its side verdicts charge
/// ([`super::sectors::pierce_side`]).
#[derive(Clone, Copy, Debug)]
pub(in crate::boolean) struct PierceDatum<T: geom_core::Real> {
    pub normal: OutwardNormal<T>,
    pub bend: super::sectors::FaceBend<T>,
    pub lever: PierceLever<T>,
}

/// The datum is the value channel's, its normal read at a place
/// ([`crate::face_normal::spline_outward_normal_at`]), so every reading
/// of it decides there: a bound handed at the build's scalar is read on
/// its value, and what comes back is a selection.
impl<V: Decide> PierceDatum<V> {
    /// **A bound's side of the face** on the reading `rd`: the run band
    /// alone, or over the distance between two vertices, where the side is
    /// handed to a cone ([`crate::link::Cone::given_reading`]) or read of a
    /// partner off the touch ([`partner_side`]); its lever the face's within
    /// the bound's own reach ([`super::sectors::pierce_side`]).
    pub(super) fn side<T: geom_core::Real<Value = V>>(
        self,
        dir: Vec3<T>,
        reach: super::sectors::BoundSupport<T>,
        rd: crate::link::metric::Reading<V>,
    ) -> Result<SideCode, BooleanError> {
        let (dir, reach) = (dir.map(geom_core::Real::without_tangent), reach.projected());
        let lever = self.lever.within(reach.lever().length());
        super::sectors::pierce_side(dir, reach, self.normal, self.bend, lever, rd)
            .map(|(code, _)| code)
    }

    /// [`Self::side`] as a cone is handed it on the reading `rd`
    /// ([`super::sectors::given_side`]): a held face at an edge-edge
    /// site, over the distance its line cone gives it
    /// ([`crate::link::Cone::given_reading`]), a bound unparted from it on
    /// it. Such a face holds the line, so it is a plane
    /// (`recl::HeldFace::holds`), and no charge of it is at a bound: handed
    /// nothing where one escalated, the cone would read the side uncharged.
    pub(super) fn given<T: geom_core::Real<Value = V>>(
        self,
        dir: Vec3<T>,
        reach: super::sectors::BoundSupport<T>,
        rd: crate::link::metric::Reading<V>,
    ) -> Option<Sign> {
        self.given_as(dir, reach, rd, Unparted::OnTheFace)
    }

    /// **The touched face's side, as [`cone_classes`] hands it**: on the
    /// band alone, as the pierce reads it — the face's plane and the edge
    /// both stand at the vertex's own point, which no partner's offset
    /// moves, so this reading has no slack. A bound
    /// unparted from it is handed nothing: it tied at first order on the
    /// band, so the cone's own reading of its point is that Zero and holds
    /// it on the face, as the pierce does.
    pub(super) fn touched_side<T: geom_core::Real<Value = V>>(
        self,
        dir: Vec3<T>,
        reach: super::sectors::BoundSupport<T>,
        band: Band,
    ) -> Option<Sign> {
        self.given_as(
            dir,
            reach,
            crate::link::metric::Reading::plain(band),
            Unparted::Nothing,
        )
    }

    /// [`super::sectors::given_side`] against this face.
    fn given_as<T: geom_core::Real<Value = V>>(
        self,
        dir: Vec3<T>,
        reach: super::sectors::BoundSupport<T>,
        rd: crate::link::metric::Reading<V>,
        unparted: Unparted,
    ) -> Option<Sign> {
        let (dir, reach) = (dir.map(geom_core::Real::without_tangent), reach.projected());
        let lever = self.lever.within(reach.lever().length());
        super::sectors::given_side(
            dir,
            reach,
            crate::bound_side::FaceDatum::of_face(self.normal, self.bend, lever),
            rd,
            unparted,
        )
    }

    /// Whether the face holds a line along `dir`, read off its bound
    /// ([`Self::side`]): a decided zero holds it, a definite side does
    /// not, and a reading within the band refuses typed.
    pub(super) fn holds_line<T: geom_core::Real<Value = V>>(
        self,
        dir: Vec3<T>,
        reach: super::sectors::BoundSupport<T>,
        band: Band,
    ) -> Result<bool, BooleanError> {
        Ok(self.side(dir, reach, crate::link::metric::Reading::plain(band))? == SideCode::On)
    }

    /// The refusal of a bound lying on the face where its side is
    /// second order: on a curved face, a bound in the tangent plane
    /// leaves it by the two carriers' relative curvature.
    pub(super) fn curved_along(self, on: bool) -> Option<AlongFace> {
        (on && self.bend.shape() == super::sectors::FaceShape::Curved).then_some(AlongFace::Curved)
    }
}

/// What [`partner_side`] read of a partner beside a touch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PartnerRead {
    /// Its link lies on one side of the face, `along` it where a bound
    /// reads on a planar face.
    Side { along: bool },
    /// Its bounds read both sides of the face.
    Across,
    /// Its link runs along the face where the side is not read.
    Along(AlongFace),
}

/// [`PartnerRead`], with the side its bounds read: on the record, so that
/// a link that changes sides is a turn, and in no caller's hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PartnerSaid {
    read: PartnerRead,
    /// Positive outside the face, Negative inside, Zero neither.
    side: Sign,
}

/// Every answer states all three names, so any change is a turn.
impl geom_core::k_stats::Answer for PartnerSaid {
    fn says(self) -> geom_core::k_stats::Says {
        let (along, how) = match self.read {
            PartnerRead::Side { along: false } | PartnerRead::Across => {
                (Sign::Negative, Sign::Zero)
            }
            PartnerRead::Side { along: true } => (Sign::Zero, Sign::Zero),
            PartnerRead::Along(how) => (
                Sign::Positive,
                match how {
                    AlongFace::Curved => Sign::Positive,
                    AlongFace::FaceOnFace => Sign::Negative,
                    AlongFace::Flush => Sign::Zero,
                    AlongFace::FacesInOnePlane => {
                        unreachable!("two faces in one plane are the caller's reading")
                    }
                },
            ),
        };
        geom_core::k_stats::Says {
            sign: self.side,
            beside: [
                Some((PartnerSideRead::Along.erased(), along)),
                Some((PartnerSideRead::AlongHow.erased(), how)),
            ],
        }
    }
}

/// **The side of a pierced face a paired vertex's link lies on**, where
/// the piercing vertex only touches the face, read by the reading the
/// touch itself was decided by: the side every bound of `partner`'s
/// sectors reads, or reads on a planar face, where every sector has a
/// bound off it.
///
/// Each sector is a wedge under a half-turn, so the link lies in that
/// closed half-space and meets the face's plane only along the rays
/// read on it, on its cone's boundary; [`cone_classes`] reads it in one
/// cone with the face.
///
/// Each bound departs from the partner's own point, `partner.at`, which
/// stands off the touch point `own_at` by up to the pair's tie, so each
/// is read over that offset ([`crate::link::metric::Reading::apart`]): a
/// side the band decides but the offset could move is the slack's tie,
/// read to the order that clears it ([`crate::bound_side::read`]).
///
/// The verdict is the bounds' whatever their order: two bounds decided
/// on opposite sides read [`PartnerRead::Across`], past any bound in
/// band; else a bound in band escalates (the one [`Evidence`] ranks,
/// the first in orbit order among its rank); else a bound on a curved
/// face, a sector on the face at both bounds, or a bound on it beside a
/// touch `flush` with the face, read [`PartnerRead::Along`], in that
/// order.
///
/// Not every bound is read before a verdict: `Across` stops the climb, so
/// a later bound that would refuse the whole read (an abort) goes
/// unreported. That is the ladder's rule (an answer is an answer), and it
/// gives up the earlier property that every bound's refusal was seen.
pub(super) fn partner_side<T: Decide>(
    partner: &Partner<T>,
    own_at: Point3<T>,
    datum: PierceDatum<T::Value>,
    flush: bool,
    band: Band,
) -> Result<PartnerRead, BooleanError> {
    geom_core::k_stats::asked_bare(PartnerSideRead::Side, || {
        read_partner_side(partner, own_at, datum, flush, band)
    })
    .map(|said| said.read)
}

/// [`partner_side`]'s reading.
fn read_partner_side<T: Decide>(
    partner: &Partner<T>,
    own_at: Point3<T>,
    datum: PierceDatum<T::Value>,
    flush: bool,
    band: Band,
) -> Result<PartnerSaid, BooleanError> {
    let across = PartnerSaid {
        read: PartnerRead::Across,
        side: Sign::Zero,
    };
    let rd = crate::link::metric::Reading::apart(band, (partner.at - own_at).norm());
    // Two decided bounds on opposite sides answer `Across`, a theorem
    // whatever the other bounds read, so they answer past a bound kept
    // in band (`climb_differing`). Only an agreement of every bound reads
    // on. `On` differs from neither side. The codes are each sector's
    // start and end in turn.
    let bounds = partner
        .sectors
        .iter()
        .flat_map(|s| [(s.start, s.start_reach), (s.end, s.end_reach)]);
    let read = |(dir, reach)| match datum.side(dir, reach, rd.projected()) {
        Ok(code) => Rung::Answers(Ok(code)),
        Err(e) => Rung::refused(e, BooleanError::refusal, Err),
    };
    let differ = |a: &Result<SideCode, _>, b: &Result<SideCode, _>| {
        matches!(
            (a, b),
            (Ok(SideCode::In), Ok(SideCode::Out)) | (Ok(SideCode::Out), Ok(SideCode::In))
        )
    };
    // any-climb: pin — a_partners_side_of_a_face_is_read_off_its_bounds
    let codes: Vec<SideCode> = match climb_differing(bounds, read, differ) {
        Differing::Differ(_) => return Ok(across),
        Differing::Undecided(e) => return Err(e),
        // An abort's answer is its refusal (`Rung::refused`'s `Err`),
        // read through the one `Result` channel the agreement's are.
        Differing::Aborted(read) => vec![read],
        Differing::Agreed(codes) => codes,
    }
    .into_iter()
    .collect::<Result<_, _>>()?;
    let side = codes.iter().copied().find(|&c| c != SideCode::On);
    let along = codes.contains(&SideCode::On);
    let refused = datum.curved_along(along).or_else(|| {
        if codes
            .chunks_exact(2)
            .any(|b| b.iter().all(|&c| c == SideCode::On))
        {
            Some(AlongFace::FaceOnFace)
        } else {
            (along && flush).then_some(AlongFace::Flush)
        }
    });
    let read = match (refused, side) {
        (Some(how), _) => PartnerRead::Along(how),
        (None, Some(_)) => PartnerRead::Side { along },
        (None, None) => return Ok(across),
    };
    let side = match side {
        Some(SideCode::Out) => Sign::Positive,
        Some(SideCode::In) => Sign::Negative,
        Some(SideCode::On) | None => Sign::Zero,
    };
    Ok(PartnerSaid { read, side })
}

/// **One partner of a vertex**: the other operand's vertex at its point,
/// where that vertex stands, and its sectors.
#[derive(Debug, Clone)]
pub(in crate::boolean) struct Partner<T: geom_core::Real> {
    pub vertex: VertexKey,
    pub at: Point3<T>,
    pub sectors: Vec<BoolSector<T>>,
}

/// The face a vertex touches, as [`cone_classes`] reads it: the face, its
/// outward normal at the point, and each edge with the datum its pierce
/// read its side against ([`VtxFacOut::read_against`]).
pub(in crate::boolean) type Touched<'a, T> = (
    FaceKey,
    OutwardNormal<<T as geom_core::Real>::Value>,
    &'a [(HalfEdgeKey, PierceDatum<<T as geom_core::Real>::Value>)],
);

/// **The classes of a vertex's edges against the other solid, read
/// through one cone of it at the vertex's point `p`**
/// ([`crate::link::Cone::gathered`]): every partner's faces, each at its
/// corner about where the partner stands ([`super::sectors::fans`]),
/// and the face the vertex touches, where it touches one — `touched`,
/// that face's outward normal at the point and the datum each edge was
/// read against by the pierce.
///
/// Each edge of `edges` is read as its bound's direction over its reach
/// from the vertex at both bounds ([`crate::link::Dir::of_bound`]): in
/// the material `In`, outside it
/// `Out`, on one face or along the material's boundary `On`. The edge's
/// side of every face of the cone is the edge's bound's, read through
/// the one bound-side reading ([`super::sectors::given_side`]) and handed
/// to the cone ([`crate::link::Cone::reads_given`]), which reads crossing
/// parity over it: a partner's face over the distance between the vertex
/// and that partner ([`crate::link::Cone::given_reading`]), as the cone
/// reads it; the touched face on the band alone, as the pierce reads it.
/// Where some edge reads in band, no edge is classed: the inner `Err`
/// names the first such edge and why the cone read nothing of it
/// ([`EdgeInBand`]). Refuses as an invariant where an
/// edge of `edges` is no edge of the vertex's own sectors (`own`), or a
/// touched face carries no datum for one.
pub(in crate::boolean) fn cone_classes<T: Decide>(
    p: Point3<T>,
    own: &[BoolSector<T>],
    edges: &[HalfEdgeKey],
    (partner_operand, partners): (Operand, &[Partner<T>]),
    touched: Option<Touched<'_, T>>,
    band: Band,
) -> Result<Result<Vec<(HalfEdgeKey, SideCode)>, EdgeInBand>, BooleanError> {
    let invariant = |what| BooleanError::ClassificationInvariant { what };
    let bounds = edges
        .iter()
        .map(|&he| {
            own.iter()
                .find(|s| s.he == he && s.end_edge())
                .map(|s| (he, s.end, s.end_reach))
                .ok_or(invariant("a vertex's edge is no edge of its own sectors"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    // A partner at a cone's apex is a fan of rulings, which a gathered
    // cone of tangent sectors does not hold: where the partner is one
    // cone face's whole turn, its material is the nappe's inside or
    // outside, read in closed form ([`super::fan::nappe_classes`]).
    if partners
        .iter()
        .any(|partner| partner.sectors.iter().any(|s| s.apex().is_some()))
    {
        let points: Vec<_> = bounds
            .iter()
            .map(|&(he, dir, reach)| (he, reach.point(p, dir)))
            .collect();
        return super::fan::nappe_classes(&points, (partner_operand, partners), touched, band)
            .map(Ok);
    }
    // A bound with no extent refuses by name. An apex ruling bounds only
    // an apex's sectors, and a partner holding one was read in closed
    // form above, so today only a cut whose far side the walk could not
    // bound reaches here.
    let corners: Vec<_> = partners
        .iter()
        .map(|partner| super::sectors::fans(&partner.sectors, partner.at))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|why| invariant(why.what()))?
        .into_iter()
        .flatten()
        .collect();
    // Each partner corner's first sector, in the cone's order.
    let heads: Vec<&BoolSector<T>> = partners
        .iter()
        .flat_map(|partner| super::sectors::fan_sectors(&partner.sectors))
        .collect();
    // Each sector's face, in the cone's order: the corners', then the
    // touched face's disc.
    let faces: Vec<FaceKey> = heads
        .iter()
        .map(|s| s.face)
        .chain(touched.map(|(face, _, _)| face))
        .collect();
    // The cone is read on the value channel, where the touched face's
    // normal is: what it returns is a class.
    let v = geom_core::Real::without_tangent;
    let cone = crate::link::Cone::gathered(
        p.map(v),
        corners
            .into_iter()
            .map(|x| geom_core::scalar_map::MapScalar::projected(&x)),
        touched.map(|(_, normal, _)| normal.vec()),
    )
    .map_err(|_| invariant("a vertex's partners and touched face hold no face at its point"))?;
    let disc = cone.inside(0);
    let mut rows = Vec::with_capacity(bounds.len());
    for (he, dir, reach) in bounds {
        let mut given = Vec::with_capacity(faces.len());
        let (dir, reach) = (dir.map(v), reach.projected());
        for (k, s) in heads.iter().enumerate() {
            let datum = s.datum().projected();
            let rd = cone.given_reading(k, band);
            let side = super::sectors::given_side(dir, reach, datum, rd, Unparted::Nothing);
            given.extend(side.map(|side| (k, side)));
        }
        if let (Some(disc), Some((_, _, against))) = (disc, touched) {
            let &(_, datum) = against
                .iter()
                .find(|&&(h, _)| h == he)
                .ok_or(invariant("a touched face carries no datum for an edge"))?;
            let side = datum.touched_side(dir, reach, band);
            given.extend(side.map(|side| (disc, side)));
        }
        // `bounds` holds end edges alone (`BoolSector::end_edge`), each of
        // which has a reach; a bound with none refuses by name.
        let q = crate::link::Dir::of_bound(dir, reach).map_err(|why| invariant(why.what()))?;
        let class = match cone.reads_tied(q, &given, band) {
            Ok(crate::link::Material::In) => SideCode::In,
            Ok(crate::link::Material::Out) => SideCode::Out,
            Ok(crate::link::Material::On(_) | crate::link::Material::Boundary) => SideCode::On,
            Err(unread) => {
                return Ok(Err(EdgeInBand {
                    edge: he,
                    face: unread
                        .sector()
                        .map(|k| {
                            faces
                                .get(k)
                                .copied()
                                .ok_or(invariant("a cone sector has no face"))
                        })
                        .transpose()?,
                    predicate: unread.predicate(),
                }));
            }
        };
        rows.push((he, class));
    }
    Ok(Ok(rows))
}

/// Output of one vertex-on-face classification.
#[derive(Debug)]
pub(super) struct VtxFacOut<T: geom_core::Real> {
    /// Minted null edges (piercing-side runs + pierced-side ring struts).
    pub edges: Vec<BoolNullEdgeRecord<T>>,
    /// The pierce's half of its ring, if it crosses the face
    /// ([`mint_ring`] mints it with the face's other pierces there).
    pub ring: Option<RingPlan<T>>,
    /// `(A face, B face)` for each coincident sector whose lump keeps
    /// one copy of the region (`BooleanReduction::covered`).
    pub covered: Vec<(crate::entity::FaceKey, crate::entity::FaceKey)>,
    /// What the covered sectors owe the dropped copy
    /// ([`super::fate`]).
    pub fates: super::fate::Fates<T>,
    /// Each edge at the piercing vertex, by the half-edge leaving it,
    /// with its side of the pierced face as first read, before any
    /// lump (`BooleanReduction::edge_classes`).
    pub classes: Vec<(HalfEdgeKey, SideCode)>,
    /// Each edge of `classes`, by the half-edge leaving the vertex, with
    /// the datum its side was read against: the pierced face's, or the
    /// wall's through the bisector plane the pierce was found on.
    pub read_against: Vec<(HalfEdgeKey, PierceDatum<T::Value>)>,
    /// The pierced face's datum.
    pub datum: PierceDatum<T::Value>,
    /// Whether a sector reads on the face at both bounds: lies in its
    /// plane, the lump's candidate.
    pub flush: bool,
    /// The real halves each run moved to its copy, in run order (a
    /// wall's second face reads its own against them, [`WallRead`]).
    pub moved: Vec<Vec<HalfEdgeKey>>,
}

/// One entry of the piercing vertex's cycle against the pierced face: an edge,
/// or an arc of a corner on a side that neither edge beside it is on, which
/// holds no direction ([`crate::corner_pass`]).
#[derive(Clone, Copy, Debug)]
struct Entry {
    /// The edge, or the one before the arc.
    he: HalfEdgeKey,
    at: Place,
    class: SideCode,
    /// What tied the bound's first-order reading with the face, where it
    /// tied ([`super::sectors::pierce_side`]).
    tie: Option<EntryTie>,
    /// The class is not this bound's first-order reading: Delta 2's
    /// lump, or, for a bound two tangent sectors share, their
    /// second-order reading of it.
    lumped: bool,
}

/// **What tied a bound with the pierced face** ([`Entry::tie`]).
#[derive(Clone, Copy, Debug)]
enum EntryTie {
    /// Its first-order tie.
    Tie(super::sectors::OnReading),
    /// A conic bound whose bend read no side: the bend's escalation.
    Bend(super::AskedReading),
    /// The glue's record that the bound lies in the pierced face's
    /// surface, with nothing measured.
    Recorded,
}

impl EntryTie {
    /// The tie, where it is the first order's own
    /// ([`crate::bound_side::TiedBy::at_first_order`]): the bound lies in
    /// the face's tangent plane at first order. A tie the charge made
    /// read its first order off the plane, and is no tie here.
    fn at_first_order(self) -> Option<Self> {
        match self {
            Self::Tie(on) if !on.by.at_first_order() => None,
            Self::Tie(_) | Self::Bend(_) | Self::Recorded => Some(self),
        }
    }
}

/// **A sector both of whose bounds tie at first order**, which Delta 2
/// lumps: the two ties, `None` where either bound was read off the
/// pierced face's tangent plane at first order (a tie the charge made
/// included, [`EntryTie::at_first_order`]).
fn flat_ties(start: Option<EntryTie>, end: Option<EntryTie>) -> Option<[EntryTie; 2]> {
    let first = |tie: Option<EntryTie>| tie.and_then(EntryTie::at_first_order);
    first(start).zip(first(end)).map(|(a, b)| [a, b])
}

/// How an edge entry stands to the pierced face, for what the corners beside it
/// pass ([`crate::corner_pass`]): held in its tangent plane where it ties
/// there at first order, on the side that it bends or was lumped to.
fn edge_side(e: Entry) -> EdgeSide {
    match (e.tie.and_then(EntryTie::at_first_order), e.class) {
        (None, SideCode::Out) => EdgeSide::Off(Side::Above),
        (None, SideCode::In) => EdgeSide::Off(Side::Below),
        (Some(_), _) | (None, SideCode::On) => EdgeSide::Held(side_of_code(e.class)),
    }
}

/// A side code as a side of the pierced face's plane, its outward normal up.
const fn side_of_code(code: SideCode) -> PlaneSide {
    match code {
        SideCode::Out => PlaneSide::Above,
        SideCode::On => PlaneSide::On,
        SideCode::In => PlaneSide::Below,
    }
}

/// [`side_of_code`] back.
const fn code_of_side(side: PlaneSide) -> SideCode {
    match side {
        PlaneSide::Above => SideCode::Out,
        PlaneSide::On => SideCode::On,
        PlaneSide::Below => SideCode::In,
    }
}

/// **A corner of the piercing vertex, whole, against the plane it is read by**:
/// the pierced face's tangent plane, or the bisector plane that the sweep found
/// the pierce on. What is asked of it is asked at its own arm, the nearer of its
/// two edges' reaches.
struct CornerAt<'a, T: geom_core::Real> {
    body: &'a Body<T>,
    piercing: Operand,
    star: &'a Star<T>,
    k: usize,
    sector: &'a BoolSector<T>,
    /// What ties its own edge and the next with the plane.
    ties: [Option<EntryTie>; 2],
    /// The plane's normal, out of the pierced face's material.
    normal: Vec3<T::Value>,
    pierced: (Operand, crate::entity::FaceKey, geom::SurfaceKind),
    tips: &'a crate::sector_shape::SlitTips,
    band: Band,
}

impl<T: Decide + crate::props::AtRestPolicy> CornerAt<'_, T> {
    /// The ties of the corner's two edges where it lies in the plane: both are
    /// tied at first order, and its face is `answered` by the glue's record or
    /// reads along the plane at the corner's arm.
    fn lies_flat(&self, answered: bool) -> Result<Option<[EntryTie; 2]>, BooleanError> {
        let Some(ties) = flat_ties(self.ties[0], self.ties[1]) else {
            return Ok(None);
        };
        let StarFace::Tangent(face) = self.sector.at_vertex else {
            return Ok(None);
        };
        if answered {
            return Ok(Some(ties));
        }
        let sine = face.projected().vec().cross(self.normal).norm();
        let apart = decide(
            VertexGlueRead::CornerStand,
            Margin::levered(sine, self.sector.arm.projected()),
            self.band,
        )?;
        Ok((apart == Sign::Zero).then_some(ties))
    }

    /// How far the corner turns.
    fn turn(&self) -> Result<CornerTurn, BooleanError> {
        let (star, k) = (self.star, self.k);
        let corner = &star.sectors[k];
        let StarFace::Tangent(normal) = corner.at else {
            unreachable!("a corner at a cone's apex is read by its rulings")
        };
        let dirs = (star.bounds[k].dir, star.start(k).dir);
        let bounds = (self.tips).bounds(star.vertex, corner.face, star.bounds.len() == 1);
        corner_turn(dirs, corner.arm, normal, bounds, self.band).map_err(|fault| {
            let fault = StarFault::Shape(corner.face, fault);
            super::sectors::star_fault(fault, self.piercing, star.vertex, self.band)
        })
    }

    /// The direction a quarter turn in from the next edge, inside every corner
    /// of half a turn or more.
    fn quarter_in(&self) -> Vec3<T> {
        self.sector.tangent().vec().cross(self.sector.start)
    }

    /// The direction midway round a corner of half a turn or more, as far from
    /// both edges as the corner allows. A quarter turn in would not do beside
    /// the edges: in a corner of three quarters it is the other edge produced.
    ///
    /// Turned a quarter in, the two edges sum to it, except where the corner is
    /// the whole turn and they cancel. Reversed, they sum to it, except where it
    /// is half a turn. Both together are never short.
    fn middle(&self) -> Vec3<T> {
        let (from, to) = (self.sector.start, self.sector.end);
        let quarters = self.sector.tangent().vec().cross(from - to);
        (quarters - (from + to)).normalize()
    }

    /// **What the corner passes between its two edges**, which stand as `edges`,
    /// where it does not lie in the plane. `at_apex` is what a cone's rulings are
    /// read against: the pierced face's normal where it is analytic, and its
    /// datum.
    fn passes(
        &self,
        edges: [EdgeSide; 2],
        at_apex: (Option<OutwardNormal<T>>, PierceDatum<T::Value>),
    ) -> Result<Vec<PlaneSide>, BooleanError> {
        let StarFace::Tangent(face) = self.sector.at_vertex else {
            return self.passes_by_rulings(edges, at_apex);
        };
        let face = face.projected().vec();
        let arm = self.sector.arm.projected();
        let v = geom_core::Real::without_tangent;
        let edge = |end| match end {
            End::Out => self.sector.start.map(v),
            End::Back => self.sector.end.map(v),
        };
        let off = |direction: Vec3<T::Value>| Margin::levered(direction.dot(self.normal), arm);
        let sweep = |end| {
            way_past(face, edge(end), |on| {
                let name = VertexGlueRead::CornerSweep;
                let read = crate::validate::decide_reported(name, off(on), self.band)?;
                read.sign.nonzero().ok_or_else(|| {
                    let tied = self.ties.map(|tie| tie.and_then(EntryTie::at_first_order));
                    // The face reads along the plane past an edge lying in it:
                    // the corner is in the plane, and nothing glued it there.
                    match tied {
                        [Some(a), b] | [b, Some(a)] => self.unglued([a, b.unwrap_or(a)]),
                        [None, None] => geom_core::k_stats::gate_rejection(
                            name,
                            read,
                            self.band,
                            geom_core::SizedPass::NonZero,
                        )
                        .into(),
                    }
                })
            })
        };
        // A curved wall is its tangent plane to first order alone. Where that
        // is not told from the plane at an edge held in it, no reading here says
        // which side the wall leaves to, however far the corner turns.
        if self.star.sectors[self.k].carrier != crate::sector_face::SectorCarrier::Plane {
            for (edge, end) in edges.into_iter().zip([End::Back, End::Out]) {
                if matches!(edge, EdgeSide::Held(_)) {
                    sweep(end)?;
                }
            }
        }
        sides_through(
            edges,
            || Ok(CornerStand::Across),
            |end| {
                decide(VertexGlueRead::CornerBearing, off(edge(end)), self.band)
                    .map_err(BooleanError::from)
            },
            sweep,
            || self.turn(),
        )
    }

    /// [`Self::passes`] of a cone face at its apex: the sides of the plane's
    /// extremal rulings inside the corner. One that lies in the plane is a line
    /// along which the plane grazes the cone, inside the face. The two touch
    /// along it, and nothing declared that, so it refuses: left out, the vertex
    /// would read as a touch at a point.
    fn passes_by_rulings(
        &self,
        edges: [EdgeSide; 2],
        (normal, datum): (Option<OutwardNormal<T>>, PierceDatum<T::Value>),
    ) -> Result<Vec<PlaneSide>, BooleanError> {
        let normal = normal.ok_or(BooleanError::ClassificationInvariant {
            what: "a pierced face at a cone's apex has no analytic normal",
        })?;
        let (star, corner) = (self.star, (self.k, edges));
        let rulings =
            crate::corner_pass::extremal_rulings(star, corner, normal.vec(), self.tips, self.band)
                .map_err(|fault| {
                    let fault = StarFault::Shape(self.sector.face, fault);
                    super::sectors::star_fault(fault, self.piercing, star.vertex, self.band)
                })?;
        let along = crate::bound_side::BoundSupport::Extent(self.sector.arm).projected();
        let mut sides = Vec::with_capacity(rulings.len());
        for ruling in rulings {
            let (code, on) = pierce_side(
                ruling.map(geom_core::Real::without_tangent),
                along,
                datum.normal,
                datum.bend,
                datum.lever.within(along.lever().length()),
                crate::link::metric::Reading::plain(self.band),
            )?;
            super::sectors::charge_tie(on.as_ref().map(|on| (&on.by, on.decided)), self.band)?;
            if code == SideCode::On || on.is_some() {
                let face = self.sector.face;
                return Err(BooleanError::CurvedBooleanUnsupported {
                    operand: self.piercing,
                    face,
                    kind: self.body.proven_face(face).expect_described().kind(),
                });
            }
            sides.push(side_of_code(code));
        }
        sides.dedup();
        Ok(sides)
    }

    /// The refusal of the corner lying in the plane on `ties`, unglued.
    fn unglued(&self, ties: [EntryTie; 2]) -> BooleanError {
        let corner = (self.body, self.piercing, self.sector);
        unglued_flat_sector(corner, self.pierced, ties, self.band)
    }
}

/// What [`read_vertex_on_face`] read of one pierce, writing nothing,
/// for [`mint_pierce`] to write.
pub(super) struct PierceRead<T: geom_core::Real> {
    /// The classification, with no null edge and no ring yet.
    out: VtxFacOut<T>,
    contact: VfContact,
    piercing: Operand,
    point: geom_core::Point3<T>,
    normal: Vec3<T::Value>,
    /// For a wall's second face, what its mint stands on ([`WallRead`]).
    wall_first: Option<SecondFace>,
    /// The bounds the runs' sites were read off.
    entries: Vec<Entry>,
    runs: Vec<ReadRun<T>>,
}

impl<T: geom_core::Real> PierceRead<T> {
    /// The pierce read.
    pub(super) const fn contact(&self) -> VfContact {
        self.contact
    }

    /// What this pierce, a wall's first face, leaves its second face to
    /// read against ([`WallRead`]).
    pub(super) fn first_face(&self) -> FirstFace {
        FirstFace {
            moved: self.out.moved.clone(),
            classes: self.out.classes.clone(),
        }
    }
}

/// **What a wall's second face's mint stands on** ([`WallRead`]): the
/// halves its first face's runs moved, at whose copy its In runs mint,
/// and, for the debug check of that copy, its vertex's orbit as the read
/// walked it on the body, before any pierce wrote it.
struct SecondFace {
    first_moved: Vec<Vec<HalfEdgeKey>>,
    #[cfg(debug_assertions)]
    orbit: Vec<HalfEdgeKey>,
}

/// One Out run of a [`PierceRead`]: its arc of the bounds, and its germs
/// as the ring orders them.
struct ReadRun<T: geom_core::Real> {
    run: crate::star::Run,
    /// Where the facing was checked, before any run's mint: a strut's
    /// corner with the edge arriving at it, and the site's tip. `None`
    /// for a wall's second face, whose site is read at its mint.
    facing_at: Option<(
        Option<(HalfEdgeKey, crate::entity::EdgeKey)>,
        crate::star::TipSide,
    )>,
    germs: (Germ<T>, Germ<T>),
    order: [OrderedGerm<T>; 2],
    bends: [Option<GermBend<T::Value>>; 2],
}

/// Classifies `contact.vertex` (in the piercing body) against
/// `contact.face` (in the pierced body), writing nothing: the piercing
/// side's insertion (module docs) as [`mint_pierce`] writes it. Every
/// refusal a reading of the pierce can meet is here, so a pass reads
/// each pierce before it mints any; what is left to [`mint_pierce`] is
/// the Euler operator's own refusal. Where the vertex is read again
/// (`reread`, from [`pierced_and_paired`]) and crosses the face, refuses
/// [`BooleanError::VertexReadTwice`].
#[allow(clippy::too_many_arguments)]
pub(super) fn read_vertex_on_face<T: Decide + crate::props::AtRestPolicy>(
    piercing_body: &Body<T>,
    pierced_body: &Body<T>,
    piercing: Operand,
    contact: VfContact,
    op: BooleanOp,
    declared: &super::GluedPairs<T>,
    contacts: &super::ReductionContacts,
    reread: Option<SectorRead>,
    bisector_plane: Option<usize>,
    chart: Option<(f64, f64)>,
    tips: &crate::sector_shape::SlitTips,
    band: Band,
    wall: Option<WallRead<'_>>,
) -> Result<PierceRead<T>, BooleanError> {
    let vertex = contact.vertex;
    // Every read below is of the vertex's orbit as no pierce wrote it.
    let orbit_body = piercing_body;
    let pierced_op = piercing.other();
    // The pierce point, read BEFORE the classification: on a curved
    // pierced face the oriented datum is point-dependent, so `p` is an
    // input to the sector algebra rather than only to Delta 3's ring.
    let p = orbit_body.resolve_vertex_point(vertex, Proven);
    // `contact.face` is a key the sweep recorded and carries here, so
    // its miss is typed; its surface is a link. This pass mints its rings
    // only once every pierce is read ([`mint_ring`]), so the face is as
    // the operand and the passes before this one left it.
    let pierced_face =
        pierced_body
            .face(contact.face)
            .ok_or(BooleanError::ClassificationInvariant {
                what: "a vertex-on-face contact's face no longer resolves",
            })?;
    let pierced_surface = pierced_face.expect_described();
    // The kind every refusal below cites, read before any write.
    let pierced_kind = pierced_surface.kind();
    // The pierced face's oriented datum at `p`, from the one door.
    // `n_pierced` carries the material side, typed so the sense flip
    // cannot be dropped on the way; on a PLANE it is bit-identically
    // what [`crate::face_normal::face_plane`] reports as its normal
    // (it builds it from this very door),
    // which is what keeps the planar lane's arithmetic unmoved.
    let unbuilt = || BooleanError::CurvedBooleanUnsupported {
        operand: pierced_op,
        face: contact.face,
        kind: pierced_kind,
    };
    let refused = |refusal| BooleanError::of_pierced_normal(refusal, pierced_op, contact.face);
    let at_point = crate::face_normal::face_outward_normal_at(pierced_body, contact.face, p, band);
    let n_analytic = at_point.as_ref().ok().copied().flatten();
    let n_pierced = match at_point {
        Ok(Some(n)) => n.projected(),
        // A spline face, read at the chart point the sweep placed the
        // pierce at (`chart`); one it placed at none refuses C5's
        // typed refusal, naming the kind. The placement certifies no
        // second in-trim sheet within the band of `p`, so this reads
        // one sheet's normal as the face's
        // (`work/splice/the-spline-placement-read-certifies-no-second-in-trim-foot`).
        // The chart point is a place, so the normal is the value
        // channel's, and every side and germ below is decided on it.
        Ok(None) => {
            use crate::face_normal::SplineNormalError;
            let uv = chart.ok_or_else(unbuilt)?;
            crate::face_normal::spline_outward_normal_at(pierced_body, contact.face, uv, p, band)
                .map_err(|e| match e {
                    SplineNormalError::At(refusal) => refused(refusal),
                    // A pending face has no surface: the kind has no arm.
                    SplineNormalError::PendingChart => unbuilt(),
                    SplineNormalError::StaleFace | SplineNormalError::NotSpline => {
                        BooleanError::ClassificationInvariant {
                            what: "a pierced face the point door read no arm for is not a \
                                       live spline face",
                        }
                    }
                })?
        }
        Err(refusal) => return Err(refused(refusal)),
    };
    let p_value = p.map(geom_core::Real::without_tangent);
    let pierced_values = pierced_surface.value_view();
    let pierced_bend = super::sectors::FaceBend::at(&pierced_values, pierced_face.sense(), p_value);
    let glued = |own| declared.bounded_on(piercing, [own], contact.face);
    let partners = |own| {
        let face = glued(own).then_some(contact.face);
        super::sectors::PartnerGlue::of_one_carrier(face.into_iter().collect())
    };
    let (star, sectors) = build_sectors(orbit_body, piercing, vertex, Some(&partners), band)?;
    let n = sectors.len();
    // At a cone's apex each germ is the face pair's section node's
    // (C5): it rides the arc the node lists along the ruling, so on a
    // curved face the section's curving off the ruling is the arc's,
    // not read here. A spline face hands no tangent-plane datum, and on
    // a curved face an apex no node of a carried section reads
    // (`node::apex_node`: a touch, as a cylinder wall resting there
    // makes, `a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall`;
    // or a pair the value reads elsewhere, as a ball centred on the
    // cone's axis) has no arc to leave along: both refuse C5's typed
    // refusal, naming the pierced kind. A plane through the apex reads
    // the node where its section is the two generators crossing there
    // (`geom_brep::PlaneConeSection::ApexLinePair`); a plane whose
    // section holds no node there (its one tangent generator, or the
    // apex alone) has no arc to leave along, and each germ there takes
    // its own branch (`join::germ_branch`), which refuses typed where
    // the section carries nothing.
    let at_apex = sectors.iter().any(|s| s.apex().is_some());
    let curved_apex = pierced_bend.shape() != super::sectors::FaceShape::Plane && at_apex;
    // The face pair of a sector's face and the pierced face, A's first.
    let pair_of = |face| match piercing {
        Operand::A => ((orbit_body, face), (pierced_body, contact.face)),
        Operand::B => ((pierced_body, contact.face), (orbit_body, face)),
    };
    // Each apex sector's node, by sector, read once.
    let mut apex_nodes = vec![None; n];
    if at_apex {
        if curved_apex && n_analytic.is_none() {
            return Err(unbuilt());
        }
        for (t, s) in sectors.iter().enumerate() {
            if s.apex().is_none() {
                continue;
            }
            if curved_apex {
                let node = super::node::apex_node(&declared.sections, pair_of(s.face), p, band)?;
                apex_nodes[t] = Some(node.ok_or_else(unbuilt)?);
            } else if apex_line_pair(&declared.sections, pair_of(s.face)) {
                apex_nodes[t] =
                    super::node::apex_node(&declared.sections, pair_of(s.face), p, band)?;
            }
        }
    }
    // The pierced face's smallest radius of curvature within each
    // bound's reach — the lever the sector side verdicts charge their
    // sagitta against (`pierce_side`'s argument), so it must bound the
    // tightest bend, not the chart's scale: on a fat torus those differ,
    // and on a cone the bend tightens toward the axis. A plane reports
    // `f64::MAX`, so its charge is vacuous and the planar lane's
    // verdicts are unmoved. A spline face's is its chart's certified arm
    // over the sectors' farthest reach, which rests on the placement's
    // single sheet as the normal does; where none is read, no side is.
    let pierced_lever = match pierced_values.spline_chart() {
        None => PierceLever::of(&pierced_values, p_value),
        Some(chart) => {
            let screw = pierced_values.approx().and_then(|a| a.screw_net());
            let reach = sectors
                .iter()
                .map(BoolSector::span)
                .reduce(geom_core::Lever::max)
                .ok_or(BooleanError::ClassificationInvariant {
                    what: "a pierce has no sector",
                })?;
            let arm = T::chart_arm(chart, screw.as_deref(), p_value, reach.projected().length())
                .map_err(|cause| BooleanError::PierceLeverUnread {
                    operand: pierced_op,
                    face: contact.face,
                    cause,
                })?;
            PierceLever::Within(arm)
        }
    };

    // The edges in orbit order (edge k = sector k's END bound), classed
    // against the pierced face's plane via the F3 primitive. `n_pierced` is the
    // pierced face's OUTWARD normal (S10, minted by
    // `face_outward_normal`) — In/Out here is a material verdict and
    // would read backwards off a chart normal on a reversed face,
    // which is why the primitive takes the typed one.
    //
    // **The pierced wall through the bisector plane the sweep found the
    // pierce on** (`bisector_plane`), for a sector of a wall that crosses the
    // pierced wall as an equal pair ([`super::node::bisector_datum`]).
    // There the two walls' normals stand only about the node's distance
    // apart, and the plane's signed normal stands in for the pierced
    // face's tangent plane: a bound on that wall reads its side across
    // the plane, with no curvature charge, and the sector's germ runs in
    // the plane. A pierce the sweep recorded no plane for reads nothing
    // here.
    let on_wall: Vec<Option<OutwardNormal<T>>> = match bisector_plane {
        None => vec![None; n],
        Some(bisector_plane) => sectors
            .iter()
            .map(|s| {
                let Some(planes) = super::node::bisectors(
                    &declared.sections,
                    (orbit_body, piercing, s.face),
                    (pierced_body, contact.face),
                )?
                else {
                    return Ok(None);
                };
                let faces = match piercing {
                    Operand::A => (s.face, contact.face),
                    Operand::B => (contact.face, s.face),
                };
                super::node::bisector_datum(
                    planes,
                    bisector_plane,
                    (piercing, faces),
                    p,
                    (pierced_surface, n_pierced),
                    band,
                )
            })
            .collect::<Result<_, BooleanError>>()?,
    };
    // A conic tied with a plane face whose bend reads no side
    // (`BooleanDecision::ConicBend`) is held as its first-order `On`
    // until the lumps have run: a lump, or the second-order reading of
    // a bound two tangent sectors share, supersedes the bound's own
    // reading, so the bend's refusal stands only for a bound neither
    // took.
    let face_datum = PierceDatum {
        normal: n_pierced,
        bend: pierced_bend,
        lever: pierced_lever,
    };
    let mut edges = Vec::with_capacity(n);
    let mut read_against = Vec::with_capacity(n);
    for (k, s) in sectors.iter().enumerate() {
        // A bound lies on the wall of either sector it bounds: entry `k`
        // is sector `k`'s end and sector `k − 1`'s start.
        let datum = match on_wall[k].or(on_wall[(k + n - 1) % n]) {
            Some(plane) => PierceDatum {
                normal: plane.projected(),
                bend: super::sectors::FaceBend::Plane,
                lever: PierceLever::Everywhere(super::sectors::NO_CURVATURE()),
            },
            None => face_datum,
        };
        read_against.push((s.he, datum));
        // An edge of a face glued one carrier with the pierced one is on
        // it by the glue's record, at this end as at one where the two
        // solids share a vertex, and nothing of it is measured.
        let on_glued = super::sectors::recorded_on_face(
            s,
            super::sectors::Which::End,
            &(pierced_op, contact.face),
        );
        if on_glued {
            edges.push(Entry {
                he: s.he,
                at: Place::Edge(k),
                class: SideCode::On,
                tie: Some(EntryTie::Recorded),
                lumped: false,
            });
            continue;
        }
        // An edge leaving the vertex reads its side by where it goes past
        // it ([`super::sectors::departure_code`]); one with no departure
        // by its direction, charged, refusing where the charge ties it (at
        // a lever that is read) or leaves it undecided.
        let departs = match (
            on_wall[k].or(on_wall[(k + n - 1) % n]),
            s.carried.as_deref(),
        ) {
            (None, Some(carried)) => match &carried.end {
                Some(span) => super::sectors::departure_code(
                    span,
                    pierced_surface,
                    n_pierced,
                    super::sectors::InBandDeparture::Refuses,
                    band,
                )?,
                None => None,
            },
            _ => None,
        };
        let end_reach = s.end_reach.projected();
        let first = pierce_side(
            s.end.map(geom_core::Real::without_tangent),
            end_reach,
            datum.normal,
            datum.bend,
            datum.lever.within(end_reach.lever().length()),
            crate::link::metric::Reading::plain(band),
        );
        let side = match departs {
            // The side is the departure's; a first-order tie of the
            // bound's direction with the face is kept, for the readers of
            // the tangency.
            Some(code) if code != SideCode::On => Ok((
                code,
                first
                    .ok()
                    .and_then(|(_, on)| on)
                    .filter(|on| on.by.at_first_order()),
            )),
            _ => first.and_then(|(code, on)| {
                super::sectors::charge_tie(on.as_ref().map(|on| (&on.by, on.decided)), band)?;
                Ok((code, on))
            }),
        };
        let (class, tie) = match side {
            Ok((code, on)) => (code, on.map(EntryTie::Tie)),
            Err(BooleanError::Escalated(asked))
                if matches!(asked.decision(), super::BooleanDecision::ConicBend) =>
            {
                (SideCode::On, Some(EntryTie::Bend(asked)))
            }
            Err(e) => return Err(e),
        };
        edges.push(Entry {
            he: s.he,
            at: Place::Edge(k),
            class,
            tie,
            lumped: false,
        });
    }

    // Delta 2 (rule (a) analogue): coplanar sectors lump per Eq. 15.3.
    // `ops::OnDeferred::answered` relies on what follows: a pierce whose
    // lumped classes read two sides mints its null edges or refuses, so
    // a fallback with no null pair saw each such vertex one-sided.
    // "Coplanar" is against the pierced face's TANGENT plane at `p`,
    // whose normal is `n_pierced` — the same vector `face_plane` hands
    // back on a planar face, so the planar lane's margin is unmoved.
    //
    // Lumping overwrites both bounds' readings, so both must tie at
    // first order ([`flat_ties`]: a tie the charge made does not), each
    // at its reach — a line bound at its far vertex,
    // in metres; a bound read definitely off the plane decides the
    // sector off it. A conic bound that ties may read its bend off the
    // plane, and the lump's second order supersedes it.
    // Where both tie, a glued pair lumps by its record; any other pair
    // refuses on the steeper bound's tie, which a smaller tolerance reads
    // off the plane first ([`unglued_flat_sector`]).
    let read: Vec<SideCode> = edges.iter().map(|e| e.class).collect();
    let ties: Vec<Option<EntryTie>> = edges.iter().map(|e| e.tie).collect();
    let classes = edges.iter().map(|e| (e.he, e.class)).collect();
    // Two edges in the plane do not put their corner in it where they lie
    // on one line, or are short: how its face stands to the plane is asked
    // at the corner's own reach. The glue's record answers that first, and a
    // corner that it has answered is not asked. A cone face at its apex is
    // in no plane.
    let corner = |k: usize| CornerAt {
        body: orbit_body,
        piercing,
        star: &star,
        k,
        sector: &sectors[k],
        ties: [ties[k], ties[(k + 1) % n]],
        normal: on_wall[k]
            .map_or(n_pierced, |plane| plane.projected())
            .vec(),
        pierced: (pierced_op, contact.face, pierced_kind),
        tips,
        band,
    };
    let flat = (0..n)
        .map(|k| {
            let face = sectors[k].face;
            let answered = declared
                .class_of(piercing, face, pierced_op, contact.face)
                .is_some()
                || declared.touches_at_vertex((piercing, vertex), face, pierced_op, contact.face);
            corner(k).lies_flat(answered)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let flush = flat.iter().any(Option::is_some);
    // The side that each corner in the plane takes, all through it.
    let mut lumps: Vec<Option<SideCode>> = vec![None; n];
    let mut covered = Vec::new();
    let mut fates = super::fate::Fates::default();
    // A tangent sector touches the face only along the tangency locus,
    // so a bound it shares with a one-carrier sector, which lies in the
    // face, takes that sector's lump, and the tangent sector holds any
    // transition between the two along the bound; its germ reads its
    // bounds' own sides, one order down where they tie.
    let mut tangent_lumps = Vec::new();
    let mut tangent = vec![false; n];
    for (k, s) in sectors.iter().enumerate() {
        let Some(ties) = flat[k] else {
            continue;
        };
        // Asked of every corner in the plane: one whose two edges leave along
        // one ray and bend apart has no turn to read, and refuses here.
        let turn = corner(k).turn()?;
        // A glued pair is read through its record: a tangency lumps by
        // its curving, a one-carrier pair by the relation the glue door
        // recorded, and neither reads the sector's tilt again.
        // A point touch decided at this vertex: the sector's face meets
        // the pierced face's carrier at the vertex alone and stands
        // outside its solid everywhere else.
        if declared.touches_at_vertex((piercing, vertex), s.face, pierced_op, contact.face) {
            for e in [k, (k + 1) % n] {
                edges[e].class = SideCode::Out;
                edges[e].lumped = true;
            }
            lumps[k] = Some(SideCode::Out);
            continue;
        }
        let class = declared.class_of(piercing, s.face, pierced_op, contact.face);
        // A junction touches the face only at the rim, as a tangency
        // touches it only along its locus: it takes the tangent sector's
        // place, lumped on its certificate
        // ([`super::sectors::junction_lump`]).
        if class == Some(crate::contact::GlueClass::Junction) {
            let read = declared.declared_read(&[(piercing, s.face, pierced_op, contact.face)]);
            let lump = super::sectors::junction_lump(
                declared
                    .junction(piercing, s.face, pierced_op, contact.face)
                    .and_then(super::JunctionCert::rim),
                p,
                (pierced_body, contact.face),
                piercing,
                s.face,
                orbit_body.proven_face(s.face).expect_described().kind(),
                read,
                band,
            )?;
            tangent_lumps.push((k, lump));
            lumps[k] = Some(lump);
            tangent[k] = true;
            continue;
        }
        if class == Some(crate::contact::GlueClass::Tangent) {
            let s_sector = orbit_body.proven_face(s.face).expect_described().clone();
            let s_pierced = pierced_body
                .proven_face(contact.face)
                .expect_described()
                .clone();
            let read = declared.declared_read(&[(piercing, s.face, pierced_op, contact.face)]);
            let reach = declared.reach_of(piercing, s.face, pierced_op, contact.face)?;
            let second = super::sectors::SecondArm::of(
                declared.shared_run(piercing, s.face, pierced_op, contact.face),
                read,
            );
            // Read on the value channel, where the pierced face's normal
            // is: the lump is a side code.
            let v = geom_core::Real::without_tangent;
            // Both edges of a corner of half a turn or more may run along
            // the locus, where neither shows which side the wall curves to.
            // The two walls part to one side of each other all round a
            // tangency, so any direction off the locus shows it: the one a
            // quarter turn in is a witness, and its place decides nothing.
            let inside = (turn != CornerTurn::Convex).then(|| (corner(k).quarter_in(), s.arm));
            let lump = super::sectors::tangent_lump(
                &s_sector.value_view(),
                &s_pierced.value_view(),
                reach.projected(),
                n_pierced,
                s.tangent().projected(),
                p_value,
                op,
                piercing,
                s.face,
                (
                    s.reached_bounds()
                        .into_iter()
                        .chain(inside)
                        .map(|(dir, l)| (dir.map(v), l.projected())),
                    second.map(super::sectors::SecondArm::projected),
                ),
                s.arm.projected(),
                declared
                    .tangent_locus(piercing, s.face, pierced_op, contact.face)
                    .map(|c| geom_core::scalar_map::MapScalar::projected(&c)),
                declared.cover(piercing, s.face, pierced_op, contact.face),
                read,
                band,
            )?;
            tangent_lumps.push((k, lump));
            lumps[k] = Some(lump);
            tangent[k] = true;
            continue;
        }
        let rel = match declared.glued_use(
            (piercing, piercing_body, s.face),
            (pierced_op, pierced_body, contact.face),
        ) {
            Some(rel) => rel,
            None => {
                return Err(corner(k).unglued(ties));
            }
        };
        if let Some(keeper) = super::tables::surviving_copy(op, rel) {
            covered.push(match piercing {
                Operand::A => (s.face, contact.face),
                Operand::B => (contact.face, s.face),
            });
            let aligned = rel.aligned();
            if keeper == piercing {
                for (edge, _) in super::sectors::bound_edges(orbit_body, s) {
                    fates.edges.push(super::fate::FateEdge {
                        holder: piercing,
                        edge,
                        kept: s.face,
                        face: contact.face,
                        aligned,
                    });
                }
            } else {
                // The pierced face has no edge at the point, and the join
                // makes none through a corner lying in it, so any direction
                // of the corner names the piece.
                let inside = match turn {
                    CornerTurn::Convex => super::fate::inside(s, None, band)?,
                    CornerTurn::Straight | CornerTurn::Reflex | CornerTurn::Whole => {
                        corner(k).middle()
                    }
                };
                fates.corners.push(super::fate::FateCorner {
                    holder: pierced_op,
                    dropped: super::fate::SectorAt {
                        he: s.he,
                        face: s.face,
                        dir: inside,
                    },
                    kept: super::fate::KeptAt::Pierced(contact.face, vertex, inside),
                });
            }
        }
        let lump = eq15_3_lump(op, piercing, rel);
        for e in [k, (k + 1) % n] {
            edges[e].class = lump;
            edges[e].lumped = true;
        }
        lumps[k] = Some(lump);
    }

    let by_carrier: Vec<bool> = edges.iter().map(|e| e.lumped).collect();
    for (k, lump) in tangent_lumps {
        for e in [k, (k + 1) % n] {
            if !by_carrier[e] {
                edges[e].class = lump;
            }
            edges[e].lumped = true;
        }
    }
    // A bound two tangent sectors share is neither lump's: it keeps its
    // own side, one order down, so a ruling between walls curving to
    // opposite sides keeps the side it reads, `On` where it rides both.
    for e in (0..n).filter(|&e| n > 1 && !by_carrier[e]) {
        if tangent[e] && tangent[(e + n - 1) % n] {
            edges[e].class = read[e];
        }
    }
    if let Some(asked) = edges
        .iter()
        .filter(|e| !e.lumped)
        .find_map(|e| match e.tie {
            Some(EntryTie::Bend(asked)) => Some(asked),
            _ => None,
        })
    {
        return Err(asked.raise());
    }

    // The entries: each edge, and after it the sides that its corner passes
    // between it and the next. A side that the edge beside it has too stays: a lump
    // may have given the edge that side, and where the change is, at the edge or
    // inside the corner, is the corner's to say.
    let mut entries = Vec::with_capacity(n);
    for (k, &edge) in edges.iter().enumerate() {
        entries.push(edge);
        let sides = [edge, edges[(k + 1) % n]].map(edge_side);
        let passed = match lumps[k] {
            Some(lump) => vec![side_of_code(lump)],
            None => corner(k).passes(sides, (n_analytic, face_datum))?,
        };
        entries.extend(passed.into_iter().map(|side| Entry {
            he: edge.he,
            at: Place::Between(k),
            class: code_of_side(side),
            tie: None,
            lumped: lumps[k].is_some(),
        }));
    }
    let m = entries.len();

    // On-edge resolution (module docs; the deliberate divergence).
    resolve_on_entries(&mut entries)?;

    // The side the piercing runs take, and the one fact the runs, their
    // germs, their copies and the ring's struts follow: Out (the copy
    // takes the OUT side — above ≙ OUT), or a wall's second face's In,
    // which mints at its first face's copy ([`WallRead`]).
    let runs_side = match wall {
        None => SideCode::Out,
        Some(_) => SideCode::In,
    };
    let runs = match runs_side {
        SideCode::In => crate::star::runs(
            &entries
                .iter()
                .map(|e| Entry {
                    class: e.class.opposite(),
                    ..*e
                })
                .collect::<Vec<_>>(),
        ),
        _ => crate::star::runs(&entries),
    };
    let moved: Vec<Vec<HalfEdgeKey>> = runs
        .iter()
        .map(|run| {
            (0..run.len)
                .map(|j| &entries[(run.start + j) % m])
                .filter(|e| e.at.edge().is_some())
                .map(|e| e.he)
                .collect()
        })
        .collect();
    if let Some(w) = wall {
        // The mirror the record declares, read: where the faces' reads
        // part from it (a sector flush with the wall, a run holding no
        // edge, runs that are not the first face's), the second face's
        // runs are not the first's copy, and the vertex is read twice.
        let runs_of = |m: &[Vec<HalfEdgeKey>]| m.iter().cloned().collect::<BTreeSet<_>>();
        // A vertex touching the wall writes nothing on either face, but
        // its edges may lie in the wall, which no line reader reads as
        // one, and an operation keeping them keeps that line: it is read
        // twice.
        let touches = moved.is_empty() && w.first.moved.is_empty();
        if flush
            || moved.iter().any(Vec::is_empty)
            || runs_of(&moved) != runs_of(&w.first.moved)
            || touches
        {
            return Err(BooleanError::pierced_twice(piercing, vertex, w.wall.faces));
        }
    }
    let mut read_pierce = PierceRead {
        out: VtxFacOut {
            edges: Vec::new(),
            ring: None,
            moved,
            covered,
            fates,
            classes,
            read_against,
            datum: face_datum,
            flush,
        },
        contact,
        piercing,
        point: p,
        normal: n_pierced.vec(),
        wall_first: wall.map(|w| SecondFace {
            first_moved: w.first.moved.clone(),
            #[cfg(debug_assertions)]
            orbit: orbit_body
                .get_vertex(vertex)
                .and_then(|v| v.emanating)
                .and_then(|he| orbit_body.vertex_orbit(he))
                .unwrap_or_default(),
        }),
        entries: Vec::new(),
        runs: Vec::with_capacity(runs.len()),
    };
    if runs.is_empty() {
        return Ok(read_pierce); // tangential touch: 3′ contact only, no surgery
    }
    if let Some(next) = reread {
        return Err(BooleanError::VertexReadTwice {
            operand: piercing,
            vertex,
            reads: [SectorRead::Pierce(contact.face), next],
            in_band: None,
        });
    }

    // Piercing-side null edges, one per run (PR 2's insertion pattern).
    // Germ facings (F9 data): the run's two boundary transitions are
    // its germs; both lie in the pierced face's TANGENT plane at `p`,
    // so the germ's face pair = (transition sector's face, pierced
    // face) in operand order, and its loci are the transition sector's
    // cell and the pierced face. Parity: the class after crossing forward
    // — Out at the run's start germ, In at its end germ (site-shared
    // with the ring strut below).
    // Every run's germs are read before any run is minted: a mint moves
    // the orbit the germ loci are read from.
    let v = geom_core::Real::without_tangent;
    // What an entry beside a crossing read: an edge's own side, as first
    // read. The crossing's ray runs along an edge only where that edge is
    // beside it: the other ray of a corner over half a turn is inside the
    // face, whatever its edges read.
    let beside = |e: &Entry| match e.at {
        Place::Edge(k) => read[k],
        Place::Between(_) => e.class,
    };
    // The germ of the crossing between entry `c` and the next.
    let germ_of = |c: usize, out: CutEnd| -> Result<Germ<T>, BooleanError> {
        let t = entries[c].at.sector();
        let s = &sectors[t];
        let codes = (beside(&entries[(c + 1) % m]), beside(&entries[c]));
        let own = super::sectors::germ_locus(
            super::sectors::GermSide {
                body: orbit_body,
                operand: piercing,
                site: vertex,
                sector: s,
                read: codes,
            },
            (pierced_body, contact.face),
            contacts,
            band,
        )?;
        let pierced = super::Locus::InFace(contact.face);
        let cells = match piercing {
            Operand::A => ((s.face, contact.face), (own, pierced)),
            Operand::B => ((contact.face, s.face), (pierced, own)),
        };
        let dir = match on_wall[t] {
            Some(plane) => pierce_germ_dir(s, plane.projected().vec(), out, band)?,
            None => {
                // A tangent sector's germ runs along its bound on the
                // tangency locus, where its plane and the pierced face's
                // tangent plane are one.
                match (tangent[t], codes, s.apex()) {
                    (true, (SideCode::On, _), _) => Leaned::upright(s.start.map(v).normalize()),
                    (true, (_, SideCode::On), _) => Leaned::upright(s.end.map(v).normalize()),
                    // At a cone's apex a bound the plane holds is a section
                    // ruling, and the germ the fold put there.
                    (false, (SideCode::On, _), Some(_)) => {
                        Leaned::upright(s.start.map(v).normalize())
                    }
                    (false, (_, SideCode::On), Some(_)) => {
                        Leaned::upright(s.end.map(v).normalize())
                    }
                    // A face reaching an apex is analytic (a spline face
                    // refuses there above), so its normal is the analytic
                    // one; this ruling names the node ray the germ below
                    // leaves along, its approximant on a curved face.
                    (false, _, Some(apex)) => {
                        let plane = n_analytic.ok_or(BooleanError::ClassificationInvariant {
                            what: "a pierced face at a cone's apex has no analytic normal",
                        })?;
                        let ruling = pierce_apex_germ(
                            (orbit_body, piercing),
                            (vertex, s, apex),
                            (p, plane),
                            out,
                            band,
                        )?;
                        Leaned::upright(ruling.map(v))
                    }
                    _ => pierce_germ_dir(s, n_pierced.vec(), out, band)?,
                }
            }
        };
        // The germ's branch is its site's reading on the pair's section,
        // the plane the sweep found it on included.
        // At a cone's apex the germ is the node's: the arc the pair's
        // section lists leaving the apex along the ruling read above, and
        // that arc's ray (C5: a germ leaving a node is minted from its
        // arc end).
        let (dir, branch) = if let Some(node) = apex_nodes[t] {
            let (branch, ray) = super::node::apex_arc(node, dir.dir, s.arm.projected(), band)?;
            (Leaned::upright(ray), branch)
        } else {
            let branch = germ_branch(
                &declared.sections,
                (orbit_body, pierced_body),
                piercing,
                cells,
                (p, dir.dir),
                band,
            )?;
            (dir, branch)
        };
        // The plane the sweep found the pierce a root of and the arc the
        // site reads on are one ellipse's: the datum is that plane's
        // normal, the arc's carrier lies in it.
        #[cfg(debug_assertions)]
        if let (Some(datum), SectionPick::Component(k)) = (on_wall[t], branch) {
            let (body_a, body_b) = match piercing {
                Operand::A => (orbit_body, pierced_body),
                Operand::B => (pierced_body, orbit_body),
            };
            if let Some(Ok(section)) = declared
                .sections
                .carried((body_a, cells.0.0), (body_b, cells.0.1))
            {
                let in_plane = match section.components()[k].carrier().curve() {
                    geom::Curve3::Ellipse(e) => e
                        .axis()
                        .normalize()
                        .cross(datum.vec().normalize())
                        .norm()
                        .point_value()
                        .is_none_or(|sine| sine < 1e-9),
                    _ => false,
                };
                debug_assert!(
                    in_plane,
                    "a pierce's recorded bisector plane names another ellipse than the arc its \
                     site reads on"
                );
            }
        }
        Ok((cells, dir, branch))
    };
    // The cuts the runs end at, each naming its Out bound: the
    // transition's codes, whichever side the runs move.
    let cuts = crate::star::cuts(m, |k| entries[k].class == SideCode::Out);
    let cut = |k: usize| {
        cuts.iter()
            .find(|c| c.sector == k)
            .copied()
            .unwrap_or_else(|| unreachable!("a run's end sector {k} at {vertex:?} is no cut"))
    };
    let run_germs = runs
        .iter()
        .map(|&run| {
            let [c0, c1] = run.cut_sectors(m).map(cut);
            Ok((germ_of(c0.sector, c0.above)?, germ_of(c1.sector, c1.above)?))
        })
        .collect::<Result<Vec<_>, BooleanError>>()?;
    // The germs the ring orders its struts by ([`mint_ring`]). A germ
    // running in the bisector plane the sweep found its pierce on
    // (`on_wall`) has no bend in the face.
    let bend_of = |t: usize, d: Vec3<T::Value>| {
        let face = sectors[t].face;
        let surface = orbit_body.proven_face(face).expect_described();
        // At a cone's apex the germ is a ruling, which the pierced plane
        // holds: the section runs straight along it.
        let bend = match sectors[t].apex() {
            Some(_) if curved_apex => return None,
            Some(_) => geom_core::Real::zero(),
            None => geom_brep::implicit_section_acceleration(
                &pierced_values,
                &surface.value_view(),
                p_value,
                d,
                n_pierced.vec().cross(d),
            ),
        };
        on_wall[t].is_none().then(|| GermBend {
            bend,
            face,
            kind: surface.kind(),
        })
    };
    let order_germs: Vec<_> = runs
        .iter()
        .zip(&run_germs)
        .map(|(&run, (s, e))| {
            let [t0, t1] = run.cut_sectors(m).map(|c| entries[c].at.sector());
            (
                [
                    (s.1, sectors[t0].arm.projected()),
                    (e.1, sectors[t1].arm.projected()),
                ],
                [bend_of(t0, s.1.dir), bend_of(t1, e.1.dir)],
            )
        })
        .collect();
    for ((&run, &(start_germ, end_germ)), (order, bends)) in
        runs.iter().zip(&run_germs).zip(order_germs)
    {
        // A run of arcs alone lies inside one corner P. A corner holds at
        // most one such run: the run lies between two changes of the face's
        // side of the pierced plane inside P, which a tangent plane changes
        // at most twice round P. Runs being maximal, neither P's
        // real entry nor its orbit successor Q's is Out. The other run's
        // mint moves only Out real halves, and splices only before its
        // first half, the successor of its last, or its own strut's
        // corner, whose predecessor is another corner: none is Q. So the
        // corner is still Q's at `vertex` whichever run mints first, and
        // the table's read stands (minting struts first would reorder
        // `out.edges` and the ring struts with them).
        // A wall's second face mints its runs at its first face's copy,
        // where that face's mint moves their halves: its site is read at
        // its mint ([`mint_pierce`]), a fan, with no strut to face.
        let site = (runs_side != SideCode::In).then(|| {
            crate::star::arc_site(piercing_body, vertex, &entries, run, || {
                format!("the run {run:?}")
            })
        });
        // The star names the strut's facing by the orbit (`site.tip()`), and
        // the pierce mints by it alone: at a closed edge's lone vertex, with
        // a germ along that edge, the edge's key names no half and the orbit
        // still does. A cap of a ball combined with the ball reaches that
        // pose where the cap's rim is one closed edge inside the ball's face
        // (`crates/sweep/tests/a_body_cut_in_two_unites_again.rs`). No row
        // holds the facing at that pose: turned, every answer is the same,
        // the chord's sense being the loop's
        // (`chord_join::closed_chord_runs_forward`).
        let strut = site.and_then(|site| strut_at(piercing_body, site));
        read_pierce.runs.push(ReadRun {
            run,
            facing_at: site.map(|site| (strut, site.tip())),
            germs: (start_germ, end_germ),
            order,
            bends,
        });
    }
    read_pierce.entries = entries;
    Ok(read_pierce)
}

/// A strut site's corner and the edge arriving at it, which no earlier
/// run's mint may move ([`mint_pierce`]).
fn strut_at<T: geom_core::Real>(
    body: &Body<T>,
    site: crate::star::Site,
) -> Option<(HalfEdgeKey, crate::entity::EdgeKey)> {
    let corner = site.strut_corner()?;
    let corner_half = proven(&body.half_edges, corner, EntityId::HalfEdge);
    let arrival = linked(
        &body.half_edges,
        corner_half.prev,
        EntityId::HalfEdge,
        EntityId::HalfEdge(corner),
        "prev",
    )
    .edge;
    Some((corner, arrival))
}

/// Writes the piercing side's insertion [`read_vertex_on_face`] read:
/// each Out run's null edge, and the pierce's half of its ring for
/// [`mint_ring`].
///
/// # Errors
///
/// A mint's own refusal ([`Body::mev_null_run`]), and
/// [`BooleanError::ClassificationInvariant`] where a wall's second face
/// would mint a strut.
pub(super) fn mint_pierce<T: Decide>(
    piercing_body: &mut Body<T>,
    read: PierceRead<T>,
) -> Result<VtxFacOut<T>, BooleanError> {
    let PierceRead {
        mut out,
        contact,
        piercing,
        point,
        normal,
        wall_first,
        entries,
        runs,
    } = read;
    #[cfg(debug_assertions)]
    if let Some(second) = &wall_first {
        debug_assert_unwritten(piercing_body, contact.vertex, second);
    }
    if runs.is_empty() {
        return Ok(out);
    }
    let mut planned = Vec::with_capacity(runs.len());
    for run in runs {
        // Another run's mint moves this one's fan end, so the site is
        // read here; a strut's corner, the edge arriving at it, and its
        // tip, which the read checked the facing at, stand as read
        // ([`read_vertex_on_face`]).
        let site =
            crate::star::arc_site(&*piercing_body, contact.vertex, &entries, run.run, || {
                format!("the run {:?}", run.run)
            });
        match run.facing_at {
            Some(read) => debug_assert_eq!(
                (strut_at(piercing_body, site), site.tip()),
                read,
                "an earlier run's mint moved the strut corner a pierce run's facing was read at"
            ),
            // A wall's second face's runs each hold a real half (the
            // mirror its read checked), moved to the first face's copy,
            // so its site is a fan: a strut there would read its corner
            // at the vertex, which its halves have left.
            None if site.strut_corner().is_some() => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a wall's second face mints a strut",
                });
            }
            None => {}
        }
        let side = match wall_first {
            Some(_) => NewVertexSide::Below,
            None => NewVertexSide::Above,
        };
        let mint = piercing_body.mev_null_run(site, side)?;
        let (created, attr, [start_he, end_he]) = (mint.created, mint.attr, mint.halves);
        let rec = BoolNullEdgeRecord {
            operand: piercing,
            at_vertex: mint.at,
            edge: created.edge,
            attr,
            dangling: site.dangling(),
            germs: [
                half_germ(start_he, run.germs.0),
                half_germ(end_he, run.germs.1),
            ],
        };
        out.edges.push(rec);
        planned.push(PlannedRun {
            edge: created.edge,
            germs: run.germs,
            order: run.order,
            bends: run.bends,
        });
    }
    out.ring = Some(RingPlan {
        contact,
        piercing,
        point,
        normal,
        strut_side: match wall_first {
            Some(_) => NewVertexSide::Above,
            None => NewVertexSide::Below,
        },
        runs: planned,
    });
    Ok(out)
}

/// One pierce's half of its ring: the piercing side's run null edges
/// and their germs, which the ring's struts pair with ([`mint_ring`]).
#[derive(Debug)]
pub(super) struct RingPlan<T: geom_core::Real> {
    pub contact: VfContact,
    pub piercing: Operand,
    /// The pierce point. The ring vertex copies its lead pierce's point
    /// bitwise; every other member's is one with it by
    /// `BooleanOpsRead::OneVertex` ([`ring_groups`]).
    pub point: geom_core::Point3<T>,
    /// The pierced face's outward normal at `point`, on the value
    /// channel: its readers decide.
    pub normal: Vec3<T::Value>,
    /// The side the ring's struts take, the run's other: In, or Out
    /// where the runs are a wall's second face's In runs ([`WallRead`]).
    pub strut_side: NewVertexSide,
    runs: Vec<PlannedRun<T>>,
}

#[derive(Debug)]
struct PlannedRun<T: geom_core::Real> {
    /// The run's null edge in the piercing body.
    edge: crate::entity::EdgeKey,
    /// Its start and end germs.
    germs: (Germ<T>, Germ<T>),
    /// Its start and end germs' directions with their leans, each with
    /// its arm, for [`germ_order`].
    order: [OrderedGerm<T>; 2],
    /// Its start and end germs' bends, where [`germ_order`] reads one.
    bends: [Option<GermBend<T::Value>>; 2],
}

/// **How a pierce germ's section curves in the pierced face**: how fast
/// it leaves its direction `d` toward `n × d`, `n` the face's outward
/// normal ([`geom_brep::implicit_section_acceleration`] of the pierced
/// surface and the face it is the section of), and that face, which a
/// bend that does not read names.
#[derive(Clone, Copy, Debug)]
struct GermBend<T> {
    bend: T,
    face: crate::entity::FaceKey,
    kind: geom::SurfaceKind,
}

/// What [`mint_ring`] minted.
pub(super) struct RingOut<T: geom_core::Real> {
    /// The ring's struts, in mint order.
    pub edges: Vec<BoolNullEdgeRecord<T>>,
    /// Each strut paired with its run's null edge, in mint order.
    pub pairs: Vec<NullEdgePairRecord>,
    pub ring: PierceRingRecord,
}

/// **The pierces that share a ring**: indices into `plans`, the
/// classes of "pierces one face at one point", each in index order and
/// the classes by their first member; and the pairs whose decision
/// joined two classes, each with the margin `BooleanOpsRead::OneVertex`
/// decided Zero.
///
/// Two pierces of one face whose points read one vertex are one class,
/// closed transitively: edges of the piercing body that coincide there
/// (a contact line, or a pinch's cones). The joining pairs span each
/// class, so every member is tied to every other through decided pairs,
/// which the ledger records ([`super::RingTie`]).
///
/// # Errors
///
/// [`BooleanError::Escalated`] (`VertexOnVertex`) where two pierces of
/// one face lie in the band of one point (pinned by
/// `ring_groups_close_transitively_and_escalate_in_band`).
#[allow(clippy::type_complexity)]
pub(super) fn ring_groups<T: Decide>(
    plans: &[&RingPlan<T>],
    band: Band,
) -> Result<(Vec<Vec<usize>>, Vec<(usize, usize, geom_core::MarginDiag)>), BooleanError> {
    let mut roots = crate::union_find::Roots::new();
    let mut ties = Vec::new();
    for (i, a) in plans.iter().enumerate() {
        for (j, b) in plans.iter().enumerate().skip(i + 1) {
            if a.contact.face != b.contact.face {
                continue;
            }
            let at =
                super::one_vertex_at(super::BooleanOpsRead::OneVertex, a.point, b.point, band)?;
            if let Some(margin) = at
                && roots.join(i, j)
            {
                ties.push((i, j, margin));
            }
        }
    }
    let mut classes: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..plans.len() {
        classes.entry(roots.find(i)).or_default().push(i);
    }
    let mut groups: Vec<Vec<usize>> = classes.into_values().collect();
    groups.sort_by_key(|g| g[0]);
    Ok((groups, ties))
}

/// **A lone ring vertex at `p` inside `face`** (Delta 3's first two
/// steps), struck from the outer loop's anchor by [`Body::ring_vertex`]:
/// `mev` then `kemr`, with the face's rows standing as found on every
/// chart. Returns the vertex and its ring.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where the face has no
/// outline ([`crate::NoOutline`]); [`Body::ring_vertex`]'s refusals.
pub(super) fn ring_vertex_in<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    face: crate::entity::FaceKey,
    p: geom_core::Point3<T>,
    tol: Tol,
) -> Result<(VertexKey, crate::entity::LoopKey), BooleanError> {
    let anchor = body
        .proven_face(face)
        .area_loops()
        .map_err(|_| BooleanError::ClassificationInvariant {
            what: "a face a ring vertex is minted in has no outline",
        })?
        .outer()
        .cycle_loop()
        .first();
    Ok(body.ring_vertex(anchor, p, tol)?)
}

/// **Delta 3, the ring** (module docs): one ring vertex in the pierced
/// face at the pierce point, and one null-edge strut per piercing-side
/// run of every pierce in `plans`, each paired with its run's null edge.
///
/// `plans` are the pierces of one face at one point, so the ring holds
/// one vertex per corner of the face round the point, the corners
/// every member's runs cut: edges of the other body that coincide (a
/// contact line, or a pinch's cones) and pierce the face there mint
/// one ring on one point key, whose struts nest by the germs of all
/// their runs together. Where the struts leave both operands one
/// vertex at a pinch, `zip::split_cones` splits it per cone before the
/// zips.
///
/// # Errors
///
/// [`germ_order`]'s refusals, and
/// [`BooleanError::ClassificationInvariant`] where the runs read as
/// crossing chords about the face's normal or the face's outer loop is
/// no cycle.
pub(super) fn mint_ring<T: Decide + crate::props::AtRestPolicy>(
    pierced_body: &mut Body<T>,
    plans: &[&RingPlan<T>],
    band: Band,
    tol: Tol,
) -> Result<RingOut<T>, BooleanError> {
    let first = plans.first().ok_or(BooleanError::ClassificationInvariant {
        what: "a pierce ring with no pierce",
    })?;
    let (face, p, piercing) = (first.contact.face, first.point, first.piercing);
    if plans
        .iter()
        .any(|plan| plan.piercing != piercing || plan.contact.face != face)
    {
        return Err(BooleanError::ClassificationInvariant {
            what: "a pierce ring's pierces do not share one operand and one face",
        });
    }
    // Every member reads the face's normal at its own point, one point
    // with the lead's by `ring_groups`; the ring orders all their germs
    // about the lead's.
    // Each run with its pierce, and the pierce's index in `plans`.
    let runs: Vec<(usize, &RingPlan<T>, &PlannedRun<T>)> = plans
        .iter()
        .enumerate()
        .flat_map(|(k, &plan)| plan.runs.iter().map(move |run| (k, plan, run)))
        .collect();
    // The ring's struts ([`crate::star::ring_tree`]), read before any
    // write.
    let (ring, ties) = ring_struts(&runs, first.normal, (piercing, face), band)?;
    let pierced = piercing.other();
    let (w, ring_loop) = ring_vertex_in(pierced_body, face, p, tol)?;
    let mut out = RingOut {
        edges: Vec::new(),
        pairs: Vec::new(),
        ring: PierceRingRecord {
            operand: pierced,
            face,
            ring_vertex: w,
            pierces: plans.iter().map(|plan| plan.contact.vertex).collect(),
            ties: Vec::new(),
        },
    };
    // (3) one ring null-edge strut per piercing-side run, hung at the
    // ring vertex or at another strut's far end, as the tree of the
    // ring's corners says ([`crate::star::hang_ring`]). The half leaving
    // its node faces the germ its run's corner meets first clockwise, so
    // facings alternate by depth; with one run either half may face
    // either germ. The pierced run is the piercing run's other side
    // ([`RingPlan::strut_side`]). The op does not enter.
    if plans.iter().any(|plan| plan.strut_side != first.strut_side) {
        return Err(BooleanError::ClassificationInvariant {
            what: "a pierce ring's pierces mint opposite sides",
        });
    }
    crate::star::hang_ring(
        pierced_body,
        (w, ring_loop),
        &ring,
        first.strut_side,
        |strut, mint| {
            let (_, plan, run) = runs[strut.run];
            let (start_germ, end_germ) = run.germs;
            let (created, [start_he, end_he]) = (mint.created, mint.halves);
            out.edges.push(BoolNullEdgeRecord {
                operand: pierced,
                at_vertex: mint.at,
                edge: created.edge,
                attr: mint.attr,
                dangling: true,
                germs: [half_germ(start_he, start_germ), half_germ(end_he, end_germ)],
            });
            let (a_edge, b_edge, site) = match plan.piercing {
                Operand::A => (
                    run.edge,
                    created.edge,
                    PairSite::VertexAOnFaceB(plan.contact),
                ),
                Operand::B => (
                    created.edge,
                    run.edge,
                    PairSite::VertexBOnFaceA(plan.contact),
                ),
            };
            out.pairs.push(NullEdgePairRecord {
                a_edge,
                b_edge,
                site,
            });
            Ok::<_, BooleanError>(())
        },
    )?;
    // Run `r`'s two germs are `2r` and `2r + 1` of the germs
    // `germ_order` was handed, and its strut record's `germs` face them.
    for tie in ties {
        let half = |g: usize| {
            let at = ring.iter().position(|strut| strut.run == g / 2)?;
            out.edges.get(at).map(|record| record.germs[g % 2].he)
        };
        let (Some(first), Some(second)) = (half(tie[0]), half(tie[1])) else {
            return Err(BooleanError::ClassificationInvariant {
                what: "a tied germ's run has no strut",
            });
        };
        out.ring.ties.push([first, second]);
    }
    Ok(out)
}

/// **A pierce ring's struts** ([`crate::star::ring_tree`]) over its
/// runs, each with its pierce's index in its ring's plans, ordered about
/// the pierced face's outward `normal`, and the ties of germs of
/// different pierces ([`germ_order`]). One run has nothing to order, and
/// either half may face either germ, so no germ is read; its strut faces
/// its end germ first.
#[allow(clippy::type_complexity)] // (struts, ties)
fn ring_struts<T: Decide>(
    runs: &[(usize, &RingPlan<T>, &PlannedRun<T>)],
    normal: Vec3<T::Value>,
    site: (Operand, crate::entity::FaceKey),
    band: Band,
) -> Result<(Vec<crate::star::RingStrut>, Vec<[usize; 2]>), BooleanError> {
    if runs.len() == 1 {
        return Ok((
            vec![crate::star::RingStrut {
                run: 0,
                parent: None,
                plus_faces_start: false,
            }],
            Vec::new(),
        ));
    }
    let germs: Vec<_> = runs.iter().flat_map(|(.., run)| run.order).collect();
    let bends: Vec<_> = runs.iter().flat_map(|(.., run)| run.bends).collect();
    let member: Vec<usize> = runs.iter().flat_map(|&(k, ..)| [k, k]).collect();
    let curving = |Turn { from, to }: Turn,
                   arm: geom_core::Lever<T::Value>|
     -> Result<Option<Sign>, BooleanError> {
        let (Some(x), Some(y)) = (bends[from], bends[to]) else {
            return Ok(None);
        };
        match geom_brep::tied_germ_turn(normal, germs[from].0.dir, [x.bend, y.bend], arm, band) {
            Ok(Sign::Zero) => Ok(None),
            Ok(sign) => Ok(Some(sign)),
            Err(geom_brep::TiedGermsError::Singular) => {
                let at = if geom_core::Real::is_bounded(x.bend) {
                    y
                } else {
                    x
                };
                Err(BooleanError::CurvedBooleanUnsupported {
                    operand: site.0,
                    face: at.face,
                    kind: at.kind,
                })
            }
            Err(why @ geom_brep::TiedGermsError::Lever(_)) => {
                Err(super::refusal_routes::AskedReading::held(
                    super::refusal_routes::AskedReading::of_tied_germs(&why),
                ))
            }
        }
    };
    let (order, ties) = germ_order(&germs, &member, normal, site, curving, band)?;
    let struts = crate::star::ring_tree(&order, crate::star::ring_root()).ok_or(
        BooleanError::ClassificationInvariant {
            what: "a pierce's runs read as crossing chords about the pierced face's normal",
        },
    )?;
    Ok((struts, ties))
}

/// **A node of a pair's section, built** (the sibling of the pierce
/// ring, [`mint_ring`]): the node the section value lists (`node`, C5),
/// which the two faces are tangent at (cylinder walls, cone sides or
/// spheres, `node::holds_nodes`), with a site in each operand
/// ([`NodeSide`]). An operand with no vertex there takes a ring vertex in
/// its face ([`ring_vertex_in`]); an operand's own vertex there (a seam
/// or a rim through the node) is its site, and the null edges land in
/// its fan ([`read_site`], [`site_fan`], [`crate::star::arc_site`]).
///
/// **Each site is read as a star**: the edges leaving the vertex and the
/// face corners between them, each classed against the partner's
/// material ([`site_fan`]). A germ is minted wherever the class changes,
/// and each germ is the section of one face pair through the node
/// ([`NodeGerm`]):
///
/// - wall × wall, along one of the node's four rays: it rides the
///   component whose end leaves the node along it (`arc`), as the value
///   lists them, so nothing about it is decided here;
/// - a rim's cap × the partner's wall: the partner wall's trace in the
///   cap, which leaves along the rim's half and stands beside it, riding
///   the component of that face pair's section the node lies on
///   (`trace`);
/// - cap × cap: the caps' line, its direction the planes' line signed
///   into both caps (`VertexGlueRead::NodeCapLine`).
///
/// That one reading of the caps' line also says which side of each cap
/// the other's rim halves lie on ([`rim_half_in_cap`]), so no read is
/// made here beyond it, the walls' senses and the site's own.
///
/// **The runs** are the arcs of a site's fan the partner's material
/// moves, each from its start germ to its end ([`fan_runs`]): in B's turn
/// about its outward normal, A's reversed where the faces' senses differ.
/// Which side of a face is its solid's material is the face's sense:
/// its outward normal against `n̂`, read once per face
/// ([`super::node::wall_sense`]). Where neither operand has a vertex at
/// the node the runs are the node's two ([`node_runs`]). Two rings hang
/// their struts by one tree ([`ring_struts`]), ordered about B's normal,
/// A's facing each germ with the other half of its strut from B's, as a
/// held pierce's strut does ([`faces_holding_pierce`]); where the faces'
/// senses differ A's normal at the node is B's reversed, so A's null
/// edges read each run in A's own turn: from B's end germ, In. `arm`
/// meters the germs' order.
///
/// **No germ is a point touch** (C7): two rims whose stars the partner's
/// material never crosses meet at the node alone. Nothing is minted, and
/// each site's edges take the side of the partner they lie on.
///
/// # Errors
///
/// Either face's normal refusing at the node, or its sense
/// ([`super::node::wall_sense`]); [`read_site`]'s and [`site_fan`]'s,
/// [`germ_order`]'s and [`mint_ring`]'s refusals; `arc`'s and `trace`'s;
/// the Euler operators'. Two caps on one plane refuse
/// [`BooleanError::NodeUnbuilt`] (`CoplanarCaps`), their parallelism in
/// band escalating [`Coincide::Sectors`]. The caps' line in band escalates
/// [`Coincide::Sectors`], and on the walls' tangent plane refuses
/// [`BooleanError::NodeUnbuilt`] (`TangentRims`): the two rims are
/// tangent there.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn mint_node<T: Decide + crate::props::AtRestPolicy>(
    (a, b): (&mut Body<T>, &mut Body<T>),
    sides: (NodeSide, NodeSide),
    tips: &[crate::sector_shape::SlitTips; 2],
    node: &geom_brep::SectionNode<T>,
    (arc, trace, (line_sides, mints)): (
        &dyn Fn(
            usize,
            (crate::entity::FaceKey, crate::entity::FaceKey),
        ) -> Result<SectionPick, BooleanError>,
        &dyn Fn(
            (crate::entity::FaceKey, crate::entity::FaceKey),
            (super::Locus, super::Locus),
            (Point3<T>, Vec3<T::Value>),
        ) -> Result<SectionPick, BooleanError>,
        (&super::reduce::LineSides, &super::Mints),
    ),
    arm: geom_core::Lever<T>,
    band: Band,
    tol: Tol,
) -> Result<NodeOut<T>, BooleanError> {
    let point = node.point;
    let lead = (sides.0.lead()?, sides.1.lead()?);
    let invariant = |what| BooleanError::ClassificationInvariant { what };
    // Each face's outward normal at the node, which it lies on.
    let outward = |operand, body: &Body<T>, face| -> Result<Vec3<T>, BooleanError> {
        match crate::face_normal::face_outward_normal_or_why(body, face, point, band) {
            Ok(Ok(n)) => Ok(n.vec()),
            // A node's faces are cylinder walls, cone sides and spheres
            // (`node::holds_nodes`), each a surface the normal door reads
            // (a cone's apex, which it refuses, is never a node this pass
            // mints), so a declined normal here is a torn record whatever
            // the reason.
            Ok(Err(_)) => Err(invariant("a node's face has no outward normal")),
            Err(refusal) => Err(BooleanError::of_pierced_normal(refusal, operand, face)),
        }
    };
    let normal = outward(Operand::B, b, lead.1)?;
    // Each face's sense: its outward normal along the node's normal or
    // against it, the faces being tangent there.
    let along = |operand, body: &Body<T>, face| -> Result<bool, BooleanError> {
        super::node::wall_sense(outward(operand, body, face)?, node.normal, arm, band)
    };
    let (a_along, b_along) = (along(Operand::A, a, lead.0)?, along(Operand::B, b, lead.1)?);
    let normals_agree = a_along == b_along;
    let sectors = node_run_sectors(node, a_along);
    // Each operand's vertex there, read before either wall is written.
    let star = |operand: Operand, body: &Body<T>, side: &NodeSide, along: bool| match side {
        NodeSide::Lone(_) => Ok(None),
        NodeSide::Site(v, walls) => read_site(
            (operand, body, *v),
            &tips[operand.index()],
            (walls, lead),
            node,
            along,
            band,
        )
        .map(Some),
    };
    let stars = (
        star(Operand::A, a, &sides.0, a_along)?,
        star(Operand::B, b, &sides.1, b_along)?,
    );
    let rim = |star: &Option<SiteStar<T>>| star.as_ref().and_then(|s| s.rim);
    // Two rims: their caps' line, along B's outward normal or against it.
    let caps = match (rim(&stars.0), rim(&stars.1)) {
        (Some(ra), Some(rb)) => {
            // Two caps at one node are one plane where their normals are
            // parallel: decided before their line is formed.
            let coplanar = geom_brep::directions_parallel(
                VertexGlueRead::NodeCapsParallel,
                ra.normal,
                rb.normal,
                arm,
                band,
            )?;
            if coplanar {
                return Err(BooleanError::NodeUnbuilt {
                    a_face: lead.0,
                    b_face: lead.1,
                    why: super::NodeWhy::CoplanarCaps,
                });
            }
            let line = caps_line_of(ra.normal, rb.normal);
            match decide(
                VertexGlueRead::NodeCapLine,
                Margin::levered(line.dot(normal), arm),
                band,
            ) {
                Ok(Sign::Positive) => Some(CapsLine { line, up: true }),
                Ok(Sign::Negative) => Some(CapsLine { line, up: false }),
                Ok(Sign::Zero) => {
                    // The two rims leave the node tangent to each other:
                    // named by the straight one where one is, the other
                    // being the conic it runs beside.
                    let ruling = match (ra.straight, rb.straight) {
                        (true, false) => Some(Operand::A),
                        (false, true) => Some(Operand::B),
                        _ => None,
                    };
                    return Err(BooleanError::NodeUnbuilt {
                        a_face: lead.0,
                        b_face: lead.1,
                        why: super::NodeWhy::TangentRims(ruling),
                    });
                }
                Err(undecided) => return Err(undecided.into()),
            }
        }
        _ => None,
    };
    let senses = Senses {
        b_along,
        agree: normals_agree,
    };
    let fan = |operand: Operand,
               (body, side): (&Body<T>, &NodeSide),
               star: &Option<SiteStar<T>>,
               partner: Option<Rim<T>>,
               along| {
        star.as_ref()
            .map(|star| {
                let own = star.rim;
                // A line's side of the partner's cap, as the sweep decided
                // it where it split or ended the line at the node; no
                // other edge has one.
                let line_cap = |he: HalfEdgeKey| {
                    let (NodeSide::Site(v, _), Some(r)) = (side, partner) else {
                        return None;
                    };
                    let edge = body.get_half_edge(he)?.edge;
                    body.edge(edge)
                        .and_then(crate::live::EdgeView::certified)?
                        .carrier()
                        .as_line()?;
                    let forward = body.get_edge(edge)?.he_plus == he;
                    line_sides.of(mints, (operand, edge), (*v, forward), r.cap)
                };
                site_fan(
                    operand,
                    star,
                    partner,
                    (
                        &|q| {
                            own.zip(caps)
                                .map(|(rim, caps)| rim_half_in_cap(operand, &rim, q, caps, senses))
                        },
                        &line_cap,
                    ),
                    lead,
                    (along, normals_agree, sectors),
                )
            })
            .transpose()
    };
    let fans = (
        fan(
            Operand::A,
            (&*a, &sides.0),
            &stars.0,
            rim(&stars.1),
            a_along,
        )?,
        fan(
            Operand::B,
            (&*b, &sides.1),
            &stars.1,
            rim(&stars.0),
            b_along,
        )?,
    );
    // The runs, each from its start germ to its end in B's turn.
    let runs: Vec<(NodeGerm, NodeGerm)> = match (&fans.0, &fans.1) {
        (Some(fan), _) => fan_runs(fan, Operand::A, normals_agree)?,
        (None, Some(fan)) => fan_runs(fan, Operand::B, normals_agree)?,
        (None, None) => node_runs(node, a_along, b_along)
            .iter()
            .map(|&(s, e)| (NodeGerm::OnRay(s), NodeGerm::OnRay(e)))
            .collect(),
    };
    let site_classes = |out: &mut NodeOut<T>| {
        for (operand, side, fan) in [
            (Operand::A, &sides.0, &fans.0),
            (Operand::B, &sides.1, &fans.1),
        ] {
            if let (&NodeSide::Site(v, _), Some(fan)) = (side, fan) {
                let classes = fan
                    .entries
                    .iter()
                    .filter(|e| e.real)
                    .map(|e| {
                        let class = match (e.on, e.inside) {
                            (true, _) => SideCode::On,
                            (false, true) => SideCode::In,
                            (false, false) => SideCode::Out,
                        };
                        (e.he, class)
                    })
                    .collect();
                out.classes.push((operand, v, classes));
            }
        }
    };
    let mut out = NodeOut {
        edges: Vec::new(),
        pairs: Vec::new(),
        ring: None,
        classes: Vec::new(),
    };
    if runs.is_empty() {
        // A point touch: the partner's material crosses neither star.
        // An operand with no vertex here has a wall whose sectors the
        // partner's alternates across.
        if fans.0.is_none() || fans.1.is_none() {
            return Err(invariant(
                "a node's walls meet with no germ where an operand has no vertex",
            ));
        }
        site_classes(&mut out);
        return Ok(out);
    }
    let rays = node.rays();
    // A germ's face in each operand, and its cell there: the edge it runs
    // along where it lies beside an edge on the partner's bound, as every
    // other site names it (`sectors::germ_locus`), else inside the face.
    let cell_on = |fan: &Option<Fan>,
                   body: &Body<T>,
                   lead: crate::entity::FaceKey,
                   g: NodeGerm|
     -> Result<(crate::entity::FaceKey, super::Locus), BooleanError> {
        let Some(fan) = fan else {
            return Ok((lead, super::Locus::InFace(lead)));
        };
        let (face, along) = fan.face_of(g).ok_or(invariant(
            "a node's germ is held by one operand's star alone",
        ))?;
        let locus = match along {
            Some(he) => super::sectors::germ_along(
                body.get_half_edge(he)
                    .ok_or(invariant("a node's germ runs along no edge of its star"))?
                    .edge,
            ),
            None => super::Locus::InFace(face),
        };
        Ok((face, locus))
    };
    let mut germs: BTreeMap<NodeGerm, Germ<T>> = BTreeMap::new();
    for g in runs.iter().flat_map(|&(s, e)| [s, e]) {
        if germs.contains_key(&g) {
            continue;
        }
        let (fa, la) = cell_on(&fans.0, &*a, lead.0, g)?;
        let (fb, lb) = cell_on(&fans.1, &*b, lead.1, g)?;
        let faces = (fa, fb);
        let cells = |faces| (faces, (la, lb));
        let germ: Germ<T> = match g {
            NodeGerm::OnRay(i) => (
                cells(faces),
                Leaned::upright(rays[i].map(geom_core::Real::without_tangent)),
                arc(i, faces)?,
            ),
            NodeGerm::Trace(x, q) => {
                let dir = match x {
                    Operand::A => stars.0.as_ref(),
                    Operand::B => stars.1.as_ref(),
                }
                .and_then(|s| s.rim)
                .and_then(|r| r.halves.iter().find(|h| h.0 == q).map(|h| h.1))
                .ok_or(invariant("a node's trace germ stands beside no rim half"))?
                .map(geom_core::Real::without_tangent);
                (
                    cells(faces),
                    Leaned::upright(dir),
                    trace(faces, (la, lb), (point, dir))?,
                )
            }
            NodeGerm::CapLine => {
                let (Some(ra), Some(rb), Some(caps)) = (rim(&stars.0), rim(&stars.1), caps) else {
                    return Err(invariant("a node's caps' line germ has no two rims"));
                };
                let forward = caps_line_into(Operand::A, &ra, caps, senses);
                if forward != caps_line_into(Operand::B, &rb, caps, senses) {
                    return Err(invariant(
                        "two caps cut each other at a node along opposite rays",
                    ));
                }
                let dir = if forward { caps.line } else { -caps.line };
                (
                    cells(faces),
                    Leaned::upright(dir.map(geom_core::Real::without_tangent)),
                    SectionPick::Only,
                )
            }
        };
        germs.insert(g, germ);
    }
    let run_germs: Vec<(Germ<T>, Germ<T>)> = runs
        .iter()
        .map(|&(s, e)| match (germs.get(&s), germs.get(&e)) {
            (Some(&s), Some(&e)) => Ok((s, e)),
            _ => Err(invariant(
                "a node's run ends at a germ the node does not mint",
            )),
        })
        .collect::<Result<_, _>>()?;
    let arcs = |fan: &Option<Fan>| fan.as_ref().map(|f| f.arcs(&runs)).transpose();
    let fan_arcs = (arcs(&fans.0)?, arcs(&fans.1)?);
    let planned = |edge: crate::entity::EdgeKey, (s, e): (Germ<T>, Germ<T>)| PlannedRun {
        edge,
        germs: (s, e),
        order: [(s.1, arm.projected()), (e.1, arm.projected())],
        bends: [None, None],
    };
    // The ring orders its germs on the value channel, where they are.
    let ring_normal = normal.map(geom_core::Real::without_tangent);
    // The runs' starts and the tree's facing turn about B's normal, and
    // `mev_null_run` reads a run in A's own turn (the sense theorem's
    // forward wedge, `join`'s module docs). Where the normals agree that
    // is the same turn, and A's runs lie out of B's material. Where they
    // are opposed A's turn is B's reversed, so each run starts at the
    // germ it ends at in B's, the tree's facing names A's start as it
    // names B's, and the run lies in B's material.
    let run_side = if normals_agree {
        NewVertexSide::Above
    } else {
        NewVertexSide::Below
    };
    let mut strut_edge = BTreeMap::new();
    // Run `run`'s null edge in `operand`'s wall, as its record: the
    // halves face the minting wall's own start and end, and the record
    // keeps B's slot order, slot k one germ in both (the null-edge pair's
    // contract), so A's are swapped where the normals are opposed.
    let record = |operand: Operand, run: usize, mint: crate::star::NullRunMint, dangling| {
        let (start_germ, end_germ) = run_germs[run];
        let [start, end] = mint.halves;
        let (start_he, end_he) = if operand == Operand::B || normals_agree {
            (start, end)
        } else {
            (end, start)
        };
        BoolNullEdgeRecord {
            operand,
            at_vertex: mint.at,
            edge: mint.created.edge,
            attr: mint.attr,
            dangling,
            germs: [half_germ(start_he, start_germ), half_germ(end_he, end_germ)],
        }
    };
    let mut a_minted = |run: usize, mint: crate::star::NullRunMint, dangling: bool| {
        strut_edge.insert(run, mint.created.edge);
        out.edges.push(record(Operand::A, run, mint, dangling));
    };
    let a_vertex = match (&sides.0, &fans.0, &fan_arcs.0) {
        (&NodeSide::Site(v, _), Some(fan), Some(arcs)) => {
            fan.hang(a, v, arcs, run_side, |run, mint, dangling| {
                a_minted(run, mint, dangling);
                Ok(())
            })?;
            v
        }
        // No vertex of A's there: a ring vertex, its struts hung by the
        // ring's tree.
        _ => {
            let (wa, loop_a) = ring_vertex_in(a, lead.0, point, tol)?;
            let plan = RingPlan {
                contact: VfContact {
                    vertex: wa,
                    face: lead.1,
                },
                piercing: Operand::A,
                point,
                normal: ring_normal,
                strut_side: NewVertexSide::Below,
                runs: run_germs
                    .iter()
                    .map(|&germs| planned(crate::entity::EdgeKey::default(), germs))
                    .collect(),
            };
            let runs: Vec<(usize, &RingPlan<T>, &PlannedRun<T>)> =
                plan.runs.iter().map(|run| (0, &plan, run)).collect();
            let (tree, _) = ring_struts(&runs, ring_normal, (Operand::A, lead.1), band)?;
            crate::star::hang_ring(a, (wa, loop_a), &tree, run_side, |strut, mint| {
                a_minted(strut.run, mint, true);
                Ok::<_, BooleanError>(())
            })?;
            wa
        }
    };
    site_classes(&mut out);
    let a_edge = |run: usize| {
        strut_edge
            .get(&run)
            .copied()
            .ok_or(invariant("a node's run has no null edge on A's side"))
    };
    match (&sides.1, &fans.1, &fan_arcs.1) {
        // B's vertex there: its runs, B's star inside A's material, land
        // in its fan on the In side.
        (&NodeSide::Site(v, _), Some(fan), Some(arcs)) => {
            let site_of_pair = match sides.0 {
                NodeSide::Site(va, _) => PairSite::VertexVertex(super::VvContact { a: va, b: v }),
                NodeSide::Lone(face) => PairSite::VertexBOnFaceA(VfContact { vertex: v, face }),
            };
            fan.hang(b, v, arcs, NewVertexSide::Below, |run, mint, dangling| {
                out.edges.push(record(Operand::B, run, mint, dangling));
                out.pairs.push(NullEdgePairRecord {
                    a_edge: a_edge(run)?,
                    b_edge: mint.created.edge,
                    site: site_of_pair,
                });
                Ok(())
            })?;
            if let NodeSide::Lone(face) = sides.0 {
                out.ring = Some(PierceRingRecord {
                    operand: Operand::A,
                    face,
                    ring_vertex: a_vertex,
                    pierces: vec![v],
                    ties: Vec::new(),
                });
            }
        }
        // No vertex of B's there: the node is a pierce of B's face by A's
        // vertex, and B's ring is the pierce's.
        _ => {
            let plan = RingPlan {
                contact: VfContact {
                    vertex: a_vertex,
                    face: lead.1,
                },
                piercing: Operand::A,
                point,
                normal: ring_normal,
                strut_side: NewVertexSide::Below,
                runs: run_germs
                    .iter()
                    .enumerate()
                    .map(|(run, &germs)| Ok(planned(a_edge(run)?, germs)))
                    .collect::<Result<_, BooleanError>>()?,
            };
            let mut ring = mint_ring(b, &[&plan], band, tol)?;
            out.edges.append(&mut ring.edges);
            out.pairs = ring.pairs;
            out.ring = Some(ring.ring);
        }
    }
    Ok(out)
}

/// **An operand's site of a node** ([`mint_node`]).
pub(super) enum NodeSide {
    /// No vertex of the operand stands at the node, which lies inside
    /// this face of its wall.
    Lone(crate::entity::FaceKey),
    /// This vertex of the operand stands at the node, with these faces
    /// of its wall round it.
    Site(VertexKey, BTreeSet<crate::entity::FaceKey>),
}

impl NodeSide {
    /// A face of the wall at the node: the one whose normal and sense
    /// stand for the wall's there.
    fn lead(&self) -> Result<crate::entity::FaceKey, BooleanError> {
        match self {
            Self::Lone(face) => Ok(*face),
            Self::Site(_, walls) => {
                walls
                    .first()
                    .copied()
                    .ok_or(BooleanError::ClassificationInvariant {
                        what: "a node's vertex stands on no face of its wall",
                    })
            }
        }
    }
}

/// What [`mint_node`] minted: both walls' null edges, A's then B's, each
/// run's pair, the ring a wall with no vertex at the node took where the
/// other's vertex pierces it (B's, where neither has one), and the class
/// of every edge of an operand's vertex there, by the half-edge leaving
/// it.
pub(super) struct NodeOut<T: geom_core::Real> {
    pub edges: Vec<BoolNullEdgeRecord<T>>,
    pub pairs: Vec<NullEdgePairRecord>,
    pub ring: Option<PierceRingRecord>,
    #[allow(clippy::type_complexity)]
    pub classes: Vec<(Operand, VertexKey, Vec<(HalfEdgeKey, SideCode)>)>,
}

/// One bound of a node site's fan as its runs read it: an edge of the
/// vertex's orbit, or a stand-in for a part of a corner no edge leaves
/// into, in the corner after `he`.
#[derive(Clone, Copy, Debug)]
struct FanEntry {
    he: HalfEdgeKey,
    real: bool,
    /// Whether it lies in the partner's material.
    inside: bool,
    /// Whether it lies where a run does.
    moved: bool,
    /// Whether it is an edge lying on the partner's bound, `inside` its
    /// fold.
    on: bool,
}

impl crate::star::Member for FanEntry {
    fn he(&self) -> HalfEdgeKey {
        self.he
    }
    fn real(&self) -> bool {
        self.real
    }
    fn moved(&self) -> bool {
        self.moved
    }
}

/// **A germ of a node**: the section of one face pair through it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum NodeGerm {
    /// The walls' arc leaving along one of the node's four rays.
    OnRay(usize),
    /// The partner's wall's trace in the cap of this operand's rim,
    /// beside the rim's half in this sector of the node.
    Trace(Operand, usize),
    /// The line two caps standing at the node cross in.
    CapLine,
}

/// What follows an edge of a node site's vertex round its orbit.
#[derive(Clone, Copy, Debug)]
enum NodeCorner<T: geom_core::Real> {
    /// A face of the operand's wall the sweep read at the node.
    Wall(crate::entity::FaceKey),
    /// The plane face the wall ends at across a rim through the node,
    /// with its outward normal.
    Cap(crate::entity::FaceKey, Vec3<T>),
}

/// **A rim through a node**: the sector of the node the wall does not
/// reach (its gap), the cap standing there and its outward normal,
/// whether the rim is convex, its two halves, each its sector and
/// direction, the one the cap's corner follows first, and whether it is
/// straight.
#[derive(Clone, Copy, Debug)]
struct Rim<T: geom_core::Real> {
    gap: usize,
    cap: crate::entity::FaceKey,
    normal: Vec3<T>,
    convex: bool,
    halves: [(usize, Vec3<T>); 2],
    /// Whether the rim through the node is a straight ruling of its wall.
    straight: bool,
}

/// **The line two caps share**, along the cross of their outward normals.
/// They are only decided more than a band apart, so the cross is taken of
/// unit vectors ([`UnitVec3::cross`](geom_core::UnitVec3::cross)): taken of
/// two vectors it is tilted by a roundoff over the caps' sine, and
/// `VertexGlueRead::NodeCapLine` reads which way it runs. A cap's normal is its
/// plane's stored axis, which `UnitVec3::along` answers bit for bit at a point
/// scalar; at an enclosure it may widen it by a rounding.
fn caps_line_of<T: geom_core::Real>(a: Vec3<T>, b: Vec3<T>) -> Vec3<T> {
    let [a, b] = [a, b].map(geom_core::UnitVec3::along);
    a.cross(b).normalize()
}

/// The two caps' line at a node with two rims, and whether it reads
/// along B's outward normal (`VertexGlueRead::NodeCapLine`).
#[derive(Clone, Copy, Debug)]
struct CapsLine<T: geom_core::Real> {
    line: Vec3<T>,
    up: bool,
}

/// The walls' senses at a node: whether B's outward normal is the
/// node's, and whether A's is B's.
#[derive(Clone, Copy, Debug)]
struct Senses {
    b_along: bool,
    agree: bool,
}

/// **Whether the half of `operand`'s rim in sector `q` lies inside the
/// partner's cap**, read off the caps' line. The rim's line in the
/// walls' tangent plane is `n̂ × n_c`, which lies in the sector after the
/// gap counterclockwise about `n̂` where the rim is convex and before it
/// where it is reflex: the cap's normal leans to the gap across a convex
/// rim and away from it across a reflex one. Along it the partner's cap
/// side is `(n̂ × n_c)·n_p = n̂·(n_c × n_p)`, the caps' line's side of the
/// node's normal, which [`mint_node`] reads once.
fn rim_half_in_cap<T: geom_core::Real>(
    operand: Operand,
    rim: &Rim<T>,
    q: usize,
    caps: CapsLine<T>,
    senses: Senses,
) -> bool {
    // `n̂·(n_A × n_B)` is positive where the line reads along `n̂`.
    let up = caps.up == senses.b_along;
    let positive = match operand {
        Operand::A => up,
        Operand::B => !up,
    };
    let plus = q
        == if rim.convex {
            (rim.gap + 1) % 4
        } else {
            (rim.gap + 3) % 4
        };
    plus != positive
}

/// **Whether the ray of the caps' line that lies in `operand`'s cap is
/// the line as read** (`true`) or its reverse: the cap stands on its
/// wall's material side of the tangent plane across a convex rim, and on
/// the other across a reflex one.
fn caps_line_into<T: geom_core::Real>(
    operand: Operand,
    rim: &Rim<T>,
    caps: CapsLine<T>,
    senses: Senses,
) -> bool {
    let with_b = operand == Operand::B || senses.agree;
    let along_out = caps.up == with_b;
    along_out != rim.convex
}

/// An operand's vertex at a node, read on its own ([`read_site`]): each
/// edge leaving it in orbit order, with the node's sector it leaves into,
/// the corner after it and its direction, and its rim where it has one.
struct SiteStar<T: geom_core::Real> {
    reals: Vec<(HalfEdgeKey, usize, NodeCorner<T>)>,
    rim: Option<Rim<T>>,
}

/// An operand's vertex at a node, read for the node's runs
/// ([`site_fan`]).
struct Fan {
    /// The orbit's edges in orbit order, with a stand-in for each part
    /// of a corner between two of them the partner's material sees as
    /// one.
    entries: Vec<FanEntry>,
    /// Each germ of the star, the entry it comes before, the face of the
    /// operand's that holds it, and the edge it runs along, if any.
    germs: Vec<FanGerm>,
}

/// A germ of a node site's star: the entry it comes before, the face of
/// the operand's that holds it, and the edge it runs along where it lies
/// beside an edge on the partner's bound.
#[derive(Clone, Copy, Debug)]
struct FanGerm {
    germ: NodeGerm,
    before: usize,
    face: crate::entity::FaceKey,
    along: Option<HalfEdgeKey>,
}

/// **An edge of a node site's star against the partner's material**:
/// its class and its side of the partner's cap where that was read, or
/// on the partner's bound, lying in its cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EdgeClass {
    Read(bool, Option<bool>),
    On,
}

impl EdgeClass {
    /// The class and cap side as read; an edge on the bound has neither
    /// until [`sectors::fold_on_bound`](super::sectors::fold_on_bound)
    /// classes it.
    fn read(self) -> (bool, Option<bool>) {
        match self {
            Self::Read(inside, cap) => (inside, cap),
            Self::On => (false, None),
        }
    }
}

impl Fan {
    /// The germ coming before entry `k`.
    fn germ_at(&self, k: usize) -> Option<NodeGerm> {
        self.germs.iter().find(|g| g.before == k).map(|g| g.germ)
    }

    /// The face of the operand's that holds germ `g`, and the edge it runs
    /// along, if any.
    fn face_of(&self, g: NodeGerm) -> Option<(crate::entity::FaceKey, Option<HalfEdgeKey>)> {
        self.germs
            .iter()
            .find(|x| x.germ == g)
            .map(|x| (x.face, x.along))
    }

    /// Each arc of the fan a run of `runs` moves, with the run's index,
    /// in the order their null edges are minted ([`Self::hang`]): an arc
    /// holding no edge first. Its strut hangs in the corner after an edge
    /// ([`crate::star::arc_site`]), which may be an edge another run
    /// moves to its copy, so it is hung while that edge still leaves the
    /// vertex; a run that moves edges reads its fan in the body as it
    /// then stands. Several arcs holding no edge in one corner come last
    /// in the orbit's order first.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] where the fan's arcs are
    /// not the runs': an arc that does not end at the two germs of one.
    fn arcs(
        &self,
        runs: &[(NodeGerm, NodeGerm)],
    ) -> Result<Vec<(usize, crate::star::Run)>, BooleanError> {
        let torn = |what| BooleanError::ClassificationInvariant { what };
        let n = self.entries.len();
        let arcs = crate::star::runs(&self.entries);
        if arcs.len() != runs.len() {
            return Err(torn("a node site's fan parts where the node's runs do not"));
        }
        let mut out = Vec::with_capacity(arcs.len());
        for arc in arcs {
            let (Some(x), Some(y)) = (
                self.germ_at(arc.start),
                self.germ_at((arc.start + arc.len) % n),
            ) else {
                return Err(torn("a node site's fan parts where the node's runs do not"));
            };
            let run = runs
                .iter()
                .position(|&(s, e)| (s, e) == (x, y) || (s, e) == (y, x))
                .ok_or(torn("a node site's fan parts where the node's runs do not"))?;
            out.push((run, arc));
        }
        // An arc's corner is the one after the real entry at or before
        // its start; its place there, the stand-ins between them.
        let place = |arc: &crate::star::Run| {
            (0..n)
                .find(|&j| self.entries[(arc.start + n - j) % n].real)
                .unwrap_or(n)
        };
        out.sort_by_key(|(_, arc)| (self.holds_an_edge(arc), core::cmp::Reverse(place(arc))));
        Ok(out)
    }

    /// Whether the arc `arc` holds an edge of the star.
    fn holds_an_edge(&self, arc: &crate::star::Run) -> bool {
        let n = self.entries.len();
        (0..arc.len).any(|j| self.entries[(arc.start + j) % n].real)
    }

    /// **The struts of `arcs` ([`Self::arcs`]) hung at `vertex` of
    /// `body`**, each run on `run_side`, `minted` seeing each with its
    /// run and whether it dangles. The arcs holding no edge in one corner
    /// come last-in-orbit first ([`Self::arcs`]): the first hangs before
    /// the corner's next edge, and each later one before the strut hung
    /// just before it in that corner, so struts in one corner stand in
    /// the order of their arcs.
    ///
    /// # Errors
    ///
    /// The mint's, and `minted`'s.
    fn hang<T: Decide>(
        &self,
        body: &mut Body<T>,
        vertex: VertexKey,
        arcs: &[(usize, crate::star::Run)],
        run_side: NewVertexSide,
        mut minted: impl FnMut(usize, crate::star::NullRunMint, bool) -> Result<(), BooleanError>,
    ) -> Result<(), BooleanError> {
        let mut hung: BTreeMap<HalfEdgeKey, HalfEdgeKey> = BTreeMap::new();
        for &(run, arc) in arcs {
            let corner = self.entries[arc.start].he;
            let bare = !self.holds_an_edge(&arc);
            let site = match hung.get(&corner) {
                Some(&before) if bare => body.strut_before(before, crate::star::TipSide::Run),
                _ => crate::star::arc_site(&*body, vertex, &self.entries, arc, || {
                    format!("node run {run}")
                }),
            };
            let mint = body.mev_null_run(site, run_side)?;
            if bare {
                let created = mint.created;
                let leaving = [created.he_plus, created.he_minus]
                    .into_iter()
                    .find(|&he| body.get_half_edge(he).is_some_and(|h| h.start == vertex))
                    .ok_or(BooleanError::ClassificationInvariant {
                        what: "a node run's strut leaves no half at its vertex",
                    })?;
                hung.insert(corner, leaving);
            }
            minted(run, mint, site.dangling())?;
        }
        Ok(())
    }
}

/// **A site fan's runs**, each its start germ and its end in B's turn
/// about its outward normal ([`node_runs`]'s convention): the germs
/// before and after each arc the fan's runs move, in the orbit's order,
/// which is B's turn for B, and for A where the walls' outward normals
/// agree (`agree`); A's turn is B's reversed where they are opposed.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where an arc ends at no
/// germ.
fn fan_runs(
    fan: &Fan,
    operand: Operand,
    agree: bool,
) -> Result<Vec<(NodeGerm, NodeGerm)>, BooleanError> {
    let n = fan.entries.len();
    crate::star::runs(&fan.entries)
        .into_iter()
        .map(|arc| {
            match (
                fan.germ_at(arc.start),
                fan.germ_at((arc.start + arc.len) % n),
            ) {
                (Some(x), Some(y)) if operand == Operand::B || agree => Ok((x, y)),
                (Some(x), Some(y)) => Ok((y, x)),
                _ => Err(BooleanError::ClassificationInvariant {
                    what: "a node site's run ends at no germ",
                }),
            }
        })
        .collect()
}

/// **An operand's vertex at a node, read on its own**: the node's four
/// rays cut the tangent plane into four sectors, and each edge leaving
/// the vertex lies in the one its direction `d` does, read off the two
/// rays' lines (`d`'s side of each, two plane-side reads levered at the
/// wall's radius). The corner after an edge is a face of the wall the
/// sweep read at the node (`walls`), or, once round the vertex, the plane
/// face a rim through the node ends the wall at: the two halves of the
/// rim leave into opposite sectors, the wall reaches the sector between
/// them on its side, and the sector on the far side is the rim's gap,
/// which no face of the operand lies in. The rim is convex where the
/// cap's outward normal leans to the gap (`VertexGlueRead::NodeRimWedge`), and
/// reflex where it leans away.
///
/// # Errors
///
/// - [`BooleanError::NodeUnbuilt`], read in this order:
///   `CurvedNeighbour` for a face round the vertex that is neither a
///   face of the wall nor a plane; `Corner` for a second plane face;
///   `EdgeAlongBranch` for an edge whose direction lies on a ray's line,
///   along a branch of the section; `Corner` for a cap whose two edges
///   do not leave into opposite sectors; `TangentNeighbour` for a cap in
///   the walls' tangent plane;
/// - a direction's side, or the rim's wedge, in band escalates
///   [`Coincide::Sectors`];
/// - the star walk's faults.
fn read_site<T: Decide + crate::props::AtRestPolicy>(
    (operand, body, vertex): (Operand, &Body<T>, VertexKey),
    tips: &crate::sector_shape::SlitTips,
    (walls, lead): (
        &BTreeSet<crate::entity::FaceKey>,
        (crate::entity::FaceKey, crate::entity::FaceKey),
    ),
    node: &geom_brep::SectionNode<T>,
    along: bool,
    band: Band,
) -> Result<SiteStar<T>, BooleanError> {
    let unbuilt = |why| BooleanError::NodeUnbuilt {
        a_face: lead.0,
        b_face: lead.1,
        why,
    };
    let star = crate::star::Star::walk(body, vertex, tips, band)
        .map_err(|fault| super::sectors::star_fault(fault, operand, vertex, band))?;
    let wall = match operand {
        Operand::A => lead.0,
        Operand::B => lead.1,
    };
    let arm = geom_brep::uniform_curvature_arm(body.proven_face(wall).expect_described());
    let [l0, l1] = node.lines;
    // Levered here and not through `bound_side`, whose reach is a
    // bound's against a plane it may bend off: these two reads are of
    // one direction against the node's two branch lines.
    // `d = α·l₀ + β·l₁` in the tangent plane, `l₁` counterclockwise of
    // `l₀` about the normal: `α` has the sign of `(d × l₁)·n̂`, `β` of
    // `(l₀ × d)·n̂`.
    let side = |x: T| -> Result<bool, BooleanError> {
        match decide(
            VertexGlueRead::NodeEdgeSector,
            Margin::levered(x, arm),
            band,
        ) {
            Ok(Sign::Positive) => Ok(true),
            Ok(Sign::Negative) => Ok(false),
            Ok(Sign::Zero) => Err(unbuilt(super::NodeWhy::EdgeAlongBranch(operand))),
            Err(undecided) => Err(undecided.into()),
        }
    };
    // Each corner first, so a vertex standing at more than one plane
    // face beside its wall refuses as the corner it is before any of its
    // edges (one may leave the tangent plane) is read against the rays.
    let mut corners = Vec::new();
    for (bound, sector) in star.bounds.iter().zip(&star.sectors) {
        if !bound.real() {
            continue;
        }
        corners.push(if walls.contains(&sector.face) {
            NodeCorner::Wall(sector.face)
        } else {
            match (face_plane(body, sector.face), sector.at) {
                (Some(_), crate::star::StarFace::Tangent(n)) => {
                    NodeCorner::Cap(sector.face, n.vec())
                }
                _ => return Err(unbuilt(super::NodeWhy::CurvedNeighbour(operand))),
            }
        });
    }
    if corners
        .iter()
        .filter(|c| matches!(c, NodeCorner::Cap(..)))
        .count()
        > 1
    {
        return Err(unbuilt(super::NodeWhy::Corner(operand)));
    }
    let mut reals = Vec::new();
    let mut dirs = Vec::new();
    for (bound, corner) in star.bounds.iter().filter(|b| b.real()).zip(corners) {
        let d = bound.dir.get();
        let alpha = side(d.cross(l1).dot(node.normal))?;
        let beta = side(l0.cross(d).dot(node.normal))?;
        let q = match (alpha, beta) {
            (true, true) => 0,
            (false, true) => 1,
            (false, false) => 2,
            (true, false) => 3,
        };
        reals.push((bound.he, q, corner));
        dirs.push(d);
    }
    let rays = node.rays();
    let mut rim = None;
    for (k, &(_, q, corner)) in reals.iter().enumerate() {
        let NodeCorner::Cap(cap, normal) = corner else {
            continue;
        };
        // One cap's two edges are the halves of its rim, one conic of
        // the wall, so they leave the vertex opposite; a second plane
        // face at the vertex is a corner.
        let next = (k + 1) % reals.len();
        let gap = orbit_step(q, along);
        if rim.is_some() || reals[next].1 != orbit_step(gap, along) {
            return Err(unbuilt(super::NodeWhy::Corner(operand)));
        }
        // The wall reaches the sector opposite the gap, whose rays are
        // the gap's reversed: a convex rim has it on the cap's inner side.
        let inward = -(rays[gap] + rays[(gap + 1) % 4]).normalize();
        let convex = match decide(
            VertexGlueRead::NodeRimWedge,
            Margin::levered(normal.dot(inward), arm),
            band,
        ) {
            Ok(Sign::Negative) => true,
            Ok(Sign::Positive) => false,
            Ok(Sign::Zero) => return Err(unbuilt(super::NodeWhy::TangentNeighbour(operand))),
            Err(undecided) => return Err(undecided.into()),
        };
        let straight = body
            .get_half_edge(reals[k].0)
            .and_then(|h| body.edge(h.edge))
            .and_then(crate::live::EdgeView::certified)
            .is_some_and(|curve| curve.carrier().as_line().is_some());
        rim = Some(Rim {
            gap,
            cap,
            normal,
            convex,
            halves: [(q, dirs[k]), (reals[next].1, dirs[next])],
            straight,
        });
    }
    Ok(SiteStar { reals, rim })
}

/// The sector after `q` in the orbit's order round a node site: the
/// orbit turns clockwise about the wall's outward normal and the sectors
/// counterclockwise about the node's (`along`: the two normals are one).
fn orbit_step(q: usize, along: bool) -> usize {
    if along { (q + 3) % 4 } else { (q + 1) % 4 }
}

/// **A node site's star as the node's runs read it**: each edge and
/// each part of a corner, in orbit order, classed against the partner's
/// material (its wall's side, and its cap's where it has a rim,
/// `partner`, joined by "and" across a convex rim and "or" across a
/// reflex one), with a germ wherever the class changes.
///
/// - An edge or a wall face takes its sector's side of the partner's
///   wall ([`wall_inside`]) and of its cap: the gap's side in the gap,
///   the other opposite it, and in a sector the partner's rim cuts, the
///   side of the half it lies in. A half of this operand's own rim reads
///   that from the caps' line (`own_rim_cap`, [`rim_half_in_cap`]), and a
///   line from the sweep's split of it at the node (`line_cap`).
/// - A line the sweep read lying in the partner's cap plane, where the
///   cap's side would decide its class, is on the partner's bound: it
///   splits its sector into the halves either side of the cap, and
///   joins the inside run unless both are outside
///   ([`fold_on_bound`](super::sectors::fold_on_bound)). A germ beside it
///   runs along it, and names it ([`FanGerm::along`]).
/// - The cap takes one side of the partner's wall beside its rim halves
///   (each half's) and another across its interior (the senses'), with
///   the partner's cap's side split by the caps' line.
///
/// A stand-in entry stands for each part of a corner, and a germ for
/// each change of class between two entries: a ray, a trace in this
/// operand's cap, the partner's cap's trace in this wall, or the caps'
/// line.
///
/// # Errors
///
/// - [`BooleanError::NodeUnbuilt`] (`EdgesInOneSector`): every edge in
///   one sector; or, in a sector the partner's rim cuts whose halves'
///   classes differ, an edge that is not a half of this operand's rim
///   and not a line the sweep read on one side of the partner's cap or
///   lying in it.
/// - [`BooleanError::ClassificationInvariant`]: the star's orbit does not
///   turn through the sectors once, or the class changes where no face
///   pair cuts.
#[allow(clippy::type_complexity)]
fn site_fan<T: Decide>(
    operand: Operand,
    star: &SiteStar<T>,
    partner: Option<Rim<T>>,
    (own_rim_cap, line_cap): (
        &dyn Fn(usize) -> Option<bool>,
        &dyn Fn(HalfEdgeKey) -> Option<Sign>,
    ),
    lead: (crate::entity::FaceKey, crate::entity::FaceKey),
    (along, agree, sectors): (bool, bool, [usize; 2]),
) -> Result<Fan, BooleanError> {
    let unbuilt = |why| BooleanError::NodeUnbuilt {
        a_face: lead.0,
        b_face: lead.1,
        why,
    };
    let invariant = |what| BooleanError::ClassificationInvariant { what };
    let other = operand.other();
    let wall_in = |q: usize| wall_inside(operand, q, sectors, agree);
    let material = |wall: bool, cap: bool| match partner {
        None => wall,
        Some(r) if r.convex => wall && cap,
        Some(_) => wall || cap,
    };
    // A whole sector's side of the partner's cap: none where its rim
    // passes the sector. The cap's normal leans to the gap across a
    // convex rim, which puts the gap outside it, and away from it across
    // a reflex one.
    let sector_cap = |q: usize| match partner {
        None => Some(true),
        Some(r) if q == r.gap => Some(!r.convex),
        Some(r) if q == (r.gap + 2) % 4 => Some(r.convex),
        Some(_) => None,
    };
    // The half of a sector the partner's rim passes that lies beside
    // sector `p`.
    let half_cap = |p: usize| partner.is_none_or(|r| (p == r.gap) != r.convex);
    let reals = &star.reals;
    let n = reals.len();
    let is_cap = |k: usize| matches!(reals[k % n].2, NodeCorner::Cap(..));
    // An edge's class, and its side of the partner's cap where read: a
    // whole sector's, a half of this operand's rim's off the caps' line,
    // or a line's as the sweep split it at the node.
    // A line the sweep read lying in the partner's cap plane, where the
    // cap's side decides the class, is on the partner's bound: it is the
    // partner's trace there.
    let edge_class = |k: usize| -> Result<EdgeClass, BooleanError> {
        let (he, q, _) = reals[k % n];
        let rim_half = is_cap(k) || is_cap(k + n - 1);
        let line = line_cap(he);
        let cap = sector_cap(q)
            .or_else(|| if rim_half { own_rim_cap(q) } else { None })
            .or(match line {
                Some(Sign::Negative) => Some(true),
                Some(Sign::Positive) => Some(false),
                _ => None,
            });
        let w = wall_in(q);
        match cap {
            Some(c) => Ok(EdgeClass::Read(material(w, c), Some(c))),
            None if material(w, true) == material(w, false) => {
                Ok(EdgeClass::Read(material(w, true), None))
            }
            None if line == Some(Sign::Zero) => Ok(EdgeClass::On),
            None => Err(unbuilt(super::NodeWhy::EdgesInOneSector(operand))),
        }
    };
    let moved = |inside: bool| match operand {
        Operand::A => inside != agree,
        Operand::B => inside,
    };
    // The corners cross the four rays once in all, each at least those
    // between its two edges' sectors; with the edges in more than one
    // sector those make the four, so a corner between two edges in one
    // sector crosses none. With every edge in one sector (a rimless site:
    // a rim's halves leave opposite) which corner crosses all four is not
    // read.
    if reals.iter().all(|r| r.1 == reals[0].1) {
        return Err(unbuilt(super::NodeWhy::EdgesInOneSector(operand)));
    }
    let mut items: Vec<(FanEntry, Option<(NodeGerm, crate::entity::FaceKey)>)> = Vec::new();
    // The entries of edges on the partner's bound, classed once their
    // neighbours are.
    let mut on = Vec::new();
    let mut ray_seen = [false; 4];
    let mut pending = None;
    for (k, &(he, q, corner)) in reals.iter().enumerate() {
        let next = reals[(k + 1) % n].1;
        let entry = |real: bool, inside: bool| FanEntry {
            he,
            real,
            inside,
            moved: moved(inside),
            on: false,
        };
        let here = edge_class(k)?;
        if here == EdgeClass::On {
            on.push(items.len());
        }
        let (inside, cap_here) = here.read();
        items.push((entry(true, inside), pending.take()));
        let there = edge_class(k + 1)?;
        let cap_next = there.read().1;
        let (on_here, on_next) = (here == EdgeClass::On, there == EdgeClass::On);
        match corner {
            NodeCorner::Cap(cap, _) => {
                let rim = star
                    .rim
                    .ok_or(invariant("a node site's cap stands at no rim"))?;
                let wall = rim.convex == agree;
                let into_cap = Some((NodeGerm::Trace(operand, q), cap));
                match partner {
                    None => items.push((entry(false, wall), into_cap)),
                    Some(_) => {
                        let (Some(c1), Some(c2)) = (cap_here, cap_next) else {
                            return Err(invariant("a rim's half has no side of the partner's cap"));
                        };
                        if c1 == c2 {
                            return Err(invariant(
                                "a rim's halves lie on one side of the partner's cap",
                            ));
                        }
                        items.push((entry(false, material(wall, c1)), into_cap));
                        items.push((
                            entry(false, material(wall, c2)),
                            Some((NodeGerm::CapLine, cap)),
                        ));
                    }
                }
                pending = Some((NodeGerm::Trace(operand, next), cap));
            }
            NodeCorner::Wall(face) => {
                let traced = |q: usize| Some((NodeGerm::Trace(other, q), face));
                if next == q {
                    // No ray between the two edges; the partner's rim
                    // passes between them where they lie on its cap's two
                    // sides.
                    if cap_here != cap_next || on_here || on_next {
                        pending = traced(q);
                    }
                    continue;
                }
                // The part of the edge's own sector past it, where the
                // partner's rim crosses between.
                let to = orbit_step(q, along);
                if sector_cap(q).is_none()
                    && (on_here || cap_here.is_some_and(|c| c != half_cap(to)))
                {
                    items.push((entry(false, material(wall_in(q), half_cap(to))), traced(q)));
                }
                let mut from = q;
                loop {
                    let to = orbit_step(from, along);
                    let ray = if along { from } else { to };
                    if core::mem::replace(&mut ray_seen[ray], true) {
                        return Err(invariant(
                            "a node site's orbit turns more than once through the node's sectors",
                        ));
                    }
                    let crossed = Some((NodeGerm::OnRay(ray), face));
                    if to == next {
                        // The next edge's sector up to it.
                        pending = crossed;
                        if sector_cap(to).is_none()
                            && (on_next || cap_next.is_some_and(|c| c != half_cap(from)))
                        {
                            items.push((
                                entry(false, material(wall_in(to), half_cap(from))),
                                crossed,
                            ));
                            pending = traced(to);
                        }
                        break;
                    }
                    match sector_cap(to) {
                        Some(c) => items.push((entry(false, material(wall_in(to), c)), crossed)),
                        None => {
                            let c = half_cap(from);
                            items.push((entry(false, material(wall_in(to), c)), crossed));
                            items.push((entry(false, material(wall_in(to), !c)), traced(to)));
                        }
                    }
                    from = to;
                }
            }
        }
    }
    if let Some(first) = items.first_mut() {
        first.1 = pending;
    }
    // Without a rim the orbit turns once through all four rays.
    if star.rim.is_none() && ray_seen.iter().any(|&seen| !seen) {
        return Err(invariant(
            "a node site with no rim does not turn through the node's four rays",
        ));
    }
    let m = items.len();
    // An edge on the partner's bound joins the inside run unless both its
    // neighbours lie outside (`sectors::fold_on_bound`); each neighbour is
    // a part of its sector on one side of the partner's cap.
    let code = |inside: bool| if inside { SideCode::In } else { SideCode::Out };
    for &k in &on {
        let (before, after) = (items[(k + m - 1) % m].0, items[(k + 1) % m].0);
        if on.contains(&((k + m - 1) % m)) || on.contains(&((k + 1) % m)) {
            return Err(invariant(
                "two edges of a node site on the partner's bound stand side by side",
            ));
        }
        let inside =
            super::sectors::fold_on_bound(code(before.inside), code(after.inside)) == SideCode::In;
        items[k].0.inside = inside;
        items[k].0.moved = moved(inside);
        items[k].0.on = true;
    }
    let mut germs = Vec::new();
    for k in 0..m {
        if items[(k + m - 1) % m].0.inside == items[k].0.inside {
            continue;
        }
        let Some((germ, face)) = items[k].1 else {
            return Err(invariant(
                "a node site's partner side changes where no face pair cuts",
            ));
        };
        if germs.iter().any(|g: &FanGerm| g.germ == germ) {
            return Err(invariant("a node site's star holds one germ twice"));
        }
        // A germ beside an edge on the partner's bound runs along it.
        let along = [k, (k + m - 1) % m]
            .into_iter()
            .find(|j| on.contains(j))
            .map(|j| items[j].0.he);
        germs.push(FanGerm {
            germ,
            before: k,
            face,
            along,
        });
    }
    Ok(Fan {
        entries: items.into_iter().map(|(e, _)| e).collect(),
        germs,
    })
}

/// **Whether `operand`'s face lies inside the partner's material in
/// sector `q` of a node.** `sectors` are the runs'
/// ([`node_run_sectors`]), where B's face is inside A's material; A's is
/// inside B's in the other two where the faces' outward normals are one
/// (`agree`), and in the runs' where they are opposed.
fn wall_inside(operand: Operand, q: usize, sectors: [usize; 2], agree: bool) -> bool {
    let in_run = sectors.contains(&q);
    match operand {
        Operand::A => in_run != agree,
        Operand::B => in_run,
    }
}

/// **The sectors a node's two runs lie in** ([`node_runs`]): the two
/// opposite sectors of B's face inside A's material, by index in the
/// rays' turn about the node's normal.
fn node_run_sectors<T: geom_core::Real>(
    node: &geom_brep::SectionNode<T>,
    a_along: bool,
) -> [usize; 2] {
    // An apex is the pierce's and never the node pass's (`NodePair::mints`).
    let above = |i: usize| {
        node.above_in(i)
            .unwrap_or_else(|| unreachable!("a node with runs is no cone's apex"))
    };
    let inside = |i: usize| (above(i) == geom_brep::PairSide::First) == a_along;
    let first = if inside(0) { 0 } else { 1 };
    [first, first + 2]
}

/// **A node's two runs**, each its start and end ray by index in the
/// rays' turn about the node's normal ([`geom_brep::SectionNode::ray_index`]):
/// the two opposite sectors of B's face inside A's material, where B
/// stands on the side of A that A's outward normal points away from
/// (`a_along`: A's outward normal is the node's normal), each starting
/// at its sector's bound counterclockwise of the other about B's outward
/// normal (`b_along`, likewise) and ending at the other.
pub(super) fn node_runs<T: geom_core::Real>(
    node: &geom_brep::SectionNode<T>,
    a_along: bool,
    b_along: bool,
) -> [(usize, usize); 2] {
    // Sector `i` runs counterclockwise about the node's normal from ray
    // `i` to ray `i + 1`.
    let run = |i: usize| {
        let (x, y) = (i, (i + 1) % 4);
        if b_along { (y, x) } else { (x, y) }
    };
    node_run_sectors(node, a_along).map(run)
}

/// A pierce [`faces_holding_pierce`] adds: its strut, its half of the
/// ring, and the margin that put the point on the face's plane, which
/// the ring's tie to the pierce it shares the point with cites.
#[derive(Debug)]
pub(super) struct HeldPierce<T: geom_core::Real> {
    /// The face of the piercing body the ring vertex is minted in.
    pub face: crate::entity::FaceKey,
    pub strut: BoolNullEdgeRecord<T>,
    pub plan: RingPlan<T>,
    pub on: geom_core::MarginDiag,
}

/// **A pierce point inside a face of the piercing body's own** that
/// does not bound the piercing vertex: an operand whose lumps touch,
/// one's edge lying in another's face, pierces the other operand's
/// face where that face crosses its own. The section of the two faces
/// passes the point, and the result holds one vertex there on both
/// lumps, so the face the point lies in takes a ring vertex at it: a
/// second pierce of the pierced face at the point, whose one Out run
/// is the half of the face above the pierced one. [`ring_groups`] puts
/// it in the pierce's ring, and the zips fuse it with the piercing
/// vertex through the ring's vertex.
///
/// Mints each such ring vertex and its run's strut in `piercing_body`
/// and returns them with the pierce's half of its ring. A plane face is
/// read where the point is on its plane or in band of it, a curved face
/// whose box `box_holds` says holds the point, where the point is not
/// definitely off its carrier. A curved face on the carrier of one of the
/// piercing vertex's own faces is passed over unread where that carrier
/// has one sheet at every point ([`one_sheeted`]): the two faces share the
/// sheet, on which a valid body never lets them overlap. On a carrier
/// that meets itself the face may hold the point on another sheet, so it
/// is read.
///
/// **Every pierce of `plans` is read ([`held_reads`]) before any is
/// minted ([`mint_held`])**. A minted ring vertex's strut stands in its
/// face as a ring, so a face holding two points, read at the second
/// after the first's mint, would read its trim unplaced. Two pierces of
/// one face at one point, a pose no row reaches, refuses
/// [`BooleanError::HeldPierceUnbuilt`]. The reads are one ladder, as
/// in the pierce pass this serves: a refusal of the whole query at any
/// face outranks every refusal kept at another, and a limit kept
/// anywhere outranks a reading kept in band anywhere
/// ([`Evidence`]); the order the faces are read in chooses only which
/// refusal of the outranking class is reported.
///
/// **On a curved face, or over one**, the run is the plane case's. Its
/// germs are the two faces' section's tangents at the point, `±n × n_p`
/// across their tangent planes, exact for every smooth pair as
/// [`pierce_germ_dir`] argues. Its half is charged for the curved face's
/// bend as a pierce sector's side is (`sectors::sagitta_charge`): what
/// the first order puts above the pierced face must stand off it past
/// the sagitta within the pierce's arm. [`BooleanError::HeldPierceUnbuilt`]
/// refuses before anything is written where a curved face's trim cannot
/// say whether it holds the point (nothing is guessed), and where both
/// faces are curved or the pierced face is a spline, poses no row
/// reaches.
///
/// # Errors
///
/// [`BooleanError::HeldPierceUnbuilt`] as above; a coincidence or an
/// escalation where the point's place on a face's carrier, its place in
/// a face, or the two faces' angle is in band;
/// [`BooleanError::CurvedSectorSideUnsupported`], or an escalation of
/// [`super::BooleanDecision::PierceCurvature`], where the bends' charge
/// does not clear the band; and
/// [`BooleanError::ClassificationInvariant`] where a face holding the
/// point lies in the pierced face's tangent plane, which a valid operand
/// cannot reach.
pub(super) fn faces_holding_pierce<T: Decide + crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    piercing_body: &mut Body<T>,
    pierced_body: &Body<T>,
    box_holds: &dyn Fn(crate::entity::FaceKey, geom_core::Point3<T>) -> bool,
    plans: &[&RingPlan<T>],
    band: Band,
    tol: Tol,
) -> Result<Vec<HeldPierce<T>>, BooleanError> {
    // Every face of every pierce is read before anything is written,
    // and each read is needed: a ladder no read answers, where a refusal
    // of the whole query (`BooleanError::refusal`'s `Aborts`) stops it
    // and every other refusal is kept until every later read is taken.
    let mut reads: Vec<HeldAt<T>> = Vec::new();
    let mut kept = Evidence::default();
    for (nth, plan) in plans.iter().copied().enumerate() {
        let held = held_reads(
            sections,
            &*piercing_body,
            pierced_body,
            box_holds,
            (nth, plan),
            band,
        )?;
        let climbed = climb_evidence(Answering::First, held, |read| {
            let (read, on) = match read {
                Ok(read) => read,
                Err(e) => return Rung::refused(e, BooleanError::refusal, core::convert::identity),
            };
            // Two pierces of one face at one point would mint two ring
            // vertices there. No row reaches the pose, so no answer here
            // is checked: it refuses, before anything is written.
            let earlier = reads.iter().filter(|(r, _)| r.face == read.face);
            let rung = match climb_evidence(Answering::First, earlier, |(earlier, _)| {
                Rung::of_asked(super::one_vertex_at(
                    super::BooleanOpsRead::OneVertex,
                    earlier.point,
                    read.point,
                    band,
                ))
            }) {
                Ok(_) => {
                    let kind =
                        |body: &Body<T>, face| body.proven_face(face).expect_described().kind();
                    let unbuilt = BooleanError::HeldPierceUnbuilt {
                        operand: read.piercing,
                        face: read.face,
                        pierced: read.pierced,
                        kind: kind(&*piercing_body, read.face),
                        pierced_kind: kind(pierced_body, read.pierced),
                        placed: true,
                    };
                    return Rung::refused(unbuilt, BooleanError::refusal, core::convert::identity);
                }
                Err(kept) => kept.into_rung().map_kept(BooleanError::from),
            };
            reads.push((read, on));
            rung
        });
        match climbed {
            Ok((_, definite)) => return Err(definite),
            Err(evidence) => kept = kept.then(evidence),
        }
    }
    if let Some(e) = kept.refusal() {
        return Err(e);
    }
    reads
        .into_iter()
        .map(|(read, on)| {
            let face = read.face;
            let (strut, plan) = mint_held(piercing_body, read, tol)?;
            Ok(HeldPierce {
                face,
                strut,
                plan,
                on,
            })
        })
        .collect()
}

/// What [`held_reads`] decided of one face holding one pierce point,
/// for [`mint_held`] to write.
struct HeldRead<T: geom_core::Real> {
    face: crate::entity::FaceKey,
    piercing: Operand,
    pierced: crate::entity::FaceKey,
    point: geom_core::Point3<T>,
    /// The pierced face's outward normal at the point, on the value
    /// channel.
    normal: Vec3<T::Value>,
    /// The run's start germ, the line `n × n_pierced` ([`Leaned`]); its
    /// end germ is that line reversed.
    dir: Leaned<T::Value>,
    arm: geom_core::Lever<T::Value>,
    cells: (
        (crate::entity::FaceKey, crate::entity::FaceKey),
        (super::Locus, super::Locus),
    ),
    /// The arcs the start germ and the end germ ride.
    branches: [SectionPick; 2],
}

/// A [`HeldRead`] and the reading that put the point in its face.
type HeldAt<T> = (HeldRead<T>, geom_core::MarginDiag);

/// [`held_reads`]' search.
const HELD_PIERCES: SearchSite = SearchSite::new(
    "bool_held_pierces",
    "the faces of the piercing body that hold a pierce point",
);

/// [`faces_holding_pierce`]'s reading of `plan`'s point against every
/// face of `piercing_body`, writing nothing: each face that holds the
/// point, with the reading that put it there, or that refuses. The outer
/// error is the plan's own.
fn held_reads<T: Decide + crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    piercing_body: &Body<T>,
    pierced_body: &Body<T>,
    box_holds: &dyn Fn(crate::entity::FaceKey, geom_core::Point3<T>) -> bool,
    (nth, plan): (usize, &RingPlan<T>),
    band: Band,
) -> Result<Vec<Result<HeldAt<T>, BooleanError>>, BooleanError> {
    let (p, piercing, pierced) = (plan.point, plan.piercing, plan.contact.face);
    // The pierce's own neighbourhood meters each reading: the shortest
    // arm its runs were ordered at, on the value channel, where the
    // pierced face's normal is and every reading below decides.
    let p_value = p.map(geom_core::Real::without_tangent);
    let arm = plan
        .runs
        .iter()
        .flat_map(|run| run.order.map(|(_, arm)| arm))
        .reduce(geom_core::Lever::min)
        .ok_or(BooleanError::ClassificationInvariant {
            what: "a pierce ring's pierce has no run",
        })?;
    let faces: Vec<_> = piercing_body.faces().map(|(k, _)| k).collect();
    let kind_of = |body: &Body<T>, face| body.proven_face(face).expect_described().kind();
    let unbuilt = |face, kind, placed| BooleanError::HeldPierceUnbuilt {
        operand: piercing,
        face,
        pierced,
        kind,
        pierced_kind: kind_of(pierced_body, pierced),
        placed,
    };
    // The faces the piercing vertex bounds hold the point on their
    // boundary, and are not read.
    let own: Vec<_> = piercing_body
        .vertex_orbit_linked(plan.contact.vertex)
        .into_iter()
        .map(|he| piercing_body.face_of_linked(he))
        .collect();
    let read_face = |face| -> Result<Option<HeldAt<T>>, BooleanError> {
        // The face's outward normal at the point, its bend there (`None`
        // on a plane), and the reading that puts the point on it.
        let (held_normal, held_lever, on) = match face_plane(piercing_body, face) {
            None => {
                // A curved face is read only where its box can hold the
                // point, as a plane is only where the point is on it.
                if !box_holds(face, p) {
                    return Ok(None);
                }
                // Off the carrier, the face holds nothing: decided first,
                // as the plane arm decides its plane first. A spline face
                // has no residual, and its trim is asked.
                let surface = piercing_body.proven_face(face).expect_described();
                let side = (!matches!(
                    surface.kind(),
                    geom::SurfaceKind::Nurbs | geom::SurfaceKind::Approx
                ))
                .then(|| {
                    geom_core::k_stats::decide_reported(
                        VertexGlueRead::HeldOnCurved,
                        Margin::of(geom_brep::implicit_residual(surface, p)),
                        band,
                    )
                    .map_err(BooleanError::from)
                });
                if matches!(side, Some(Ok(ref d)) if d.sign != Sign::Zero) {
                    return Ok(None);
                }
                let held_lever =
                    PierceLever::of(&surface.value_view(), p_value).within(arm.length());
                // A face on one of their carriers, of a kind with one sheet
                // at a point, is their sibling on that sheet, which a valid
                // body never lets overlap them: it holds the point outside.
                if one_sheeted(surface.kind())
                    && own
                        .iter()
                        .any(|&o| one_carrier(piercing_body, o, face, band))
                {
                    return Ok(None);
                }
                // Held where the residual above decided it (`Zero`, or in
                // band); a spline face's trim decides its own carrier.
                let placed = match &side {
                    Some(Ok(d)) => crate::contain::placement_on_carrier(
                        piercing_body,
                        face,
                        crate::held::Held::decided(p, d.margin),
                        band,
                    ),
                    Some(Err(_)) => crate::contain::placement_on_carrier(
                        piercing_body,
                        face,
                        crate::held::Held::in_band(p),
                        band,
                    ),
                    None => crate::contain::placement_unheld(piercing_body, face, p, band),
                };
                let (placement, _, _) =
                    placed.map_err(|e| super::reduce::esc(e, piercing, face))?;
                let kind = kind_of(piercing_body, face);
                match placement {
                    crate::contain::CurvedPlacement::Trim(Some(FaceContainment::In)) => {}
                    // Where the trim cannot say, nothing is guessed: the
                    // face may hold the point (D4).
                    crate::contain::CurvedPlacement::Trim(None) => {
                        return Err(unbuilt(face, kind, false));
                    }
                    // Off the face, or on its boundary, which the sweep's
                    // pierces and splits hold. OffCarrier → not held (the
                    // residual above decided `p` on the carrier).
                    crate::contain::CurvedPlacement::OffCarrier
                    | crate::contain::CurvedPlacement::Trim(Some(_)) => return Ok(None),
                }
                // A spline face read In has no residual to put the point on
                // its carrier, and no arm reads its normal: no operand
                // reaches it
                // (`work/splice/a-spline-wall-holding-a-pierce-point-has-no-operand-that-reaches-it.md`).
                let Some(side) = side else {
                    return Err(unbuilt(face, kind, true));
                };
                let normal = match crate::face_normal::face_outward_normal_at(
                    piercing_body,
                    face,
                    p,
                    band,
                ) {
                    Ok(Some(n)) => n.vec(),
                    Ok(None) => return Err(unbuilt(face, kind, true)),
                    Err(refusal) => {
                        return Err(BooleanError::of_pierced_normal(refusal, piercing, face));
                    }
                };
                (normal, Some(held_lever), side)
            }
            Some(plane) => {
                let side = geom_core::k_stats::decide_reported(
                    VertexFaceRead::Plane,
                    Margin::of(geom::plane_offset(plane.origin, plane.normal, p)),
                    band,
                )
                .map_err(|undecided| BooleanError::with_read(undecided, None));
                if matches!(side, Ok(ref d) if d.sign != Sign::Zero) {
                    return Ok(None);
                }
                // A plane the point is in band of matters only where the
                // point lies in the face. On the face's boundary the point
                // is a vertex or an edge of the piercing body: the sweep's
                // pierces and splits hold it.
                let held = match &side {
                    Ok(d) => crate::held::Held::decided(p, d.margin),
                    Err(_) => crate::held::Held::in_band(p),
                };
                let (at, _, _) =
                    crate::contain::placement_on_carrier(piercing_body, face, held, band)
                        .map_err(|e| super::reduce::esc(e, piercing, face))?;
                // OffCarrier → not held (the side above decided `p` on the plane).
                if at != crate::contain::CurvedPlacement::Trim(Some(FaceContainment::In)) {
                    return Ok(None);
                }
                (plane.normal, None, side)
            }
        };
        // The point lies in the face: its place on the face's carrier
        // in band is a coincidence, decided nowhere else.
        let on = on?.margin;
        // The bend the run is charged for: the curved face's of the two.
        // Both curved is a pose no row reaches: the Boolean refuses each
        // such pair before any pierce (a rod against a lying cylinder, a
        // coaxial ball or cone), so no answer here is checked, and it
        // refuses. A spline pierced face has no bend to read.
        let lever = match (held_lever, kind_of(pierced_body, pierced)) {
            (held, geom::SurfaceKind::Plane) => held,
            (None, geom::SurfaceKind::Nurbs | geom::SurfaceKind::Approx) => {
                return Err(unbuilt(face, geom::SurfaceKind::Plane, true));
            }
            (None, _) => Some(
                PierceLever::of(
                    &pierced_body
                        .proven_face(pierced)
                        .expect_described()
                        .value_view(),
                    p_value,
                )
                .within(arm.length()),
            ),
            (Some(_), _) => return Err(unbuilt(face, kind_of(piercing_body, face), true)),
        };
        let int = held_normal
            .map(geom_core::Real::without_tangent)
            .cross(plan.normal);
        match decide(
            VertexGlueRead::GermLine,
            Margin::levered(int.norm(), arm),
            band,
        ) {
            Ok(Sign::Positive) => {}
            Ok(_) => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a pierce point lies inside a face of the piercing operand in the \
                           pierced face's tangent plane",
                });
            }
            Err(undecided) => return Err(undecided.into()),
        }
        // **The run's half, charged for the bend.** The face's half
        // above the pierced face leaves it at the sine `|n × n_pierced|`
        // along the face's direction across the section. Past the curved
        // face's sagitta, `l²/ρ` at `l` (`sectors::sagitta_charge`
        // carries why without the ½), it stands at least `sin·l − l²/ρ`
        // off the pierced face: the charge, read where it peaks within
        // the pierce's arm. Two planes have no bend, and are not charged.
        // The normal doors refuse the points with no bend radius (a
        // cone's apex, a degenerate torus) before this reads one.
        if let Some(lever) = lever {
            let decided = crate::validate::decide_reported(
                VertexGlueRead::HeldPierceCurved,
                Margin::held(super::sectors::sagitta_charge(
                    int.norm(),
                    lever,
                    arm.length(),
                ))
                .lower_bound(),
                band,
            )?;
            if let Some(refused) = geom_brep::recourse::Refused::of(decided, band) {
                return Err(BooleanError::CurvedSectorSideUnsupported { verdict: refused });
            }
        }
        // The face's one run is its half above the pierced face, from
        // the germ `n × n_pierced` round to its opposite, as a sector's
        // transitions read (`pierce_germ_dir`).
        let cells = match piercing {
            Operand::A => (
                (face, pierced),
                (super::Locus::InFace(face), super::Locus::InFace(pierced)),
            ),
            Operand::B => (
                (pierced, face),
                (super::Locus::InFace(pierced), super::Locus::InFace(face)),
            ),
        };
        let branch = germ_branch(
            sections,
            (piercing_body, pierced_body),
            piercing,
            cells,
            (p, int),
            band,
        )?;
        let read = HeldRead {
            face,
            piercing,
            pierced,
            point: p,
            normal: plan.normal,
            dir: Leaned::of_line(int),
            arm,
            cells,
            branches: [branch; 2],
        };
        Ok(Some((read, on)))
    };
    mark_search(HELD_PIERCES);
    Ok(faces
        .into_iter()
        .enumerate()
        .filter(|(_, face)| !own.contains(face))
        .filter_map(|(at, face)| {
            read_candidate(HELD_PIERCES, [nth, at], || {
                let read = read_face(face).transpose();
                let named = match &read {
                    None => CandidateRead::Clear,
                    Some(Ok(_)) => CandidateRead::Stands,
                    Some(Err(_)) => CandidateRead::Unread,
                };
                (named, read)
            })
        })
        .collect())
}

/// **Mints a joint of two faces' section** ([`geom_brep::SectionJoint`])
/// that lies inside both, where their outward normals are `normals`: a
/// ring vertex in each, as a node's is
/// ([`mint_node`]), with one run, its germs leaving the joint along the
/// section's two arc ends there, `ends`. The faces cross at the joint, so
/// the section leaves it along the cross of their outward normals and
/// against it, and B's face lies in A's material on one side: the run is
/// B's face's half there, from the germ along `n_a × n_b` round to its
/// opposite.
///
/// # Errors
///
/// An escalation where the section's direction is not decided along the
/// normals' cross; a desync where it is decided across.
pub(super) fn mint_joint<T: Decide + crate::props::AtRestPolicy>(
    (a, b): (&mut Body<T>, &mut Body<T>),
    (fa, fb): (crate::entity::FaceKey, crate::entity::FaceKey),
    (point, ends): (Point3<T>, &geom_brep::JoinedEnds<T>),
    [n_a, normal]: [Vec3<T::Value>; 2],
    arm: geom_core::Lever<T>,
    band: Band,
    tol: Tol,
) -> Result<NodeOut<T>, BooleanError> {
    let line = n_a.cross(normal);
    let arm = arm.projected();
    let along = Margin::levered(
        line.dot(ends.dir.map(geom_core::Real::without_tangent)),
        arm,
    );
    let [first, second] = ends.ends.map(|(k, _)| SectionPick::Component(k));
    let branches = match decide(VertexGlueRead::GermLine, along, band)? {
        Sign::Positive => [first, second],
        Sign::Negative => [second, first],
        Sign::Zero => {
            return Err(BooleanError::ClassificationInvariant {
                what: "a section leaves a joint across its two faces' line",
            });
        }
    };
    let (strut, plan) = mint_held(
        a,
        HeldRead {
            face: fa,
            piercing: Operand::A,
            pierced: fb,
            point,
            normal,
            dir: Leaned::of_line(line),
            arm,
            cells: (
                (fa, fb),
                (super::Locus::InFace(fa), super::Locus::InFace(fb)),
            ),
            branches,
        },
        tol,
    )?;
    let ring = mint_ring(b, &[&plan], band, tol)?;
    let mut edges = vec![strut];
    edges.extend(ring.edges);
    Ok(NodeOut {
        edges,
        pairs: ring.pairs,
        ring: Some(ring.ring),
        classes: Vec::new(),
    })
}

/// Mints [`HeldRead`]'s ring vertex in its face and its run's strut,
/// and returns them with the pierce's half of its ring.
fn mint_held<T: Decide + crate::props::AtRestPolicy>(
    piercing_body: &mut Body<T>,
    read: HeldRead<T>,
    tol: Tol,
) -> Result<(BoolNullEdgeRecord<T>, RingPlan<T>), BooleanError> {
    let HeldRead {
        face,
        piercing,
        pierced,
        point,
        normal,
        dir: line,
        arm,
        cells,
        branches: [start, end],
    } = read;
    let (w, ring_loop) = ring_vertex_in(piercing_body, face, point, tol)?;
    let germs: (Germ<T>, Germ<T>) = ((cells, line, start), (cells, line.reversed(), end));
    // One run, its strut the ring vertex's lone one, `he_plus` facing
    // its start.
    let lone = [crate::star::RingStrut {
        run: 0,
        parent: None,
        plus_faces_start: true,
    }];
    let mut minted = None;
    crate::star::hang_ring(
        piercing_body,
        (w, ring_loop),
        &lone,
        NewVertexSide::Above,
        |_, mint| {
            minted = Some(mint);
            Ok::<_, BooleanError>(())
        },
    )?;
    let Some(mint) = minted else {
        unreachable!("hang_ring mints each strut of its tree")
    };
    let (created, [start_he, end_he]) = (mint.created, mint.halves);
    let rec = BoolNullEdgeRecord {
        operand: piercing,
        at_vertex: w,
        edge: created.edge,
        attr: mint.attr,
        dangling: true,
        germs: [half_germ(start_he, germs.0), half_germ(end_he, germs.1)],
    };
    let plan = RingPlan {
        contact: VfContact {
            vertex: w,
            face: pierced,
        },
        piercing,
        point,
        normal,
        strut_side: NewVertexSide::Below,
        runs: vec![PlannedRun {
            edge: created.edge,
            germs,
            order: [(line, arm), (line.reversed(), arm)],
            bends: [None, None],
        }],
    };
    Ok((rec, plan))
}

/// Whether every carrier of `kind` has one sheet at each of its points, so
/// that two faces on one carrier which both hold a point overlap there.
const fn one_sheeted(kind: geom::SurfaceKind) -> bool {
    use geom::SurfaceKind as K;
    match kind {
        // Each is embedded; a torus of this kind is a ring's, whose tube
        // stays off the axis.
        K::Plane | K::Cylinder | K::EllipticCylinder | K::Sphere | K::Spheroid | K::Torus => true,
        // The double cone, whose two nappes meet at the apex.
        K::Cone => false,
        // A horn's two ends meet at its one apex, and the kind does not say
        // which of its sheets are horns.
        K::Spindle => false,
        // A net may cross itself anywhere, and nothing reads whether one
        // does.
        K::Nurbs | K::Approx => false,
    }
}

/// Whether faces `a` and `b` of `body` lie on one carrier, as the
/// face-pair door decides it ([`super::carrier_pair::carrier_pair_decided`]).
/// Anything it does not decide one (undecided, a kind it has no
/// description of, an extent that does not read) is `false`, which reads
/// the face rather than passing it over.
fn one_carrier<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    a: crate::entity::FaceKey,
    b: crate::entity::FaceKey,
    band: Band,
) -> bool {
    matches!(
        super::carrier_pair::carrier_pair_decided(body, a, body, b, band),
        Ok(Ok(super::carrier_pair::PairVerdict::One(_)))
    )
}

/// **The germs' order round the ring vertex**: indices into `germs`
/// (each a direction and its arm, a run's two germs at `2r` and
/// `2r + 1`), clockwise about the pierced face's outward `normal` from
/// `germs[0]`: the star's one order ([`crate::star::germ_order`]), with
/// the ring's two tie rules.
///
/// Two germs along one direction, decided so, are ordered by the rule
/// for their tie:
///
/// - of one pierce, by how their sections curve off it in the face
///   (`curving`, the sign of a [`Turn`]; `None` where it reads nothing,
///   which refuses as the first-order tie);
/// - of different pierces (`member`), two cones touching along a ray in
///   the face: each cone's run keeps its own side of the ray, so the two
///   take the order in which their runs' chords nest
///   ([`tie_breaks_after`]). A third germ on that ray has no such order,
///   and refuses [`BooleanError::PinchRaysInAFace`] (`site`: the
///   piercing operand and the face).
///
/// Any other reading that does not decide refuses; nothing orders the
/// germs otherwise. Beside the order it returns each tie of different
/// pierces, the germ first clockwise first.
fn germ_order<T: Decide>(
    germs: &[(Leaned<T>, geom_core::Lever<T>)],
    member: &[usize],
    normal: Vec3<T>,
    site: (Operand, crate::entity::FaceKey),
    curving: impl Fn(Turn, geom_core::Lever<T>) -> Result<Option<Sign>, BooleanError>,
    band: Band,
) -> Result<(Vec<usize>, Vec<[usize; 2]>), BooleanError> {
    // The ties of different pierces: a germ in a second one puts three
    // on one ray.
    let mut ties: Vec<[usize; 2]> = Vec::new();
    // Of germs `i` and `j` along one direction, whether `i` comes after
    // `j` clockwise.
    let after = |i: usize, j: usize, line: &crate::star::OneLine| -> Result<bool, BooleanError> {
        if member[i] != member[j] {
            if ties.iter().flatten().any(|&k| k == i || k == j) {
                return Err(BooleanError::PinchRaysInAFace {
                    operand: site.0,
                    face: site.1,
                });
            }
            ties.push([i, j]);
            return tie_breaks_after(germs, (i, j), normal, band);
        }
        let bends = curving(Turn { from: j, to: i }, germs[i].1.min(germs[j].1));
        let turn = line.ordered_by(bends, BooleanError::from)?;
        Ok(turn == geom_core::NonzeroSign::Negative)
    };
    let pair = |i: usize, j: usize, arm| {
        if member[i] == member[j] {
            curving(Turn { from: i, to: j }, arm)
        } else {
            Ok(None)
        }
    };
    let order = crate::star::germ_order(
        germs,
        normal,
        crate::star::Ties { along: after, pair },
        BooleanError::from,
        band,
    )?;
    // A tie's two germs stand next to each other round the vertex.
    let mut at = vec![0; order.len()];
    for (p, &g) in order.iter().enumerate() {
        at[g] = p;
    }
    let next = |k: usize, l: usize| (at[k] + 1) % order.len() == at[l];
    let ties = ties
        .into_iter()
        .map(|[i, j]| match (next(i, j), next(j, i)) {
            (true, _) => Ok([i, j]),
            (_, true) => Ok([j, i]),
            _ => Err(BooleanError::ClassificationInvariant {
                what: "a tie's two germs do not stand next to each other round the ring vertex",
            }),
        })
        .collect::<Result<_, _>>()?;
    Ok((order, ties))
}

/// Two germs along one direction, `to` read turned from `from` one
/// order down: `Positive` where `to` curves counterclockwise of `from`
/// about the pierced face's normal ([`geom_brep::tied_germ_turn`]'s
/// germ 0 and germ 1).
#[derive(Clone, Copy, Debug)]
struct Turn {
    from: usize,
    to: usize,
}

/// Of two germs `i` and `j` along one direction, whether `i` comes
/// after `j` clockwise: where `i`'s partner (the other germ of its run)
/// lies nearer clockwise from the shared direction than `j`'s. Then
/// `i`'s chord nests inside `j`'s; the other order would cross them.
fn tie_breaks_after<T: Decide>(
    germs: &[(Leaned<T>, geom_core::Lever<T>)],
    (i, j): (usize, usize),
    normal: Vec3<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    let (at, at_arm) = germs[i];
    let ((pi, pi_arm), (pj, pj_arm)) = (germs[i ^ 1], germs[j ^ 1]);
    let arm = at_arm.min(pi_arm).min(pj_arm);
    super::insert::strut_order((at, arm), normal, (pi, pj), arm, || Ok(None), band)
}

/// **The refusal of a flat sector whose pair the glue door did not
/// glue.** Carrier identity is the glue door's alone, so the sector lies
/// on the pierced face's plane by its bounds' first-order ties alone, and
/// refuses on the steeper one's ([`super::unglued_corner`]): the reading
/// a smaller tolerance reads off the plane first, and the sector with it.
/// A conic bound whose bend read no side carries no first-order reading;
/// where neither bound does, the refusal is the bend's.
///
/// C8: a CURVED on-carrier sector is opened by the glue door's verdict
/// and by nothing else. A tangency the witness lane verifies is glued
/// and lumps by its curving, so what reaches here unglued lies outside
/// the lane (a torus, a cone, a spline), or is a pair whose reading the
/// door swallowed: an in-band tangency surfaces here, not as its
/// escalation (filed:
/// `work/contacthold/the-glue-doors-tangency-swallows-its-escalations.md`).
/// An unglued PLANAR sector on a curved pierced face would be a plane
/// tangent to the curved face with a bound leaving along it, and no
/// public operand reaches that: the crossing layer refuses the bound's
/// tangent touch first (a prism tangent to a cylinder along a ruling
/// refuses `CurvedPierceUnsupported` there, in both operand orders).
/// The guard keeps this door for that state all the same.
fn unglued_flat_sector<T: Decide>(
    (piercing_body, piercing, s): (&Body<T>, Operand, &BoolSector<T>),
    (pierced_op, pierced, pierced_kind): (Operand, crate::entity::FaceKey, geom::SurfaceKind),
    ties: [EntryTie; 2],
    band: Band,
) -> BooleanError {
    use crate::bound_side::FaceShape;
    if s.bend.shape() != FaceShape::Plane {
        return BooleanError::CurvedBooleanUnsupported {
            operand: piercing,
            face: s.face,
            kind: piercing_body.proven_face(s.face).expect_described().kind(),
        };
    }
    if FaceShape::of_kind(pierced_kind) != FaceShape::Plane {
        return BooleanError::CurvedBooleanUnsupported {
            operand: pierced_op,
            face: pierced,
            kind: pierced_kind,
        };
    }
    let on = match ties {
        // Not the measured one of the two, whose margin a tolerance would
        // move: the recorded bound is on the face at any tolerance.
        [EntryTie::Recorded, _] | [_, EntryTie::Recorded] => super::CornerOn::Recorded,
        [EntryTie::Tie(a), EntryTie::Tie(b)] => {
            super::CornerOn::Tie(if a.decided.margin.binds_before(b.decided.margin) {
                b
            } else {
                a
            })
        }
        [EntryTie::Tie(tie), EntryTie::Bend(_)] | [EntryTie::Bend(_), EntryTie::Tie(tie)] => {
            super::CornerOn::Tie(tie)
        }
        [EntryTie::Bend(asked), EntryTie::Bend(_)] => return asked.raise(),
    };
    super::unglued_corner(on, (piercing, s.face, pierced), band)
}

/// On-edge resolution (module docs; the deliberate divergence), after
/// Delta 2's lumps.
///
/// An edge entry's On is a real one for a LINE edge: its far vertex is
/// within the band of the plane (`pierce_side`, `BoundSupport::Chord`), so the
/// edge lies in it to the tolerance and the resolution is ε-true of it.
/// A conic edge's On against a plane is as real: its height bound over
/// the whole arc reads within the band (`BoundSupport::Conic`,
/// `crate::bound_side::Tie::descend`); a tie whose bend reads no side is lumped or
/// refuses before this runs. Against a curved face it is a first-order
/// tie
/// (`work/tang/conic-ties-outside-the-vertex-on-face-pass-still-read-first-order.md`).
/// An arc of a corner is on one side or the other, and is never On.
fn resolve_on_entries(entries: &mut [Entry]) -> Result<(), BooleanError> {
    let n = entries.len();
    for k in 0..n {
        if entries[k].class == SideCode::On && entries[(k + 1) % n].class == SideCode::On {
            return Err(BooleanError::ClassificationInvariant {
                what: "consecutive On entries after Eq. 15.3 lumping",
            });
        }
    }
    for k in 0..n {
        if entries[k].class == SideCode::On {
            let (before, after) = (entries[(k + n - 1) % n].class, entries[(k + 1) % n].class);
            entries[k].class = super::sectors::fold_on_bound(before, after);
        }
    }
    Ok(())
}

/// The germ direction at a pierce-site transition: the star's one germ
/// rule ([`crate::star::germ_line`]) for the transition sector's face
/// plane against the pierced face's TANGENT plane at the pierce point,
/// signed by which of the sector's bounds lies Out ([`CutEnd`], the
/// transition's codes), with its lean `|n_s × n_p|` ([`Leaned`]).
///
/// **Why the tangent plane is the exact datum, not an approximation of
/// one.** A germ direction is the initial direction of the curve along
/// which the two faces meet, taken AT `p`. That curve is the section of
/// the sector's carrier with the pierced carrier, and the tangent of a
/// section conic at a point on it is the intersection LINE of the two
/// surfaces' tangent planes there — a first-order statement about a
/// first-order object, exact for every smooth pair, not a linearization
/// with an error term. A plane is its own tangent plane everywhere, so
/// the planar lane is the special case where `pierced_normal` happens
/// not to vary with `p`; substituting the per-point normal computes the
/// same cross product on a curved carrier and gets the section's
/// tangent rather than a chord.
///
/// Both normals arrive outward already (S10) — `s.normal` from
/// `crate::sector_face::resolve`, `pierced_normal` from the one door
/// ([`crate::face_normal`]) — and the sign above reads them as such, so
/// neither is multiplied again here.
pub(super) fn pierce_germ_dir<T: geom_brep::ScalarLanes>(
    s: &super::sectors::BoolSector<T>,
    pierced_normal: geom_core::Vec3<T::Value>,
    out: CutEnd,
    band: Band,
) -> Result<Leaned<T::Value>, BooleanError> {
    let line = crate::star::germ_line(
        VertexGlueRead::PierceGermLine,
        s.tangent().projected().vec(),
        pierced_normal,
        out,
        s.span().projected(),
        band,
    )
    .map_err(|fault| match fault {
        crate::star::GermLineFault::Coplanar => BooleanError::ClassificationInvariant {
            what: "pierce transition on a coplanar sector",
        },
        crate::star::GermLineFault::Undecided(why) => why.into(),
    })?;
    // The germ is the transition's (`out`), not a membership reading: a
    // bound read by its departure can stand on the side its direction
    // does not.
    Ok(line)
}

/// **A pierce's germ at a cone's apex**: the ruling that the pierced face's
/// plane through the pierce point `p` cuts the cone face in
/// ([`crate::chord_join::apex_section_ruling`], the trace the split reads its
/// apex germs by) and that the cone's sweep crosses the plane at the way this
/// crossing does, `out` saying which. Round the cone the plane is crossed
/// outward at the one ruling and inward at the other, so that tells them apart
/// however far the corner turns.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where the reading escalates;
/// [`BooleanError::ApexSection`] where the table and the walk disagree
/// on the apex, the split's rating of the same reading
/// ([`crate::SplitReduceError::ApexSection`]).
fn pierce_apex_germ<T: geom_brep::ScalarLanes>(
    (piercing_body, operand): (&Body<T>, Operand),
    (vertex, s, apex): (VertexKey, &BoolSector<T>, &crate::sector_face::ConeApex<T>),
    (p, n_pierced): (geom_core::Point3<T>, OutwardNormal<T>),
    out: CutEnd,
    band: Band,
) -> Result<Vec3<T>, BooleanError> {
    use crate::chord_join::ApexRulingFault;
    // The outward normal is a pure number: its length is levered by the
    // sector's arm, the reach its plane is read over.
    let normal = geom_core::UnitVec3::levered(
        n_pierced.vec(),
        VertexGlueUnraisedRead::PierceApexPlane,
        band,
        s.arm,
    )
    .map_err(|_| BooleanError::ClassificationInvariant {
        what: "a pierced face's outward normal is not a unit direction",
    })?;
    crate::chord_join::apex_section_ruling(
        piercing_body,
        band,
        (p, normal),
        (s.face, vertex),
        apex,
        // The side that the sweep goes to past the ruling.
        (s.end, |ruling| {
            let on = apex.normal_along(ruling).vec().cross(ruling);
            let rises = on.dot(normal.get());
            match out {
                CutEnd::End => rises,
                CutEnd::Start => -rises,
            }
        }),
        s.arm,
    )
    .map_err(|fault| match fault {
        ApexRulingFault::Escalated(_) => super::refusal_routes::AskedReading::held(
            super::refusal_routes::AskedReading::of_apex_ruling(&fault),
        ),
        ApexRulingFault::Disagrees(reading) => BooleanError::ApexSection {
            operand,
            face: s.face,
            reading,
        },
    })
}

/// **Whether the face pair `(a, b)`'s held section is the two
/// generators a plane through a cone's apex cuts**
/// ([`geom_brep::PlaneConeSection::ApexLinePair`]), the one plane × cone
/// pose that may list its apex as a node: it does where the region the
/// pair is read over holds the apex, and lists the two generators cut
/// with no node where that region stands clear of it (a frustum's virtual
/// apex). Its callers read which from the section's nodes
/// ([`super::node::apex_node`]).
///
/// Only a plane and a cone are asked for their section: a pair of two
/// spline walls, or of one and an implicit partner, is held unread, and its
/// reading is a march that answers nothing here.
pub(super) fn apex_line_pair<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (a, b): super::node::FacePair<'_, T>,
) -> bool {
    super::join::plane_and_cone(a, b)
        && matches!(
            sections.held(a, b),
            Some(Ok(section)) if matches!(
                section.pose(),
                geom_brep::PairPose::PlaneCone(pose)
                    if matches!(pose.section(), geom_brep::PlaneConeSection::ApexLinePair { .. })
            )
        )
}

/// A germ's direction with its lean, and its arm, as [`germ_order`]
/// orders it: on the value channel.
type OrderedGerm<T> = (
    Leaned<<T as geom_core::Real>::Value>,
    geom_core::Lever<<T as geom_core::Real>::Value>,
);

/// A pierce germ as a run reads it: `(A face, B face)` and
/// `(A locus, B locus)`, then its direction and its branch.
type Germ<T> = (
    (
        (crate::entity::FaceKey, crate::entity::FaceKey),
        (super::Locus, super::Locus),
    ),
    super::sectors::Leaned<<T as geom_core::Real>::Value>,
    SectionPick,
);

/// A pierce germ's branch ([`super::join::germ_branch`]), read at the
/// pierce point and the direction the germ leaves it in, `at`, with the
/// piercing and pierced bodies in that order.
fn germ_branch<T: crate::props::AtRestPolicy>(
    sections: &super::section_table::SectionTable<T>,
    (piercing_body, pierced_body): (&Body<T>, &Body<T>),
    piercing: Operand,
    (faces, loci): (
        (crate::entity::FaceKey, crate::entity::FaceKey),
        (super::Locus, super::Locus),
    ),
    at: (geom_core::Point3<T>, Vec3<T::Value>),
    band: Band,
) -> Result<SectionPick, BooleanError> {
    let (a, b) = match piercing {
        Operand::A => (piercing_body, pierced_body),
        Operand::B => (pierced_body, piercing_body),
    };
    super::join::germ_branch(sections, (a, faces.0), (b, faces.1), loci, at, band)
}

/// A germ as the join reads it: its unit direction alone. Its lean
/// stays here, since the join's readings of it (`GermJoinRead::Facing`
/// against a chord along its own line, `GermJoinRead::FootHeading` and
/// `GermJoinRead::EdgeHeading` against its carrier's tangent) decide at
/// their full magnitude, the chord's length or the carrier's scale: a
/// face line's turn `α` (up to `δ / sin φ`) moves them by `α²/2` of it,
/// not by `α`.
fn half_germ<T: geom_core::Real>(
    he: HalfEdgeKey,
    ((faces, loci), line, branch): Germ<T>,
) -> super::HalfGerm<T> {
    super::HalfGerm {
        he,
        a_face: faces.0,
        b_face: faces.1,
        a_locus: loci.0,
        b_locus: loci.1,
        dir: line.dir,
        branch,
    }
}

/// The pierce's runs ([`crate::star::runs`]) are its Out entries.
impl crate::star::Member for Entry {
    fn he(&self) -> HalfEdgeKey {
        self.he
    }
    fn real(&self) -> bool {
        self.at.edge().is_some()
    }
    fn moved(&self) -> bool {
        self.class == SideCode::Out
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    /// **A partner's answer that changes turns a verdict**, whichever two
    /// it changes between: no name comes or goes.
    #[test]
    fn a_partners_answer_that_changes_is_a_turn() {
        use super::{AlongFace, PartnerRead, PartnerSaid, Sign};
        let mut all = vec![PartnerSaid {
            read: PartnerRead::Across,
            side: Sign::Zero,
        }];
        for side in [Sign::Positive, Sign::Negative] {
            all.extend([false, true].map(|along| PartnerSaid {
                read: PartnerRead::Side { along },
                side,
            }));
        }
        for side in [Sign::Positive, Sign::Negative, Sign::Zero] {
            let hows = [AlongFace::Curved, AlongFace::FaceOnFace, AlongFace::Flush];
            all.extend(hows.map(|how| PartnerSaid {
                read: PartnerRead::Along(how),
                side,
            }));
        }
        assert_eq!(geom_core::test_support::first_parting(&all), None);
    }

    use super::*;
    use crate::bound_side::BoundSideRead;
    use crate::link::LinkRead;

    /// [`germ_order`]'s order alone, for one pierce's germs.
    fn germ_order_only(
        germs: &[(Leaned<f64>, geom_core::Lever<f64>)],
        member: &[usize],
        normal: Vec3<f64>,
        site: (Operand, crate::entity::FaceKey),
        band: Band,
    ) -> Result<Vec<usize>, BooleanError> {
        germ_order(germs, member, normal, site, |_, _| Ok(None), band).map(|(order, _)| order)
    }

    use SideCode::{In, On, Out};

    /// A pierce of `face` by `vertex` at `(x, 0, 0)`, with no runs: what
    /// [`ring_groups`] reads of a plan.
    fn plan_at(vertex: VertexKey, face: crate::entity::FaceKey, x: f64) -> RingPlan<f64> {
        RingPlan {
            contact: VfContact { vertex, face },
            piercing: Operand::A,
            point: geom_core::Point3::new(x, 0.0, 0.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            strut_side: NewVertexSide::Below,
            runs: Vec::new(),
        }
    }

    /// **The pierces of one face at one point are one class, tied by the
    /// pairs that joined it.** Three pierces of one face at the origin,
    /// a fourth of that face a unit away and a fifth of another face at
    /// the origin: classes {0, 1, 2}, {3}, {4} in first-member order,
    /// and two ties, 0–1 and 0–2, each with its margin; 1–2 joins
    /// nothing new and ties nothing. Red if a class compares only with
    /// its lead and records every Zero (three ties), or groups across
    /// faces. Two pierces of one face a band apart (halfway between the
    /// band's zero and its escalation) escalate `VertexOnVertex`.
    #[test]
    fn ring_groups_close_transitively_and_escalate_in_band() {
        let mut vertices: slotmap::SlotMap<VertexKey, ()> = slotmap::SlotMap::with_key();
        let mut faces: slotmap::SlotMap<crate::entity::FaceKey, ()> = slotmap::SlotMap::with_key();
        let v: Vec<VertexKey> = (0..6).map(|_| vertices.insert(())).collect();
        let (f, g) = (faces.insert(()), faces.insert(()));
        let band = Band::linear(Tol::witness()).unwrap();
        let plans = [
            plan_at(v[0], f, 0.0),
            plan_at(v[1], f, 0.0),
            plan_at(v[2], f, 0.0),
            plan_at(v[3], f, 1.0),
            plan_at(v[4], g, 0.0),
        ];
        let refs: Vec<&RingPlan<f64>> = plans.iter().collect();
        let (groups, ties) = ring_groups(&refs, band).unwrap();
        assert_eq!(groups, vec![vec![0, 1, 2], vec![3], vec![4]], "the classes");
        assert_eq!(
            ties.iter().map(|&(i, j, _)| (i, j)).collect::<Vec<_>>(),
            vec![(0, 1), (0, 2)],
            "the spanning ties"
        );
        // Halfway into the band, at whichever tolerance row runs.
        let gap = 0.5 * (band.zero() + band.escalate());
        let near = [plan_at(v[0], f, 0.0), plan_at(v[5], f, gap)];
        let refs: Vec<&RingPlan<f64>> = near.iter().collect();
        assert!(
            matches!(
                ring_groups(&refs, band),
                Err(BooleanError::Escalated(asked)) if matches!(asked.decision(), super::super::BooleanDecision::VertexOnVertex)
            ),
            "two pierces a band apart escalate"
        );
    }

    /// A vertex that pierces two faces is refused, naming both, on
    /// either operand; one that pierces a face and pairs is returned on
    /// its operand with its first pair; a vertex in several pairs and
    /// nowhere pierced is neither, nor are two operands' vertices that
    /// share a key.
    #[test]
    fn a_pierced_vertex_is_refused_at_a_second_pierce_and_returned_at_a_pair() {
        use super::super::VvContact;
        use crate::entity::FaceKey;
        let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
        let (v, w, x) = (
            VertexKey::from(key(1)),
            VertexKey::from(key(2)),
            VertexKey::from(key(3)),
        );
        let (f, g) = (FaceKey::from(key(4)), FaceKey::from(key(5)));
        let vf = |vertex, face| VfContact { vertex, face };
        let vv = |a, b| VvContact { a, b };
        let read = |c: &ReductionContacts| match pierced_and_paired(
            c,
            &Default::default(),
            [&Default::default(), &Default::default()],
            [&Body::<f64>::new(), &Body::<f64>::new()],
        )
        .map(|(r, _)| r)
        {
            Err(BooleanError::VertexReadTwice {
                operand,
                vertex,
                reads,
                ..
            }) => Err((operand, vertex, reads)),
            Ok(rereads) => Ok(rereads.into_iter().collect::<Vec<_>>()),
            Err(e) => panic!("{e:?}"),
        };
        let rows = [
            (
                "pierced twice by A",
                ReductionContacts::of_rows([
                    crate::Cited::new(
                        vf(v, f).cells(crate::boolean::Operand::A),
                        crate::Cites::decided(0),
                    ),
                    crate::Cited::new(
                        vf(w, f).cells(crate::boolean::Operand::A),
                        crate::Cites::decided(0),
                    ),
                    crate::Cited::new(
                        vf(v, g).cells(crate::boolean::Operand::A),
                        crate::Cites::decided(0),
                    ),
                ]),
                Err((
                    Operand::A,
                    v,
                    [SectorRead::Pierce(f), SectorRead::Pierce(g)],
                )),
            ),
            (
                "pierced and paired, B",
                ReductionContacts::of_rows([
                    crate::Cited::new(
                        vf(w, f).cells(crate::boolean::Operand::B),
                        crate::Cites::decided(0),
                    ),
                    crate::Cited::new(vv(x, v).cells(), crate::Cites::decided(0)),
                    crate::Cited::new(vv(v, w).cells(), crate::Cites::decided(0)),
                    crate::Cited::new(vv(x, w).cells(), crate::Cites::decided(0)),
                ]),
                Ok(vec![((Operand::B, w), SectorRead::Pair(v))]),
            ),
            (
                "paired twice",
                ReductionContacts::of_rows([
                    crate::Cited::new(vv(v, w).cells(), crate::Cites::decided(0)),
                    crate::Cited::new(vv(v, x).cells(), crate::Cites::decided(0)),
                    crate::Cited::new(vv(x, w).cells(), crate::Cites::decided(0)),
                ]),
                Ok(vec![]),
            ),
            (
                "one key on each operand, pierced by A's and paired by B's",
                ReductionContacts::of_rows([
                    crate::Cited::new(
                        vf(v, f).cells(crate::boolean::Operand::A),
                        crate::Cites::decided(0),
                    ),
                    crate::Cited::new(vv(w, v).cells(), crate::Cites::decided(0)),
                ]),
                Ok(vec![]),
            ),
        ];
        for (what, c, want) in rows {
            assert_eq!(read(&c), want, "{what}");
        }
    }

    /// An edge's entry; an `On` carries the Zero `on_margin` it read.
    fn entry(class: SideCode, on_margin: f64) -> Entry {
        Entry {
            he: HalfEdgeKey::default(),
            at: Place::Edge(0),
            class,
            tie: (class == On).then(|| {
                EntryTie::Tie(super::super::sectors::OnReading {
                    predicate: geom_brep::EntersRead::Enters.erased(),
                    decided: geom_core::Decided {
                        sign: geom_core::Sign::Zero,
                        margin: geom_core::MarginDiag::value(on_margin),
                        predicate: geom_brep::EntersRead::Enters.erased(),
                    },
                    by: crate::bound_side::TiedBy::Band,
                })
            }),
            lumped: false,
        }
    }

    /// **A tie the charge made is no first-order tie here.** Its bound's
    /// first order was decided off the pierced face's tangent plane, so:
    ///
    /// - a sector whose bounds tie on their charges is not flat, and
    ///   Delta 2 does not lump it ([`flat_ties`]); red if any tie counts;
    /// - the corners beside an edge tied on its charge take it off the plane,
    ///   and one tied at first order in it ([`edge_side`]); red if any tie counts.
    #[test]
    fn a_charge_tie_is_no_first_order_tie() {
        use crate::bound_side::TiedBy;
        let tie = |by| {
            EntryTie::Tie(super::super::sectors::OnReading {
                predicate: BoundSideRead::SectorSideCurved.erased(),
                decided: geom_core::Decided {
                    sign: geom_core::Sign::Zero,
                    margin: geom_core::MarginDiag::value(0.0),
                    predicate: BoundSideRead::SectorSideCurved.erased(),
                },
                by,
            })
        };
        let (first, charge) = (tie(TiedBy::Band), tie(TiedBy::Charge));
        assert!(
            flat_ties(Some(first), Some(first)).is_some(),
            "two first-order ties"
        );
        assert!(
            flat_ties(Some(charge), Some(charge)).is_none(),
            "two charge ties"
        );
        assert!(
            flat_ties(Some(first), Some(charge)).is_none(),
            "one charge tie"
        );
        for (tie, want) in [
            (None, EdgeSide::Off(Side::Above)),
            (Some(charge), EdgeSide::Off(Side::Above)),
            (Some(first), EdgeSide::Held(PlaneSide::Above)),
        ] {
            let edge = Entry {
                tie,
                ..entry(Out, 0.0)
            };
            assert_eq!(edge_side(edge), want);
        }
    }

    /// **An edge in the plane takes the side its neighbours say**: theirs where
    /// they agree, In where they part. Two beside each other have nothing that
    /// says it, and refuse.
    #[test]
    fn an_edge_on_the_face_folds_to_its_neighbours() {
        for (before, after, want) in [(Out, Out, Out), (In, In, In), (Out, In, In), (In, Out, In)] {
            let mut cycle = [before, On, after].map(|class| entry(class, 0.0));
            resolve_on_entries(&mut cycle).unwrap();
            assert_eq!(cycle[1].class, want, "{before:?}, {after:?}");
        }
        let mut two = [Out, On, On].map(|class| entry(class, 0.0));
        assert!(matches!(
            resolve_on_entries(&mut two),
            Err(BooleanError::ClassificationInvariant { .. })
        ));
    }

    /// **A partner's bounds are read over its offset from the touch
    /// point** (`vtxfac-partner-side-reads-a-partners-bounds-on-the-band-beside-its-tie`):
    /// a ball's face through the point (outward `+z`, radius `R`), and a
    /// partner `0.9·zero` off the point with a line edge up `+z` and a
    /// short line edge tied with the face at first order, its far vertex
    /// `0.5·zero` over the tangent plane, on a band with `K = 1.4`. The
    /// ball parts from the tied edge by `2·zero` at its reach: clear of
    /// `K·zero` on the band, by less than the residue and the offset
    /// beside it. On the band alone the edge leaves the face and the
    /// partner reads off it; over the offset the parting is the slack's
    /// tie, the edge's side unresolved, and the partner's side unread on
    /// the curved face.
    #[test]
    fn a_partners_descended_bound_is_read_over_its_offset() {
        use super::super::sectors::{BoolSector, BoundSupport, FaceBend, PierceLever};
        use crate::link::metric::Reading;
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Vec3};
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        let band = Band::new(zero, 1.4 * zero).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let z = Vec3::new(0.0, 0.0, 1.0);
        // The ball parts from the edge by `l²/2R` at its reach: `2·zero`.
        let radius = 2.5;
        let l = (4.0 * radius * zero).sqrt();
        let tied = Vec3::new(l, 0.0, 0.5 * zero);
        let partner = [BoolSector {
            carried: None,
            he: HalfEdgeKey::default(),
            start: z,
            end: tied.normalize(),
            start_reach: BoundSupport::Chord {
                base: o,
                far: o + z,
            },
            end_reach: BoundSupport::Chord {
                base: o,
                far: o + tied,
            },
            face: crate::entity::FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(0.0, -1.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(l),
            bend: FaceBend::Plane,
        }];
        let datum = PierceDatum {
            normal: OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
            bend: FaceBend::ball(z, radius),
            lever: PierceLever::Everywhere(radius),
        };
        let (plain, offset) = (Reading::plain(band), Reading::apart(band, 0.9 * zero));
        let edge = |rd| {
            super::super::sectors::pierce_side(
                partner[0].end,
                partner[0].end_reach,
                datum.normal,
                datum.bend,
                crate::bound_side::ChargeLever::Read(radius),
                rd,
            )
            .map(|(code, on)| (code, on.is_some()))
            .unwrap()
        };
        assert_eq!(
            edge(plain),
            (SideCode::Out, true),
            "tied at first order, the edge leaves the ball's face on the band"
        );
        assert_eq!(
            edge(offset).0,
            SideCode::On,
            "over the offset its parting is unresolved"
        );
        // The touch pass reads the partner about the touch point, `o`.
        let read = |off: f64| {
            let at = Partner {
                vertex: VertexKey::default(),
                at: o + Vec3::new(0.0, off, 0.0),
                sectors: partner.to_vec(),
            };
            partner_side(&at, o, datum, false, band).unwrap()
        };
        assert_eq!(
            read(0.0),
            PartnerRead::Side { along: false },
            "at the touch point, off the face"
        );
        assert_eq!(
            read(0.9 * zero),
            PartnerRead::Along(AlongFace::Curved),
            "off it by the offset, unread on the curved face"
        );
    }

    /// **A touching partner's side reads its conic bound by its bend.**
    /// The partner's corner lies in `y = 0` over the face `z = 0`: a line
    /// edge up `+z`, and a unit arc leaving along `+x`, tangent to the
    /// face, bending up. To first order the arc ties; read by its bend it
    /// is `Out`, as the line is, and the partner lies outside, on a ball
    /// as on a plane. On a hollow of its own radius the arc rides the
    /// face, and the partner's side is unread (`Along`, which refuses).
    #[test]
    fn a_touching_partner_reads_its_tangent_arc_by_its_bend() {
        use super::super::sectors::{
            BoolSector, BoundSupport, FaceBend, NO_CURVATURE, PierceLever,
        };
        use geom_brep::ConicBend;
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let arc = geom::Curve3::circle(o + z, x.cross(z), geom_core::Size::fixture(1.0), -z);
        let span = core::f64::consts::FRAC_PI_2;
        let extent = geom_brep::edge_extent_inf(&arc, 0.0, span);
        let bend = ConicBend::of(&arc, arc.deriv(0.0), arc.deriv2(0.0), span);
        let partner = [BoolSector {
            carried: None,
            he: HalfEdgeKey::default(),
            start: z,
            end: x,
            start_reach: BoundSupport::Chord {
                base: o,
                far: o + z,
            },
            end_reach: BoundSupport::Conic {
                extent,
                reach: geom_brep::LeverBounds::Exact(extent),
                bend,
                arc: crate::bound_side::ConicArc::on(&arc, 0.0, span),
            },
            face: crate::entity::FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(0.0, -1.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        }];
        let datum = |bend| PierceDatum {
            normal: OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
            bend,
            lever: PierceLever::Everywhere(NO_CURVATURE()),
        };
        let side =
            |bend| partner_side(&at_the_point(&partner), o, datum(bend), false, band).unwrap();
        let out = PartnerRead::Side { along: false };
        assert_eq!(
            side(FaceBend::Plane),
            out,
            "against a plane the arc reads its bend"
        );
        assert_eq!(
            side(FaceBend::ball(z, 1.0)),
            out,
            "against a ball the arc reads its bend past the ball's"
        );
        assert_eq!(
            side(FaceBend::ball(-z, 1.0)),
            PartnerRead::Along(AlongFace::Curved),
            "the arc rides a hollow of its own radius"
        );
    }

    /// **An in-band pierce germ line is the sector's tilt undecided**,
    /// not the kernel's: a transition sector reads it at least
    /// `(K − 2)·zero` (its vertices may stand off their face by up to
    /// the band), so a sector whose face parts from the pierced face by
    /// an in-band angle at its reach escalates as the corners' overlap,
    /// with its lever and the tolerance its margin gives.
    #[test]
    fn an_in_band_pierce_germ_line_is_the_sectors_tilt_undecided() {
        use super::super::sectors::{BoolSector, BoundSupport};
        use geom_brep::OutwardNormal;
        use geom_core::{KERNEL_DEFECT_ENDING, Point3, Vec3};
        // At the least ε only the tolerance its margin gives stands down.
        let offers = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "an_in_band_pierce_germ_line_is_the_sectors_tilt_undecided",
        );
        let band = Band::linear(Tol::witness()).unwrap();
        let mid = (band.zero() + band.escalate()) / 2.0;
        let o = Point3::new(0.0, 0.0, 0.0);
        let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let s = BoolSector {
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
            face: crate::entity::FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(0.0, 0.0, 1.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let err = pierce_germ_dir(
            &s,
            Vec3::new(mid.sin(), 0.0, mid.cos()),
            CutEnd::Start,
            band,
        )
        .expect_err("in band");
        assert!(
            matches!(
                err,
                BooleanError::Escalated(asked) if matches!(asked.decision(), super::super::BooleanDecision::Coincidence(
                        Coincide::Sectors,
                        DeclarationRead::Moot
                    ))
            ),
            "{err:?}"
        );
        let text = err.render(geom_brep::recourse::Reading::Build);
        assert!(!text.contains(KERNEL_DEFECT_ENDING), "{text}");
        assert_eq!(
            text.contains("tighten the tolerance below"),
            offers,
            "{text}"
        );
    }

    /// A convex corner of three faces with its tip at the origin, its
    /// material about `axis` (`±z`) within 45° of it, as its orbit's
    /// sectors (each face's corner swept counterclockwise about its
    /// outward normal), each edge a unit chord, half-edges keyed from
    /// `first`.
    /// A partner standing at the origin, the touch point.
    fn at_the_point(sectors: &[BoolSector<f64>]) -> Partner<f64> {
        Partner {
            vertex: VertexKey::default(),
            at: Point3::new(0.0, 0.0, 0.0),
            sectors: sectors.to_vec(),
        }
    }

    fn corner_about(axis: f64, first: u64) -> Vec<BoolSector<f64>> {
        use super::super::sectors::BoundSupport;
        let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
        let o = Point3::new(0.0, 0.0, 0.0);
        let rays: Vec<Vec3<f64>> = [0.0f64, 120.0, 240.0]
            .iter()
            .map(|d| {
                let t = d.to_radians();
                Vec3::new(t.cos(), axis * t.sin(), axis)
            })
            .collect();
        (0..3)
            .map(|k| {
                let (end, start) = (rays[k], rays[(k + 1) % 3]);
                BoolSector {
                    carried: None,
                    he: HalfEdgeKey::from(key(first + k as u64)),
                    start: start.normalize(),
                    end: end.normalize(),
                    start_reach: BoundSupport::Chord {
                        base: o,
                        far: o + start,
                    },
                    end_reach: BoundSupport::Chord {
                        base: o,
                        far: o + end,
                    },
                    face: crate::entity::FaceKey::from(key(100 + first + k as u64)),
                    at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                        start.cross(end).normalize(),
                        geom_brep::FaceSense::ALONG,
                    )),
                    arm: geom_core::test_support::fixture_lever(1.0),
                    bend: crate::bound_side::FaceBend::Plane,
                }
            })
            .collect()
    }

    /// An edge's sector at the origin, its end bound the edge, and the
    /// class [`cone_classes`] reads of that edge against `partners`.
    fn class_of_an_edge(
        dir: Vec3<f64>,
        reach: super::super::sectors::BoundSupport<f64>,
        partners: &[Partner<f64>],
        band: Band,
    ) -> Result<SideCode, EdgeInBand> {
        let lever = geom_core::test_support::fixture_lever(1.0);
        let own = [BoolSector {
            carried: None,
            he: HalfEdgeKey::from(slotmap::KeyData::from_ffi((1 << 32) | 1)),
            start: Vec3::new(0.0, 0.0, -1.0),
            end: dir.normalize(),
            start_reach: super::super::sectors::BoundSupport::straight_bisector(lever),
            end_reach: reach,
            face: crate::entity::FaceKey::default(),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(1.0, 0.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: lever,
            bend: crate::bound_side::FaceBend::Plane,
        }];
        let o = Point3::new(0.0, 0.0, 0.0);
        cone_classes(o, &own, &[own[0].he], (Operand::B, partners), None, band)
            .unwrap()
            .map(|classes| classes[0].1)
    }

    /// **An edge a curved partner bends away from is read by the partner's
    /// tangent plane, and the class is false.** A partner's corner, one of
    /// its faces on a convex ball of radius 1 m, and a straight edge 1 m
    /// long leaving `K·zero + 1.5·g` under that face's tangent plane: the
    /// ball falls away under it, so the edge's far end stands half a metre
    /// outside, and the class is `In`. It is false with the two vertices
    /// `g = 0.9·zero` apart and at one point alike: a sector's datum takes
    /// no curvature charge (`BoolSector::datum`), so a first-order side is
    /// the tangent's.
    /// `work/lever/the-bound-side-reading-takes-the-departure-record.md`
    /// turns both to `Out`, or to no class.
    #[test]
    fn an_edge_a_curved_partner_bends_away_from_is_read_by_its_tangent() {
        let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        let g = 0.9 * band.zero();
        let o = Point3::new(0.0, 0.0, 0.0);
        let mut corner = corner_about(1.0, 10);
        let n = corner[0].tangent().vec();
        corner[0].bend = crate::bound_side::FaceBend::ball(n, 1.0);
        let mid = corner[0].middle().normalize();
        let d = mid - n * (band.escalate() + 1.5 * g);
        let ball = o - n;
        let edge = super::super::sectors::BoundSupport::Chord {
            base: o,
            far: o + d,
        };
        for apart in [g, 0.0] {
            let at = o + mid * apart;
            assert!(
                (o + d - ball).norm() > 1.4,
                "its far end is outside the ball"
            );
            let partner = Partner {
                at,
                ..at_the_point(&corner)
            };
            let got = class_of_an_edge(d, edge, &[partner], band);
            assert_eq!(got.ok(), Some(In), "the vertices {apart:e} apart");
        }
    }

    /// **An arc bending under a plane face is read by its tangent, and the
    /// class is false.** The same corner with plane faces, and an arc of
    /// radius 1 m leaving at a rise of `K·zero + 1.5·g` over one of them at
    /// its extent, bending under it: its far end stands more than 40 mm
    /// inside the corner, and the class is `Out`, with the two vertices
    /// apart and at one point alike, for the same reason and turned by the
    /// same item as the row above.
    #[test]
    fn an_arc_bending_under_a_plane_face_is_read_by_its_tangent() {
        let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        let g = 0.9 * band.zero();
        let o = Point3::new(0.0, 0.0, 0.0);
        let corner = corner_about(1.0, 10);
        let n = corner[0].tangent().vec();
        let mid = corner[0].middle().normalize();
        let span = 0.3;
        let rise = (band.escalate() + 1.5 * g) / span;
        let dir = (mid + n * rise).normalize();
        let down = (mid * rise - n).normalize();
        let size = geom_core::Size::fixture(1.0);
        let arc = geom::Curve3::circle(o + down, dir.cross(down), size, -down);
        assert!(
            (arc.deriv(0.0) - dir).norm() < 1e-12,
            "it leaves along `dir`"
        );
        let far = arc.eval(span) - o;
        assert!(
            corner.iter().all(|s| s.tangent().vec().dot(far) < -0.04),
            "its far end is inside the corner: {far:?}"
        );
        let extent = geom_brep::edge_extent_inf(&arc, 0.0, span);
        let edge = super::super::sectors::BoundSupport::Conic {
            extent,
            reach: geom_brep::LeverBounds::Exact(extent),
            bend: geom_brep::ConicBend::of(&arc, arc.deriv(0.0), arc.deriv2(0.0), span),
            arc: crate::bound_side::ConicArc::on(&arc, 0.0, span),
        };
        for apart in [g, 0.0] {
            let partner = Partner {
                at: o + mid * apart,
                ..at_the_point(&corner)
            };
            let got = class_of_an_edge(dir, edge, &[partner], band);
            assert_eq!(got.ok(), Some(Out), "the vertices {apart:e} apart");
        }
    }

    /// **Each partner's faces are handed a side over its own distance.** Two
    /// partners' corners, one at the edge's vertex and one `g = 0.9·zero`
    /// off it, on a band with `K = 1.4`, and an edge half a unit long that
    /// stands off a face of the second by `K·zero` and half of `g`: the band
    /// decides that side and the distance does not hold it, so the edge
    /// reads in band of that face, whichever partner is named first. A `g`
    /// farther off it reads `Out`. Red where every face is handed its side
    /// over the first partner's distance.
    #[test]
    fn each_partners_faces_are_handed_a_side_over_its_own_distance() {
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        let band = Band::new(zero, 1.4 * zero).unwrap();
        let g = 0.9 * zero;
        let o = Point3::new(0.0, 0.0, 0.0);
        let near = corner_about(1.0, 10);
        let (n, mid) = (near[0].tangent().vec(), near[0].middle().normalize());
        let off = Partner {
            at: o + mid * g,
            ..at_the_point(&near)
        };
        let across = at_the_point(&corner_about(-1.0, 20));
        let read = |rise: f64, partners: &[Partner<f64>]| {
            let d = mid * 0.5 + n * rise;
            let edge = super::super::sectors::BoundSupport::Chord {
                base: o,
                far: o + d,
            };
            class_of_an_edge(d, edge, partners, band)
        };
        let short = 1.4 * zero + 0.5 * g;
        for partners in [[across.clone(), off.clone()], [off, across]] {
            let in_band = read(short, &partners);
            assert!(
                matches!(&in_band, Err(e) if e.face == Some(near[0].face)),
                "{in_band:?}"
            );
            assert_eq!(read(short + g, &partners).ok(), Some(Out));
        }
    }

    /// **A partner's face hands no side for an edge its slack hides**: a
    /// partner's convex corner `0.9·zero` off the vertex's point, and an
    /// edge inside one of its faces `1.5·zero` off that face's plane, on a
    /// band with `K = 1.4`. The band decides the edge's side and the slack
    /// (`0.9·zero`) does not: its descent is unparted from the face, so
    /// the cone is handed nothing and reads the edge in band of the face
    /// inside it: no class, not an edge published on the face. With the
    /// partner at the point the edge reads off the face.
    #[test]
    fn a_partners_face_hands_no_side_for_an_edge_its_slack_hides() {
        use super::super::sectors::BoundSupport;
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        let band = Band::new(zero, 1.4 * zero).unwrap();
        let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
        let o = Point3::new(0.0, 0.0, 0.0);
        let corner = corner_about(1.0, 10);
        let face = &corner[0];
        let d = face.middle() * 0.5 + face.tangent().vec() * (1.5 * zero);
        let own = [BoolSector {
            carried: None,
            he: HalfEdgeKey::from(key(1)),
            start: Vec3::new(0.0, 0.0, -1.0),
            end: d.normalize(),
            start_reach: BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(
                1.0,
            )),
            end_reach: BoundSupport::Chord {
                base: o,
                far: o + d,
            },
            face: crate::entity::FaceKey::from(key(901)),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(1.0, 0.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        }];
        let read = |tie: Vec3<f64>| {
            let partner = Partner {
                vertex: VertexKey::from(key(2)),
                at: o + tie,
                sectors: corner.clone(),
            };
            cone_classes(
                o,
                &own,
                &[own[0].he],
                (crate::boolean::Operand::B, &[partner]),
                None,
                band,
            )
            .unwrap()
        };
        assert_eq!(
            read(Vec3::new(0.0, 0.0, 0.0)),
            Ok(vec![(own[0].he, Out)]),
            "at the point, off the face"
        );
        let off = face.middle().cross(face.tangent().vec()).normalize() * (0.9 * zero);
        let unread = read(off).expect_err("over the slack, the edge reads nothing");
        assert_eq!(
            (unread.edge, unread.face),
            (own[0].he, Some(face.face)),
            "in band of the partner's face"
        );
    }

    /// **The touched face is read on the band alone**, not over the
    /// partners' tie: the face `z = 0` (outward `+z`) the vertex touches,
    /// a partner's convex corner standing on it `tie` off the point, and
    /// an edge along the face `1.5·zero` over its plane, on a band with
    /// `K = 1.4`. The face's plane and the edge both stand at the vertex's
    /// own point, which the partner's offset does not move: the edge reads
    /// `Out` with the partner at the point and `0.9·zero` off it alike.
    /// Read over the partner's distance, the band's side would be
    /// the slack's tie, and the edge would read nothing.
    #[test]
    fn the_touched_faces_side_is_read_on_the_band_alone() {
        use super::super::sectors::BoundSupport;
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        let band = Band::new(zero, 1.4 * zero).unwrap();
        let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
        let o = Point3::new(0.0, 0.0, 0.0);
        let normal =
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let d = Vec3::new(-1.0, 0.2, 1.5 * zero);
        let own = [BoolSector {
            carried: None,
            he: HalfEdgeKey::from(key(1)),
            start: Vec3::new(0.0, -1.0, 0.0),
            end: d.normalize(),
            start_reach: BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(
                1.0,
            )),
            end_reach: BoundSupport::Chord {
                base: o,
                far: o + d,
            },
            face: crate::entity::FaceKey::from(key(901)),
            at_vertex: crate::star::StarFace::Tangent(normal),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        }];
        let against = [(
            own[0].he,
            PierceDatum {
                normal,
                bend: crate::bound_side::FaceBend::Plane,
                lever: PierceLever::Everywhere(super::super::sectors::NO_CURVATURE()),
            },
        )];
        let touched = Some((crate::entity::FaceKey::from(key(999)), normal, &against[..]));
        let read = |tie: f64| {
            let partner = Partner {
                vertex: VertexKey::from(key(2)),
                at: o + Vec3::new(tie, 0.0, 0.0),
                sectors: corner_about(1.0, 10),
            };
            cone_classes(
                o,
                &own,
                &[own[0].he],
                (crate::boolean::Operand::B, &[partner]),
                touched,
                band,
            )
            .unwrap()
        };
        assert_eq!(read(0.0), Ok(vec![(own[0].he, Out)]), "at the point, Out");
        assert_eq!(
            read(0.9 * zero),
            Ok(vec![(own[0].he, Out)]),
            "the partner off the point, Out alike"
        );
    }

    /// **The negative octant's corner at the origin, read by a vertex's
    /// one edge**: the partner's edges leave along `−x`, `−y` and `−z` on
    /// the bounds `x`, `y` and `z` (each a direction and what stands
    /// behind it), each face from its start bound to its end,
    /// counterclockwise about its outward normal, its arm the lesser of
    /// its two bounds'. The vertex's edge leaves along `d` on the bound
    /// `edge`, its face in the plane `z = 0`. [`cone_classes`] at ε 1e-9.
    fn octant_reads(
        bounds: [(Vec3<f64>, super::super::sectors::BoundSupport<f64>); 3],
        edge: (Vec3<f64>, super::super::sectors::BoundSupport<f64>),
    ) -> Result<Result<Vec<(HalfEdgeKey, SideCode)>, EdgeInBand>, BooleanError> {
        octant_reads_at(Point3::new(0.0, 0.0, 0.0), bounds, edge)
    }

    /// [`octant_reads`] with the partner's corner at `at`, on the vertex's
    /// keys, its bounds' supports drawn from it.
    fn octant_reads_at(
        at: Point3<f64>,
        [x, y, z]: [(Vec3<f64>, super::super::sectors::BoundSupport<f64>); 3],
        (d, edge): (Vec3<f64>, super::super::sectors::BoundSupport<f64>),
    ) -> Result<Result<Vec<(HalfEdgeKey, SideCode)>, EdgeInBand>, BooleanError> {
        use super::super::sectors::BoundSupport;
        let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
        let o = Point3::new(0.0, 0.0, 0.0);
        let face =
            |n: u64,
             (start, start_reach): (Vec3<f64>, BoundSupport<f64>),
             (end, end_reach): (Vec3<f64>, BoundSupport<f64>)| BoolSector {
                carried: None,
                he: HalfEdgeKey::from(key(n)),
                start: start.normalize(),
                end: end.normalize(),
                start_reach,
                end_reach,
                face: crate::entity::FaceKey::from(key(100 + n)),
                at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                    start.normalize().cross(end.normalize()),
                    geom_brep::FaceSense::ALONG,
                )),
                arm: start_reach.lever().min(end_reach.lever()),
                bend: crate::bound_side::FaceBend::Plane,
            };
        let partner = Partner {
            vertex: VertexKey::from(key(50)),
            at,
            sectors: vec![face(10, y, z), face(11, z, x), face(12, x, y)],
        };
        let start = Vec3::new(1.0, 0.0, 0.0);
        let own = [BoolSector {
            carried: None,
            he: HalfEdgeKey::from(key(1)),
            start,
            end: d.normalize(),
            start_reach: BoundSupport::Chord {
                base: o,
                far: o + start,
            },
            end_reach: edge,
            face: crate::entity::FaceKey::from(key(900)),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(0.0, 0.0, -1.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        }];
        cone_classes(o, &own, &[own[0].he], (Operand::B, &[partner]), None, band)
    }

    /// A line edge from the origin to `v`.
    fn chord_to(v: Vec3<f64>) -> (Vec3<f64>, super::super::sectors::BoundSupport<f64>) {
        (v, super::super::sectors::bound_rows::chord_bound(v))
    }

    /// The oblique rim leaving the origin along `u`
    /// ([`super::super::sectors::bound_rows::rim_bound`]).
    fn curved(
        u: Vec3<f64>,
        below: f64,
        above: f64,
    ) -> (Vec3<f64>, super::super::sectors::BoundSupport<f64>) {
        (
            u,
            super::super::sectors::bound_rows::rim_bound(below, above),
        )
    }

    /// **An arc past half a turn is read over its reach, past its
    /// extent.** A circular arc of unit radius spanning 4.43 rad, read from
    /// its start, runs the diameter, 2, from the vertex, while its extent
    /// from below is 1.6 ([`super::super::sectors::bound_rows::major_arc`]).
    /// The negative octant's corner with every edge 40 long, at ε 1e-9
    /// (zero 1e-9, escalation 1e-8):
    /// - read by the arc leaving along `(t, −1, t)`, its side of the face
    ///   `x = 0` is about `2t` over its reach: at `t = 5.5e-10`, `1.1e-9`,
    ///   in band, and the edge refuses where at its extent (`8.8e-10`) it
    ///   read `On`; at `t = 5.5e-9`, `1.1e-8`, past the escalation, `Out`,
    ///   where at its extent (`8.8e-9`) it refused;
    /// - with the arc as the partner's edge along `−y`, read by an edge of
    ///   100 leaving along `(t, −1, t)`, the turn between the two at
    ///   `t = 5.5e-9` is decided over the arc's 2, `Out`, where at 1.6 it
    ///   was in band.
    ///
    /// The arc does run 2 from the vertex, so where it reads `Out` it is
    /// `Out` over the length it runs; 1.6 was a bound from below it
    /// exceeds.
    #[test]
    fn an_arc_past_half_a_turn_is_read_over_its_reach_past_its_extent() {
        let arc = super::super::sectors::bound_rows::major_arc();
        let forty = |v: Vec3<f64>| chord_to(v * 40.0);
        let own = |t: f64| {
            octant_reads(
                [
                    forty(Vec3::new(-1.0, 0.0, 0.0)),
                    forty(Vec3::new(0.0, -1.0, 0.0)),
                    forty(Vec3::new(0.0, 0.0, -1.0)),
                ],
                (Vec3::new(t, -1.0, t).normalize(), arc),
            )
            .unwrap()
            .map(|v| v[0].1)
        };
        let partner = |t: f64| {
            octant_reads(
                [
                    forty(Vec3::new(-1.0, 0.0, 0.0)),
                    (Vec3::new(0.0, -1.0, 0.0), arc),
                    forty(Vec3::new(0.0, 0.0, -1.0)),
                ],
                chord_to(Vec3::new(t, -1.0, t) * 100.0),
            )
            .unwrap()
            .map(|v| v[0].1)
        };
        assert!(own(5.5e-10).is_err(), "1.1e-9 over the reach: in band");
        assert_eq!(own(5.5e-9), Ok(Out), "1.1e-8 over the reach: decided");
        assert_eq!(own(4e-10), Ok(On), "8e-10 over the reach: under the zero");
        assert_eq!(
            partner(5.5e-9),
            Ok(Out),
            "the turn over the arc's 2: decided"
        );
    }

    /// **A partner's cut with no far side refuses as an invariant, by
    /// name.** The negative octant's corner with its bound along `−x` a
    /// divider whose far side the walk could not bound
    /// ([`crate::bound_side::NoReach::CutWithoutFarSide`]): the cone has
    /// no extent to lever a turn against it at, and the vertex's edge
    /// refuses with why, not with a verdict.
    #[test]
    fn a_partners_cut_with_no_far_side_refuses_by_name() {
        use crate::bound_side::{DividerReach, NoReach};
        let cut = super::super::sectors::BoundSupport::Bisector {
            arm: geom_core::test_support::fixture_lever(40.0),
            reach: DividerReach::Without(NoReach::CutWithoutFarSide),
            bend: Some(Vec3::new(0.0, 0.0, 0.0)),
            run: None,
        };
        let got = octant_reads(
            [
                (Vec3::new(-1.0, 0.0, 0.0), cut),
                chord_to(Vec3::new(0.0, -40.0, 0.0)),
                chord_to(Vec3::new(0.0, 0.0, -40.0)),
            ],
            chord_to(Vec3::new(1e-3, -1.0, 1e-3)),
        );
        assert!(
            matches!(
                got,
                Err(BooleanError::ClassificationInvariant {
                    what: "a cut's far side has no extent"
                })
            ),
            "{got:?}"
        );
    }

    /// **A gathered cone decides an edge's side where its far end's true
    /// side clears the band, and that side**, charged the distance between
    /// the vertex and the partner once ([`crate::link::metric::ConeReading`]).
    /// The negative octant's corner stands `d` off the vertex (1e-8 or
    /// 3e-8) along `x` or along `z`, on the vertex's keys: behind
    /// its face through that axis or in front of it. The vertex's edge, a
    /// unit long, leaves across that face by a tilt `s` and along `−1` in
    /// the other two axes. The cone reads directions, not points, so its
    /// reading of the face is the edge's tilt alone, while where the
    /// edge's far end truly stands off the face is that tilt less the
    /// offset. A side decided is the far end's true one, past the band's
    /// zero; and a far end truly past the escalation is decided, which
    /// charged twice the distance it would not be until `d` further.
    #[test]
    fn a_gathered_cones_verdict_is_the_far_ends_true_side() {
        let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        let (zero, escalate) = (band.zero(), band.escalate());
        for d in [1e-8, 3e-8] {
            for axis in [0, 2] {
                let mut once = 0;
                for behind in [true, false] {
                    // The face through the corner across `axis`, at `∓d`
                    // from the vertex: behind it the vertex stands outside,
                    // in front inside.
                    let face = if behind { -d } else { d };
                    let mut at = [0.0; 3];
                    at[axis] = face;
                    for k in 0..=120 {
                        let s = f64::from(k) * d / 20.0;
                        // Into the partner where it starts outside, out of
                        // it where it starts inside.
                        let mut c = [-1.0; 3];
                        c[axis] = if behind { -s } else { s };
                        let u = Vec3::from_array(c).normalize();
                        let got = octant_reads_at(
                            Point3::from_array(at),
                            [
                                chord_to(Vec3::new(-40.0, 0.0, 0.0)),
                                chord_to(Vec3::new(0.0, -40.0, 0.0)),
                                chord_to(Vec3::new(0.0, 0.0, -40.0)),
                            ],
                            chord_to(u),
                        )
                        .unwrap()
                        .map(|v| v[0].1);
                        // The far end's depth into the partner past its face.
                        let rise = u.to_array()[axis];
                        let depth = face - rise;
                        let across = rise.abs() > d;
                        let at = format!("d = {d:e}, axis {axis}, s = {s:e}, depth {depth:e}");
                        match got {
                            Ok(In) => assert!(depth > zero, "In at {at}"),
                            Ok(Out) => assert!(-depth > zero, "Out at {at}"),
                            Ok(code) => assert!(depth.abs() <= d, "{code:?} at {at}"),
                            Err(_) => assert!(
                                !across || depth.abs() <= escalate * (1.0 + 1e-6),
                                "refused at {at}"
                            ),
                        }
                        once += usize::from(
                            across && depth.abs() > escalate && depth.abs() < escalate + d,
                        );
                    }
                }
                assert!(once > 0, "tilts twice the distance {d:e} would refuse");
            }
        }
    }

    /// **The two cubes: an edge of one cube leaving 1e-3 rad off a long
    /// edge of the other, whose corner also holds an edge of 1e-6**, at
    /// ε 1e-9. Two unit cubes touch at a corner, the origin. The partner
    /// fills the negative octant, its edge along `−x` cut to 1e-6 at the
    /// corner (a bevel there), its edges along `−y` and `−z` a unit long.
    /// The vertex's edge leaves along `(t, −1, t)`, its two faces tilted
    /// `t = 1e-3` rad off the partner's faces `x = 0` and `z = 0`: just
    /// outside both, beside the partner's edge `−y`. Each of the cone's
    /// readings is levered at the lesser of the two things it compares:
    /// the edge's sides of the two planes at its own reach, its place on
    /// either plane against the unit edges `−y` and `−z` at a unit. Every
    /// one reads about `1e-3`, decided, and the edge is `Out`. Levered at
    /// the least reach of the whole cone, 1e-6, each of them reads about
    /// `1e-9`, the band's zero, and the edge refuses in band of the
    /// partner's face `x = 0`, for an edge of 1e-6 it is never compared
    /// with.
    ///
    /// The same corner with its edges along `−y` and `−z` 40 long, read by
    /// a curved edge (extent 20, reach from the vertex √101 to 11) leaving
    /// along `(t, −1, t)` at `t = 8.5e-11`: about `1.7e-9` at its extent,
    /// past the band's zero, and under `9.4e-10` over its reach at both
    /// bounds. The edge is `On`, read over where it runs; read at its
    /// extent it would refuse.
    #[test]
    fn two_cubes_an_edge_off_a_long_edge_is_read_beside_a_short_one() {
        let short = chord_to(Vec3::new(-1e-6, 0.0, 0.0));
        let t = 1e-3;
        assert_eq!(
            octant_reads(
                [
                    short,
                    chord_to(Vec3::new(0.0, -1.0, 0.0)),
                    chord_to(Vec3::new(0.0, 0.0, -1.0)),
                ],
                chord_to(Vec3::new(t, -1.0, t)),
            )
            .unwrap()
            .map(|v| v[0].1),
            Ok(Out),
            "1e-3 rad off the partner's unit edge, read at a unit, beside its 1e-6 edge"
        );
        let t = 8.5e-11;
        assert_eq!(
            octant_reads(
                [
                    short,
                    chord_to(Vec3::new(0.0, -40.0, 0.0)),
                    chord_to(Vec3::new(0.0, 0.0, -40.0)),
                ],
                curved(Vec3::new(t, -1.0, t).normalize(), 101_f64.sqrt(), 11.0),
            )
            .unwrap()
            .map(|v| v[0].1),
            Ok(On),
            "8.5e-11 rad off the curved edge, read over its reach, not at its extent"
        );
    }

    /// **A class that moves when a curved partner bound is read over its
    /// reach, not at its extent.** The negative
    /// octant's corner with its edge along `−y` the rim's (extent 20,
    /// reach from the vertex √101 to 11) and its other two edges 40 long;
    /// the vertex's edge of 100 leaves `t` rad off `−y` in the face
    /// `z = 0`, beside the face `x = 0`. At ε 1e-9 (zero 1e-9, escalation
    /// 1e-8):
    /// - `t = 9.5e-10`: `1.9e-8` at the extent, past the escalation, and
    ///   `9.5e-9` to `1.05e-8` over the reach, in band from below: the edge
    ///   refuses in band, where read at the extent it was `Out`;
    /// - `t = 1.2e-9`: past the escalation at both bounds of the reach,
    ///   `Out`.
    ///
    /// Known only between √101 and 30, `t = 9.5e-10` is in band from
    /// below and past the escalation from above: it refuses, as a reach is
    /// decided at both its bounds. In each case the reading over the reach
    /// is the one the edge's geometry fixes: the curved edge runs no
    /// farther than 11 from the vertex, so no point of it stands at 20.
    /// The other direction (in band at the extent, `On` over the reach)
    /// needs the vertex's own edge under the zero on the plane at its own
    /// extent, so it is read with the vertex's edge curved, below.
    #[test]
    fn a_curved_partner_bound_is_read_over_its_reach_at_both_bounds() {
        let read = |t: f64, above: f64| {
            octant_reads(
                [
                    chord_to(Vec3::new(-40.0, 0.0, 0.0)),
                    curved(Vec3::new(0.0, -1.0, 0.0), 101_f64.sqrt(), above),
                    chord_to(Vec3::new(0.0, 0.0, -40.0)),
                ],
                chord_to(Vec3::new(t, -1.0, 0.0) * 100.0),
            )
            .unwrap()
            .map(|v| v[0].1)
        };
        assert!(
            read(9.5e-10, 11.0).is_err(),
            "in band over the reach from below"
        );
        assert_eq!(read(1.2e-9, 11.0), Ok(Out), "clear at both bounds");
        assert!(
            read(9.5e-10, 30.0).is_err(),
            "decided from above, in band from below: no verdict"
        );
    }

    /// **A vertex's curved edge is read over its reach from the vertex at
    /// both bounds.** The negative octant's corner with every edge 40
    /// long, read by the vertex's edge curved (extent 20, reach √101 to
    /// 11) leaving along `(t, −1, t)`, `t` rad off both faces beside `−y`:
    /// in band at `t = 6e-10` (`1.2e-8` at the extent, `6e-9` to `6.6e-9`
    /// over the reach), `On` at `t = 8.5e-11` and `Out` at `t = 1.2e-9`;
    /// known only between √101 and 30, in band at `t = 6e-10` from below.
    #[test]
    fn a_vertexs_curved_edge_is_read_over_its_reach_at_both_bounds() {
        let read = |t: f64, above: f64| {
            octant_reads(
                [
                    chord_to(Vec3::new(-40.0, 0.0, 0.0)),
                    chord_to(Vec3::new(0.0, -40.0, 0.0)),
                    chord_to(Vec3::new(0.0, 0.0, -40.0)),
                ],
                curved(Vec3::new(t, -1.0, t).normalize(), 101_f64.sqrt(), above),
            )
            .unwrap()
            .map(|v| v[0].1)
        };
        assert!(read(6e-10, 11.0).is_err(), "in band over the reach");
        assert_eq!(read(8.5e-11, 11.0), Ok(On), "under the zero over the reach");
        assert_eq!(read(1.2e-9, 11.0), Ok(Out), "clear at both bounds");
        assert!(
            read(6e-10, 30.0).is_err(),
            "decided from above, in band from below: no verdict"
        );
    }

    /// **A vertex's edges are read through one cone of the other solid at
    /// its point**: a partner's convex corner standing on the face the
    /// vertex touches (outward `+z`, the solid below it), and, in pairs
    /// alone, that corner and another hanging below. An edge inside a
    /// partner's corner is `In`, one outside every corner and the touched
    /// face's material `Out`; below the face `In`; on it `On`. An edge the
    /// pierce read off the face by a bend its tangent does not show keeps
    /// that side: the face's given side stands for its plane. An edge in
    /// band of a partner's face, inside its sector, reads nothing, and so
    /// does every edge beside it.
    #[test]
    fn a_vertexs_edges_are_read_through_one_cone() {
        use super::super::sectors::BoundSupport;
        let band = Band::linear(Tol::witness()).unwrap();
        let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
        let o = Point3::new(0.0, 0.0, 0.0);
        let edge = |n: u64, d: Vec3<f64>| BoolSector {
            carried: None,
            he: HalfEdgeKey::from(key(n)),
            start: Vec3::new(0.0, 0.0, 1.0),
            end: d.normalize(),
            start_reach: BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(
                1.0,
            )),
            end_reach: BoundSupport::Chord {
                base: o,
                far: o + d,
            },
            face: crate::entity::FaceKey::from(key(900 + n)),
            at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                Vec3::new(1.0, 0.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )),
            arm: geom_core::test_support::fixture_lever(1.0),
            bend: crate::bound_side::FaceBend::Plane,
        };
        let partner = |n: u64, axis: f64| Partner {
            vertex: VertexKey::from(key(n)),
            at: o,
            sectors: corner_about(axis, 10 * n),
        };
        let own = [
            edge(1, Vec3::new(0.1, 0.0, 1.0)),
            edge(2, Vec3::new(1.0, 1.0, 0.2)),
            edge(3, Vec3::new(0.1, 0.2, -1.0)),
            edge(4, Vec3::new(0.0, 1.0, 0.0)),
            edge(5, Vec3::new(0.0, -1.0, 0.0)),
        ];
        let he: Vec<HalfEdgeKey> = own.iter().map(|s| s.he).collect();
        let face = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let touched_face = crate::entity::FaceKey::from(key(999));
        // The touched face's datum each edge is read against: its plane,
        // and for the last a ball bending down from it, which a bound
        // in its tangent plane leaves upward.
        let datum = |bend| PierceDatum {
            normal: face,
            bend,
            lever: PierceLever::Everywhere(1.0),
        };
        let flat = datum(crate::bound_side::FaceBend::Plane);
        let ball = datum(crate::bound_side::FaceBend::ball(
            Vec3::new(0.0, 0.0, 1.0),
            1.0,
        ));
        let pierced = [
            (he[0], flat),
            (he[1], flat),
            (he[2], flat),
            (he[3], flat),
            (he[4], ball),
        ];
        let read = |edges: &[HalfEdgeKey], partners: &[Partner<f64>], touched| {
            cone_classes(o, &own, edges, (Operand::B, partners), touched, band).unwrap()
        };
        let classes = |cs: &[SideCode]| he.iter().copied().zip(cs.iter().copied()).collect();
        assert_eq!(
            read(
                &he,
                &[partner(1, 1.0)],
                Some((touched_face, face, &pierced[..]))
            ),
            Ok(classes(&[In, Out, In, On, Out])),
            "touching the face beside the standing corner"
        );
        let alone = &he[..4];
        assert_eq!(
            read(alone, &[partner(1, 1.0)], None),
            Ok(classes(&[In, Out, Out, Out])),
            "beside the standing corner alone"
        );
        assert_eq!(
            read(alone, &[partner(1, 1.0), partner(2, -1.0)], None),
            Ok(classes(&[In, Out, In, Out])),
            "beside the standing corner and the hanging one"
        );
        // Off the standing corner's first face's middle, in band of its
        // plane.
        let s = &partner(1, 1.0).sectors[0];
        let mid = (band.zero() + band.escalate()) / 2.0;
        let grazing = edge(6, s.middle() * 0.5 + s.tangent().vec() * mid);
        let graze = [own[0].clone(), grazing];
        assert_eq!(
            cone_classes(
                o,
                &graze,
                &[graze[0].he, graze[1].he],
                (Operand::B, &[partner(1, 1.0)]),
                None,
                band
            )
            .unwrap(),
            Err(EdgeInBand {
                edge: graze[1].he,
                face: Some(s.face),
                predicate: Some(LinkRead::Plane.erased()),
            }),
            "an edge in band of a partner's face, named with the face and its reading"
        );
    }

    /// **A partner's side of a face is read off its bounds**, on the
    /// face's datum (outward +z): the side every bound reads, or reads on
    /// the face, where every sector has a bound off it; none where the
    /// bounds read both sides, a sector lies on the face, or a bound on it
    /// sits beside a touch flush with the face; and a bound in band, or
    /// whose side the face's bend leaves undecided, escalates.
    #[test]
    fn a_partners_side_of_a_face_is_read_off_its_bounds() {
        use super::super::sectors::{BoolSector, BoundSupport, NO_CURVATURE, PierceLever};
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let z = band.zero();
        let o = Point3::new(0.0, 0.0, 0.0);
        let normal =
            OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let cone = |rays: &[[f64; 3]]| -> Vec<BoolSector<f64>> {
            (0..rays.len())
                .map(|k| {
                    let [a, b] =
                        [rays[k], rays[(k + 1) % rays.len()]].map(|r| Vec3::new(r[0], r[1], r[2]));
                    BoolSector {
                        carried: None,
                        he: HalfEdgeKey::default(),
                        start: b,
                        end: a,
                        start_reach: BoundSupport::Chord {
                            base: o,
                            far: o + b,
                        },
                        end_reach: BoundSupport::Chord {
                            base: o,
                            far: o + a,
                        },
                        face: crate::entity::FaceKey::default(),
                        at_vertex: crate::star::StarFace::Tangent(normal),
                        arm: geom_core::test_support::fixture_lever(1.0),
                        bend: crate::bound_side::FaceBend::Plane,
                    }
                })
                .collect()
        };
        let plane = PierceDatum {
            normal,
            bend: crate::bound_side::FaceBend::Plane,
            lever: PierceLever::Everywhere(NO_CURVATURE()),
        };
        // Every rotation of the sector order reads alike.
        let read = |rays: &[[f64; 3]], datum, flush| {
            let mut sectors = cone(rays);
            let o = Point3::new(0.0, 0.0, 0.0);
            let first = partner_side(&at_the_point(&sectors), o, datum, flush, band);
            for _ in 1..sectors.len() {
                sectors.rotate_left(1);
                let again = partner_side(&at_the_point(&sectors), o, datum, flush, band);
                assert_eq!(
                    format!("{again:?}"),
                    format!("{first:?}"),
                    "a rotation of {rays:?}"
                );
            }
            first
        };
        use PartnerRead::{Across, Along, Side};
        let standing = [[1.0, 0.0, 1.0], [0.0, 1.0, 1.0], [-1.0, -1.0, 1.0]];
        let lying = [[1.0, 0.0, 0.0], [0.0, 1.0, 1.0], [0.0, -1.0, 1.0]];
        let across = [[1.0, 0.0, 1.0], [0.0, 1.0, -1.0], [-1.0, -1.0, 1.0]];
        // A cylinder holding the ray along `x` that lies on it.
        let curved = PierceDatum {
            bend: crate::bound_side::FaceBend::cylinder(
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                1.0,
            ),
            ..plane
        };
        for (what, rays, datum, flush, want) in [
            (
                "standing",
                &standing[..],
                plane,
                false,
                Side { along: false },
            ),
            (
                "hanging",
                &[[1.0, 0.0, -1.0], [0.0, 1.0, -1.0], [-1.0, -1.0, -1.0]][..],
                plane,
                false,
                Side { along: false },
            ),
            (
                "lying, a ray on the face",
                &lying[..],
                plane,
                false,
                Side { along: true },
            ),
            (
                "lying under the face",
                &[[1.0, 0.0, 0.0], [0.0, 1.0, -1.0], [0.0, -1.0, -1.0]][..],
                plane,
                false,
                Side { along: true },
            ),
            ("across the face", &across[..], plane, false, Across),
            (
                "a face on the face",
                &[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, -1.0, 1.0]][..],
                plane,
                false,
                Along(AlongFace::FaceOnFace),
            ),
            (
                "standing beside a flush touch",
                &standing[..],
                plane,
                true,
                Side { along: false },
            ),
            (
                "lying beside a flush touch",
                &lying[..],
                plane,
                true,
                Along(AlongFace::Flush),
            ),
            (
                "lying on a curved face",
                &lying[..],
                curved,
                false,
                Along(AlongFace::Curved),
            ),
            (
                "across a curved face, a ray on it",
                &[[1.0, 0.0, 0.0], [0.0, 1.0, -1.0], [-1.0, -1.0, 1.0]][..],
                curved,
                false,
                Across,
            ),
        ] {
            assert_eq!(read(rays, datum, flush).unwrap(), want, "{what}");
        }
        // A bound three zero bands off the face reads in band; a hundred
        // reads off it.
        for (lift, want) in [(3.0 * z, None), (100.0 * z, Some(Side { along: false }))] {
            let rays = [[1.0, 0.0, lift], [0.0, 1.0, 1.0], [0.0, -1.0, 1.0]];
            match (read(&rays, plane, false), want) {
                (Ok(got), Some(want)) => assert_eq!(got, want, "lifted {lift}"),
                (Err(BooleanError::Escalated(asked)), None) => assert_eq!(
                    asked.decision(),
                    super::super::BooleanDecision::Coincidence(
                        Coincide::SectorSide,
                        DeclarationRead::Moot
                    ),
                    "lifted {lift}"
                ),
                (got, _) => panic!(
                    "lifted {lift}: {:?}",
                    got.map_err(|e| e.render(geom_brep::recourse::Reading::Build))
                ),
            }
        }
        // Two bounds decided on opposite sides answer `Across` past a
        // bound kept in band, read first or between them in some rotation
        // (`climb_differing`). A first-refusal loop escalated on it.
        let rays = [[1.0, 0.0, 3.0 * z], [0.0, 1.0, 1.0], [-1.0, -1.0, -1.0]];
        assert_eq!(
            read(&rays, plane, false).unwrap(),
            Across,
            "a bound in band beside two decided across"
        );
        // A bound rising at a slope whose side a unit radius of curvature
        // could bend back within the band: off a plane, and on a bent face,
        // where the lever charges it, read by its jet: a ball bending away
        // leaves it off, a hollow bending toward it takes it back across,
        // against the two steep bounds.
        let slope = (2.0 * z).sqrt();
        let rays = [[1.0, 0.0, slope], [0.0, 1.0, 1.0], [0.0, -1.0, 1.0]];
        assert_eq!(
            read(&rays, plane, false).unwrap(),
            Side { along: false },
            "on a plane"
        );
        for (gradient, want, what) in [
            (1.0, Side { along: false }, "on a ball"),
            (-1.0, Across, "on a hollow"),
        ] {
            let bent = PierceDatum {
                normal,
                bend: crate::bound_side::FaceBend::ball(Vec3::new(0.0, 0.0, gradient), 1.0),
                lever: PierceLever::Everywhere(1.0),
            };
            assert_eq!(
                read(&rays, bent, false).unwrap(),
                want,
                "{what} of unit radius"
            );
        }
    }

    /// **A pierce germ is the section line's ray its transition names,
    /// a graze included.** Sectors of several openings on `z = 0`, from
    /// `x̂` to the bound at `φ`, against pierced planes through a line
    /// `ℓ` of `z = 0`, each tilted both ways. The bounds' codes are read
    /// as the pierce reads them (`side_code` at the bound's reach, an On
    /// folded into the In run), and the germ is `ℓ` in every case: the
    /// line inside the sector, or the line just outside one bound by an
    /// in-plane angle beyond the band at the sector's arm, whose bound
    /// reads On at its reach: there both rays read outside the sector by
    /// membership. A graze is a transition under one of its two tilts.
    #[test]
    fn a_pierce_germ_is_the_ray_its_transition_names() {
        use super::super::sectors::{
            BoolSector, BoundSupport, NO_CURVATURE, fold_on_bound, side_code,
        };
        use geom_brep::OutwardNormal;
        use geom_core::{Point3, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let o = Point3::new(0.3, -0.2, 0.7);
        let z = Vec3::new(0.0, 0.0, 1.0);
        let graze = 2.0 * band.escalate();
        let flat = 0.25 * band.zero() / graze;
        for phi in [20.0_f64, 90.0, 150.0, 178.0].map(f64::to_radians) {
            let (start, end) = (
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(phi.cos(), phi.sin(), 0.0),
            );
            let chord = |d: Vec3<f64>| BoundSupport::Chord {
                base: o,
                far: o + d,
            };
            let s = BoolSector {
                carried: None,
                he: HalfEdgeKey::default(),
                start,
                end,
                start_reach: chord(start),
                end_reach: chord(end),
                face: crate::entity::FaceKey::default(),
                at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
                    z,
                    geom_brep::FaceSense::ALONG,
                )),
                arm: geom_core::test_support::fixture_lever(1.0),
                bend: crate::bound_side::FaceBend::Plane,
            };
            // `(ψ, the tilt's cosine, a graze)`.
            let lines = [
                (0.5 * phi, 0.6, false),
                (0.1 * phi, 0.3, false),
                (0.9 * phi, 0.95, false),
                (-graze, flat, true),
                (phi + graze, flat, true),
            ];
            for (psi, cos_tilt, grazes) in lines {
                let l = Vec3::new(psi.cos(), psi.sin(), 0.0);
                let across = z.cross(l);
                let mut transitions = 0;
                for sense in [1.0, -1.0] {
                    let n_p = across * (sense * cos_tilt) + z * (1.0 - cos_tilt * cos_tilt).sqrt();
                    let code = |d| {
                        let c = side_code(
                            d,
                            chord(d),
                            OutwardNormal::from_chart(n_p, geom_brep::FaceSense::ALONG),
                            NO_CURVATURE(),
                            band,
                        )
                        .unwrap();
                        if c == On { fold_on_bound(Out, In) } else { c }
                    };
                    let label = format!("φ {phi:.3}, ψ {psi:e}, sense {sense}");
                    // A graze the fold puts on the In side of an In
                    // bound is no transition.
                    let out = match (code(start), code(end)) {
                        (Out, In) => CutEnd::Start,
                        (In, Out) => CutEnd::End,
                        _ => continue,
                    };
                    transitions += 1;
                    let germ = pierce_germ_dir(&s, n_p, out, band).unwrap().dir;
                    assert!(
                        (germ - l).norm() < 1e-12,
                        "{label}: the germ {germ:?}, not {l:?}"
                    );
                }
                let want = if grazes { 1 } else { 2 };
                assert_eq!(transitions, want, "φ {phi:.3}, ψ {psi:e}: the transitions");
            }
        }
    }

    /// **A run's germs are the rays its corners cross the plane along**, of a
    /// corner however wide, read off a real orbit: the L prism's reflex top
    /// corner `(1, 1, 1)` (three corners, the reflex one whole) against planes
    /// through it turned about every way, those that hold an edge of it among
    /// them. Each germ lies inside its corner, and the corner is on the one
    /// entry's side of it past the ray and on the other's before it. A corner
    /// over half a turn can hold both rays of the plane's line: red where a
    /// germ is the other one, and where such a corner is taken by its edges.
    #[test]
    fn a_runs_germs_are_the_rays_its_corners_cross_along() {
        use super::super::sectors::{FaceBend, NO_CURVATURE, build_sectors, pierce_side};
        use geom_core::{Point3, Vec3};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let profile = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ];
        let body = crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol).body;
        let corner = Point3::new(1.0, 1.0, 1.0);
        let (vertex, _) = body
            .vertices()
            .find(|(v, _)| (body.resolve_vertex_point(*v, Proven) - corner).norm() < 1e-12)
            .expect("the reflex top corner");
        let (star, sectors) = build_sectors(&body, Operand::A, vertex, None, band).unwrap();
        let tips = crate::sector_shape::SlitTips::default();
        let n = sectors.len();
        assert_eq!(n, 3, "one corner for each face");
        // Turned counterclockwise about the face's normal.
        let turned = |s: &BoolSector<f64>, d: Vec3<f64>, by: f64| {
            d * by.cos() + s.tangent().vec().cross(d) * by.sin()
        };
        let round = |s: &BoolSector<f64>, d: Vec3<f64>| {
            let from = s.start.normalize();
            let at = s.tangent().vec().cross(from).dot(d).atan2(from.dot(d));
            at.rem_euclid(std::f64::consts::TAU)
        };
        let mut normals = Vec::new();
        for az in (0..16).map(|k| 0.1 + f64::from(k) * std::f64::consts::TAU / 16.0) {
            for el in [-1.2_f64, -0.5, 0.2, 0.7, 1.3] {
                normals.push(Vec3::new(
                    el.cos() * az.cos(),
                    el.cos() * az.sin(),
                    el.sin(),
                ));
            }
        }
        for s in &sectors {
            for k in 0..16 {
                let off = s.start.cross(Vec3::new(0.3, 0.5, 0.8)).normalize();
                let at = 0.1 + f64::from(k) * std::f64::consts::TAU / 16.0;
                normals.push(off * at.cos() + s.start.normalize().cross(off) * at.sin());
            }
        }
        let (mut runs_read, mut both_rays, mut far_ray) = (0, 0, 0);
        for n_p in normals {
            let label = format!("{n_p:?}");
            let outward = OutwardNormal::from_chart(n_p, geom_brep::FaceSense::ALONG);
            let edges: Vec<Entry> = (sectors.iter().enumerate())
                .map(|(k, s)| {
                    let lever = crate::bound_side::ChargeLever::Read(NO_CURVATURE());
                    let plain = crate::link::metric::Reading::plain(band);
                    let read =
                        pierce_side(s.end, s.end_reach, outward, FaceBend::Plane, lever, plain);
                    let (class, tie) = read.unwrap();
                    Entry {
                        he: s.he,
                        at: Place::Edge(k),
                        class,
                        tie: tie.map(EntryTie::Tie),
                        lumped: false,
                    }
                })
                .collect();
            let mut entries = Vec::new();
            for (k, sector) in sectors.iter().enumerate() {
                let beside = [edges[k], edges[(k + 1) % n]];
                let corner = CornerAt {
                    body: &body,
                    piercing: Operand::A,
                    star: &star,
                    k,
                    sector,
                    ties: beside.map(|e| e.tie),
                    normal: n_p,
                    pierced: (
                        Operand::B,
                        crate::entity::FaceKey::default(),
                        geom::SurfaceKind::Plane,
                    ),
                    tips: &tips,
                    band,
                };
                assert!(corner.lies_flat(false).unwrap().is_none(), "{label}");
                let datum = PierceDatum {
                    normal: outward,
                    bend: FaceBend::Plane,
                    lever: PierceLever::Everywhere(NO_CURVATURE()),
                };
                let passed = corner
                    .passes(beside.map(edge_side), (Some(outward), datum))
                    .unwrap();
                entries.push(edges[k]);
                entries.extend(passed.into_iter().map(|side| Entry {
                    at: Place::Between(k),
                    class: code_of_side(side),
                    tie: None,
                    ..edges[k]
                }));
            }
            let m = entries.len();
            resolve_on_entries(&mut entries).unwrap();
            let cuts = crate::star::cuts(m, |k| entries[k].class == Out);
            for run in crate::star::runs(&entries) {
                runs_read += 1;
                let ends = run.cut_sectors(m);
                let corners = ends.map(|c| entries[c].at.sector());
                both_rays += usize::from(corners[0] == corners[1]);
                for c in ends {
                    let k = entries[c].at.sector();
                    let s = &sectors[k];
                    let out = cuts.iter().find(|cut| cut.sector == c).unwrap().above;
                    let germ = pierce_germ_dir(s, n_p, out, band).unwrap().dir;
                    let (at, wide) = (round(s, germ), round(s, s.end));
                    let what = format!("{label}, {run:?}, entry {c}: {germ:?}");
                    let tau = std::f64::consts::TAU;
                    assert!(
                        at < wide + 1e-6 || at > tau - 1e-6,
                        "{what} at {at} of {wide}"
                    );
                    far_ray += usize::from(
                        [k, (k + 1) % n].iter().any(|&e| edges[e].class == On)
                            && at > 1e-6
                            && at < wide - 1e-6,
                    );
                    for (entry, by) in [(c, 1e-3), ((c + 1) % m, -1e-3)] {
                        let side = turned(s, germ, by).dot(n_p) > 0.0;
                        assert_eq!(side, entries[entry].class == Out, "{what} by {by}");
                    }
                }
            }
        }
        assert!(
            runs_read >= 60 && both_rays > 0 && far_ray > 0,
            "{runs_read} runs, {both_rays} in one corner, {far_ray} at the far ray"
        );
    }

    /// A germ on the unit circle of `z = 0` at `deg` clockwise about +z,
    /// with a unit arm.
    fn germ_at(deg: f64) -> (Leaned<f64>, geom_core::Lever<f64>) {
        let t = -deg.to_radians();
        (
            Leaned::upright(Vec3::new(t.cos(), t.sin(), 0.0)),
            geom_core::test_support::fixture_lever(1.0),
        )
    }

    /// **Two pierces' germs along one ray order by their chords; a third
    /// refuses.** Pierce 0's run spans 0° to 60° clockwise, pierce 1's
    /// 300° to 0°, both from the ray at 0°. Pierce 1's germ on the ray
    /// goes last, a full turn round, so the two chords nest, and the
    /// order reports the tie, that germ first clockwise, just before
    /// pierce 0's. Red if the tie keeps insertion order
    /// (`[0, 2, 1, 3]` crosses the chords). A third pierce with a germ on
    /// that ray refuses `PinchRaysInAFace`. Red if it is ordered by
    /// insertion instead.
    #[test]
    fn germs_of_two_pierces_on_one_ray_nest_and_a_third_refuses() {
        let band = Band::linear(Tol::witness()).unwrap();
        let n = Vec3::new(0.0, 0.0, 1.0);
        let site = (Operand::A, crate::entity::FaceKey::default());
        let two = [germ_at(0.0), germ_at(60.0), germ_at(0.0), germ_at(300.0)];
        assert_eq!(
            germ_order(&two, &[0, 0, 1, 1], n, site, |_, _| Ok(None), band).ok(),
            Some((vec![0, 1, 3, 2], vec![[2, 0]])),
            "the tie nests the chords, pierce 1's germ first clockwise"
        );
        let three = [
            germ_at(0.0),
            germ_at(60.0),
            germ_at(0.0),
            germ_at(300.0),
            germ_at(0.0),
            germ_at(180.0),
        ];
        assert!(
            matches!(
                germ_order(&three, &[0, 0, 1, 1, 2, 2], n, site, |_, _| Ok(None), band),
                Err(BooleanError::PinchRaysInAFace { .. })
            ),
            "three germs on one ray refuse"
        );
    }

    /// Whether `r` is the sectors' coincidence escalated, which a
    /// smaller tolerance decides.
    fn sectors_coincide(r: &Result<Vec<usize>, BooleanError>) -> bool {
        matches!(
            r,
            Err(BooleanError::Escalated(asked)) if matches!(asked.decision(), super::super::BooleanDecision::Coincidence(Coincide::Sectors, _))
        )
    }

    /// **A germ along the ring's first germ refuses as the sectors'
    /// coincidence, as does a pair along each other**, where `d` is in
    /// band and the germs are ordered where it is decided:
    /// - a star, two runs side by side, run 1's end `d` before run 0's
    ///   start (`[0, 1, 2, 3]`, every strut facing its start);
    /// - a star, run 1 nested under run 0, run 0's end `d` before its
    ///   own start (`[0, 3, 2, 1]`, every strut facing its end);
    /// - a path, `meeting::arch`'s germs mirrored, run 1's end `d` before
    ///   run 0's start (`[0, 1, 2, 5, 4, 3]`: run 1 between the others);
    /// - two germs neither of them the first, `d` apart: no order of
    ///   them is read in band;
    /// - a germ decided apart from the first at its own arm but in band
    ///   at a third germ's shorter arm, which the comparison reads at, in
    ///   either insertion order; ordered where every arm is long.
    #[test]
    fn germs_in_band_of_each_other_refuse_as_the_sectors_coincidence() {
        let band = Band::linear(Tol::witness()).unwrap();
        let n = Vec3::new(0.0, 0.0, 1.0);
        type Row = (&'static str, fn(f64) -> Vec<f64>, Vec<usize>);
        let rows: [Row; 4] = [
            (
                "side by side",
                |d| vec![0.0, 90.0, 180.0, 360.0 - d],
                vec![0, 1, 2, 3],
            ),
            (
                "nested under one",
                |d| vec![30.0, 30.0 - d, 200.0, 100.0],
                vec![0, 3, 2, 1],
            ),
            (
                "the arch",
                |d| vec![30.0, 120.0, 150.0, 30.0 - d, 270.0, 240.0],
                vec![0, 1, 2, 5, 4, 3],
            ),
            (
                "two apart from the first",
                |d| vec![0.0, 90.0, 90.0 + d, 200.0],
                vec![0, 1, 2, 3],
            ),
        ];
        // A germ apart from the first at its own arm but in band at a
        // third germ's shorter one: both insertion orders refuse, and with
        // every arm long it is ordered.
        let at = |deg: f64, arm: f64| (germ_at(deg).0, geom_core::test_support::fixture_lever(arm));
        // Twice the escalation threshold at an arm of 1, a fifth of the
        // zero band at an arm of 0.01.
        let d = (2.0 * band.escalate()).to_degrees();
        for (what, germs) in [
            (
                "short third arm, after",
                [at(0.0, 1.0), at(120.0, 0.01), at(360.0 - d, 1.0)],
            ),
            (
                "short third arm, before",
                [at(0.0, 1.0), at(360.0 - d, 1.0), at(120.0, 0.01)],
            ),
        ] {
            let r = germ_order_only(
                &germs,
                &vec![0; germs.len()],
                n,
                (Operand::A, crate::entity::FaceKey::default()),
                band,
            );
            assert!(sectors_coincide(&r), "{what}: {r:?}");
        }
        assert_eq!(
            germ_order_only(
                &[at(0.0, 1.0), at(120.0, 1.0), at(360.0 - d, 1.0)],
                &[0; 3],
                n,
                (Operand::A, crate::entity::FaceKey::default()),
                band
            )
            .ok(),
            Some(vec![0, 1, 2]),
            "short third arm, every arm long"
        );
        for (what, degs, decided) in rows {
            let germs = |d: f64| degs(d).into_iter().map(germ_at).collect::<Vec<_>>();
            assert_eq!(
                germ_order_only(
                    &germs(1.0),
                    &vec![0; germs(1.0).len()],
                    n,
                    (Operand::A, crate::entity::FaceKey::default()),
                    band
                )
                .ok(),
                Some(decided),
                "{what}, 1° apart"
            );
            for d in [1e-10, 1e-12] {
                let r = germ_order_only(
                    &germs(d),
                    &vec![0; germs(d).len()],
                    n,
                    (Operand::A, crate::entity::FaceKey::default()),
                    band,
                );
                assert!(sectors_coincide(&r), "{what}, {d}° apart: {r:?}");
            }
        }
    }

    /// **A bisector run minted after the other run hangs its strut in
    /// its own corner.** The L-prism's reflex corner pierces a cube's
    /// face in two Out runs, one of them the reflex sector's bisector
    /// alone; which run mints first follows the orbit's start. One of
    /// the corner's three starts mints the bisector run second (read
    /// off the classification's records); at every start, every op in
    /// both orders builds. The teeth are those builds and the arm's
    /// `unreachable!`: a corner moved by the other run panics there.
    /// The volumes (equal across starts, inclusion-exclusion) are a
    /// consistency check no mutant of the arm has reached.
    #[test]
    fn a_bisector_run_after_the_other_run_keeps_its_corner() {
        use crate::mass_properties;
        use crate::test_support_fixtures::{mapped_cube, prism};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let profile = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ];
        // The cube of side 4 whose near face holds the corner `(1, 1, 1)`
        // at its centre, its normal tilted 0.05 rad up from the
        // horizontal at 0.37 of a twelfth-turn: two Out runs.
        let (theta, phi) = (std::f64::consts::TAU * 0.37 / 12.0, 0.05_f64);
        let m = [theta.cos() * phi.cos(), theta.sin() * phi.cos(), phi.sin()];
        let cube = {
            let u = {
                let c = [-m[1], m[0], 0.0];
                let l = (c[0] * c[0] + c[1] * c[1]).sqrt();
                [c[0] / l, c[1] / l, 0.0]
            };
            let w = [
                m[1] * u[2] - m[2] * u[1],
                m[2] * u[0] - m[0] * u[2],
                m[0] * u[1] - m[1] * u[0],
            ];
            mapped_cube::<f64>(
                move |x, y, z| {
                    let (a, b, c) = (4.0 * x - 2.0, 4.0 * y - 2.0, 4.0 * z);
                    let at = |i: usize| 1.0 + a * u[i] + b * w[i] + c * m[i];
                    geom_core::Point3::new(at(0), at(1), at(2))
                },
                tol,
            )
        };
        let near = cube
            .faces()
            .map(|(k, _)| k)
            .find(|&f| {
                face_plane(&cube, f).is_some_and(|p| {
                    p.normal.x * m[0] + p.normal.y * m[1] + p.normal.z * m[2] < -0.99
                })
            })
            .expect("the cube's near face, outward along -m");
        let cube_body = cube.clone();
        let cube = crate::finish(crate::Built::of(cube), tol).unwrap();
        let built = prism::<f64>(&profile, 1.0, tol);
        let corner = built.top[3];
        let orbit = built.body.vertex_orbit_linked(corner);
        assert_eq!(orbit.len(), 3, "the reflex corner is trivalent");
        let mut volumes = Vec::new();
        let mut orders = Vec::new();
        for start in &orbit {
            let mut body = built.body.clone();
            body.get_vertex_mut(corner).unwrap().emanating = Some(*start);
            let mut piercing = body.clone();
            let classified = read_vertex_on_face(
                &piercing,
                &cube_body,
                Operand::A,
                super::super::VfContact {
                    vertex: corner,
                    face: near,
                },
                super::super::BooleanOp::Union,
                &super::super::GluedPairs::default(),
                &super::super::ReductionContacts::default(),
                None,
                None,
                None,
                &crate::sector_shape::SlitTips::default(),
                band,
                None,
            )
            .and_then(|read| mint_pierce(&mut piercing, read))
            .unwrap();
            orders.push(
                classified
                    .edges
                    .iter()
                    .filter(|e| e.operand == Operand::A)
                    .map(|e| e.dangling)
                    .collect::<Vec<_>>(),
            );
            let body = crate::finish(crate::Built::of(body), tol).unwrap();
            let volume = |r: Result<crate::BooleanResult<f64>, BooleanError>| {
                r.unwrap().body().map_or(0.0, |b| {
                    mass_properties(&b.body, tol, crate::test_support::pinned_resolution(tol))
                        .unwrap()
                        .met()
                        .expect("the pinned resolution is met")
                        .volume
                })
            };
            volumes.push([
                volume(crate::union(&body, &cube, tol)),
                volume(crate::intersect(&body, &cube, tol)),
                volume(crate::subtract(&body, &cube, tol)),
                volume(crate::union(&cube, &body, tol)),
                volume(crate::intersect(&cube, &body, tol)),
                volume(crate::subtract(&cube, &body, tol)),
            ]);
        }
        let fan_first = vec![false, true];
        assert!(
            orders.iter().filter(|&o| *o == fan_first).count() == 1
                && orders
                    .iter()
                    .all(|o| *o == fan_first || *o == [true, false]),
            "two runs at every start, the bisector's strut minted second at exactly one: \
             {orders:?}"
        );
        let close = |x: f64, y: f64| (x - y).abs() < 1e-9;
        for (k, v) in volumes.iter().enumerate() {
            let [u, i, s, cu, ci, cs] = *v;
            assert!(
                close(u + i, 67.0) && close(cu, u) && close(ci, i),
                "orbit start {k}: union and intersection keep 3 + 64 in both orders: {v:?}"
            );
            assert!(
                close(s, 3.0 - i) && close(cs, 64.0 - i) && i > 0.0 && i < 3.0,
                "orbit start {k}: each difference is its minuend less the intersection: {v:?}"
            );
            assert!(
                v.iter().zip(&volumes[0]).all(|(a, b)| close(*a, *b)),
                "orbit start {k} answers as orbit start 0: {v:?} against {:?}",
                volumes[0]
            );
        }
    }

    /// The node frame the two cap rows read: `n̂ = x̂`, the rays at
    /// `±45°` in the `yz` plane in their turn about `n̂`, sector `i` from
    /// ray `i` to ray `i + 1`; and a cap at the node whose outward normal
    /// is `(c, cos φ, sin φ)`, convex or reflex, with its gap: the sector
    /// its rim's far side lies in, `None` where the rim's line lies on a
    /// ray.
    fn cap_frame(c: f64, phi: f64, convex: bool) -> Option<Rim<f64>> {
        let normal = Vec3::new(c, phi.cos(), phi.sin()).normalize();
        // The gap holds the cap's normal's lean across the tangent plane
        // where the rim is convex, its reverse where reflex.
        let lean = Vec3::new(0.0, normal.y, normal.z) * if convex { 1.0 } else { -1.0 };
        let gap = sector_of(lean)?;
        Some(Rim {
            gap,
            cap: crate::entity::FaceKey::default(),
            normal,
            convex,
            halves: [(0, Vec3::new(0.0, 0.0, 0.0)); 2],
            straight: false,
        })
    }

    /// The sector a direction in the `yz` plane lies in, `None` on a ray.
    fn sector_of(d: Vec3<f64>) -> Option<usize> {
        let (y, z) = (d.y, d.z);
        if (y.abs() - z.abs()).abs() < 1e-9 {
            return None;
        }
        Some(match (z.abs() > y.abs(), z > 0.0, y > 0.0) {
            (true, true, _) => 0,
            (false, _, false) => 1,
            (true, false, _) => 2,
            (false, _, true) => 3,
        })
    }

    /// Every pair of caps over a sweep of normals, both convex and reflex,
    /// either operand A, B's outward normal either way: the cap pairs
    /// whose rims are not tangent and whose gaps are read.
    /// Two caps at a node, their caps' line read, the senses, and B's
    /// outward normal.
    type CapPair = (Rim<f64>, Rim<f64>, CapsLine<f64>, Senses, Vec3<f64>);

    fn cap_pairs() -> Vec<CapPair> {
        let mut out = Vec::new();
        let phis = [0.1, 0.7, 1.3, 2.0, 2.9, 3.6, 4.4, 5.1, 5.9];
        for &(ca, pa) in &[(0.3, 0.1), (-0.5, 1.3), (0.8, 2.9), (0.0, 4.4), (-0.2, 5.9)] {
            for &pb in &phis {
                for (xa, xb) in [(true, true), (true, false), (false, true), (false, false)] {
                    for b_along in [true, false] {
                        let (Some(ra), Some(rb)) = (cap_frame(ca, pa, xa), cap_frame(0.4, pb, xb))
                        else {
                            continue;
                        };
                        let line = ra.normal.cross(rb.normal);
                        let n = Vec3::new(1.0, 0.0, 0.0);
                        let b_out = if b_along { n } else { -n };
                        if line.norm() < 1e-6 || line.dot(n).abs() < 1e-6 {
                            continue;
                        }
                        let line = line.normalize();
                        for agree in [true, false] {
                            let caps = CapsLine {
                                line,
                                up: line.dot(b_out) > 0.0,
                            };
                            out.push((ra, rb, caps, Senses { b_along, agree }, b_out));
                        }
                    }
                }
            }
        }
        out
    }

    /// **Which way two caps' line runs is their stored normals' own answer**
    /// ([`caps_line_of`]), against exact arithmetic on them: caps `3e-10`
    /// apart, turned every way, about a node's normal their line stands
    /// nearly square to. Red where the cross is taken of two vectors, which
    /// reads one pose in ten or so the other way.
    #[test]
    fn two_near_parallel_caps_line_runs_the_way_exact_arithmetic_says() {
        use geom_core::test_support::exact;
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut draw = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            f64::from(u32::try_from(seed >> 32).unwrap()) / f64::from(u32::MAX) * 2.0 - 1.0
        };
        let (mut read, mut past) = (0, 0);
        for _ in 0..2000 {
            let mut way = || Vec3::new(draw(), draw(), draw()).normalize();
            let (a, across) = (way(), way());
            let across = across.cross(a).normalize();
            // As a plane stores them.
            let [a, b] = [a, a + across * 3e-10].map(|v| geom_core::UnitVec3::along(v).get());
            // Their line is `a × across`, and the node's normal is square to
            // it but for a lean both ways about it.
            let line = a.cross(across).normalize();
            let node = (way().cross(line).normalize() + line * (1e-7 * draw())).normalize();
            let [x, y, n] = [a, b, node].map(|v| [v.x, v.y, v.z].map(exact));
            let part = |i: usize, j: usize, k: usize| {
                n[i].times(&x[j].times(&y[k]).minus(&x[k].times(&y[j])))
            };
            let truth = part(0, 1, 2).plus(&part(1, 2, 0)).plus(&part(2, 0, 1));
            let up = truth.sign().is_gt();
            let along = caps_line_of(a, b).dot(node);
            // Nearer than this the line is square to the normal but for the
            // rounding of a dot.
            if along.abs() > 1e-14 {
                read += 1;
                assert_eq!(along > 0.0, up, "{a:?}, {b:?} against {node:?}: {along:e}");
                past += usize::from((a.cross(b).normalize().dot(node) > 0.0) != up);
            }
        }
        assert!(read > 1900, "{read}");
        assert!(
            past > 50,
            "the poses part the two readings: {past} of {read}"
        );
    }

    /// **A rim half's side of the partner's cap** is read off the caps'
    /// line ([`rim_half_in_cap`]): against the half's own direction (the
    /// rim's line `±n̂ × n_c` lying in the sector) dotted with the
    /// partner's outward normal, over every cap pair.
    #[test]
    fn a_rim_halfs_side_of_the_partners_cap_is_the_caps_lines_reading() {
        let n = Vec3::new(1.0, 0.0, 0.0);
        let pairs = cap_pairs();
        assert!(
            pairs.len() > 300,
            "the sweep reaches its pairs: {}",
            pairs.len()
        );
        for (ra, rb, caps, senses, _) in pairs {
            for (operand, own, partner) in [(Operand::A, ra, rb), (Operand::B, rb, ra)] {
                let r = n.cross(own.normal);
                for half in [r, -r] {
                    let Some(q) = sector_of(half) else {
                        continue;
                    };
                    let truth = half.dot(partner.normal) < 0.0;
                    assert_eq!(
                        rim_half_in_cap(operand, &own, q, caps, senses),
                        truth,
                        "{operand:?}'s rim half in sector {q} (gap {}, convex {}), \
                         partner normal {:?}",
                        own.gap,
                        own.convex,
                        partner.normal
                    );
                }
            }
        }
    }

    /// **The ray of the caps' line in each cap** ([`caps_line_into`]):
    /// the cap stands on its wall's material side of the tangent plane
    /// across a convex rim, on the other across a reflex one, so the ray
    /// lies against the operand's outward normal where convex and along it
    /// where reflex.
    #[test]
    fn the_caps_line_leaves_into_each_cap_on_its_rims_side() {
        for (ra, rb, caps, senses, b_out) in cap_pairs() {
            for (operand, rim) in [(Operand::A, ra), (Operand::B, rb)] {
                let out = if operand == Operand::B || senses.agree {
                    b_out
                } else {
                    -b_out
                };
                let along = caps.line.dot(out) > 0.0;
                let truth = along != rim.convex;
                assert_eq!(
                    caps_line_into(operand, &rim, caps, senses),
                    truth,
                    "{operand:?}'s cap (convex {}), the line {:?}, its outward normal {out:?}",
                    rim.convex,
                    caps.line
                );
            }
        }
    }

    /// **Two arcs holding no edge in one corner hang in their order**
    /// ([`Fan::arcs`], [`Fan::hang`]): at a cube's corner, a fan whose two
    /// runs are each one stand-in in the corner after the same edge, the
    /// first nearer it. The later arc is hung first, before the next
    /// edge, and the earlier before its strut, so the struts stand in the
    /// corner in their arcs' order and neither mint finds its corner
    /// moved.
    #[test]
    fn two_bare_arcs_in_one_corner_hang_in_their_order() {
        let cube = crate::test_support_fixtures::prism::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            1.0,
            geom_core::Tol::witness(),
        );
        let mut body = cube.body;
        let v = cube.bottom[0];
        let first = body
            .half_edges()
            .find(|(_, h)| h.start == v)
            .map(|(k, _)| k)
            .unwrap();
        let second = body.orbit_step(first).unwrap();
        let third = body.orbit_step(second).unwrap();
        assert_eq!(
            body.orbit_step(third),
            Some(first),
            "a cube's corner has three edges"
        );
        let entry = |he, real, moved| FanEntry {
            he,
            real,
            inside: moved,
            moved,
            on: false,
        };
        let face = crate::entity::FaceKey::default();
        let germ = |i, before| FanGerm {
            germ: NodeGerm::OnRay(i),
            before,
            face,
            along: None,
        };
        let fan = Fan {
            entries: vec![
                entry(first, true, false),
                entry(first, false, true),
                entry(first, false, false),
                entry(first, false, true),
                entry(second, true, false),
                entry(third, true, false),
            ],
            germs: vec![germ(0, 1), germ(1, 2), germ(2, 3), germ(3, 4)],
        };
        let runs = [
            (NodeGerm::OnRay(0), NodeGerm::OnRay(1)),
            (NodeGerm::OnRay(2), NodeGerm::OnRay(3)),
        ];
        let arcs = fan.arcs(&runs).unwrap();
        assert_eq!(
            arcs.iter().map(|&(run, _)| run).collect::<Vec<_>>(),
            [1, 0],
            "the later arc in the corner first"
        );
        let mut struts = BTreeMap::new();
        fan.hang(
            &mut body,
            v,
            &arcs,
            NewVertexSide::Above,
            |run, mint, dangling| {
                assert!(dangling, "run {run}'s strut dangles");
                struts.insert(run, [mint.created.he_plus, mint.created.he_minus]);
                Ok(())
            },
        )
        .unwrap();
        let struts: BTreeMap<usize, Option<HalfEdgeKey>> = struts
            .into_iter()
            .map(|(run, halves)| {
                let leaving = halves
                    .into_iter()
                    .find(|&he| body.get_half_edge(he).is_some_and(|h| h.start == v));
                (run, leaving)
            })
            .collect();
        let after_first: Vec<_> = core::iter::successors(Some(first), |&he| body.orbit_step(he))
            .skip(1)
            .take(3)
            .map(Some)
            .collect();
        assert_eq!(
            after_first,
            [struts[&0], struts[&1], Some(second)],
            "the corner after the first edge holds run 0's strut, run 1's, then the next edge"
        );
    }

    /// **A line lying in the partner's cap is on its bound**: a rod's two
    /// seam halves at a node, each lying along the trace in a sector the
    /// partner's rim cuts, over every gap, rim kind, sense and operand.
    /// Where the partner's wall leaves its class to the cap, each is `on`
    /// and folds by [`super::super::sectors::fold_on_bound`] between the
    /// halves of its sector either side of the cap;
    /// a germ beside it runs along it; and the fan has a germ along a
    /// seam in some pose of each rim kind.
    #[test]
    fn a_line_lying_in_the_partners_cap_folds_and_names_its_germ() {
        use slotmap::KeyData;
        let face = crate::entity::FaceKey::default();
        let he = |k: u64| HalfEdgeKey::from(KeyData::from_ffi((1 << 32) | k));
        let mut along_seen = [false; 2];
        for gap in 0..4 {
            for convex in [true, false] {
                let partner = Rim::<f64> {
                    gap,
                    cap: face,
                    normal: Vec3::new(0.0, 0.0, 1.0),
                    convex,
                    halves: [(0, Vec3::new(0.0, 1.0, 0.0)); 2],
                    straight: false,
                };
                let seams = [he(1), he(2)];
                let star = SiteStar::<f64> {
                    reals: vec![
                        (seams[0], (gap + 1) % 4, NodeCorner::Wall(face)),
                        (seams[1], (gap + 3) % 4, NodeCorner::Wall(face)),
                    ],
                    rim: None,
                };
                for (operand, along, agree, sectors) in [Operand::A, Operand::B]
                    .into_iter()
                    .flat_map(|o| [true, false].map(|a| (o, a)))
                    .flat_map(|(o, a)| [true, false].map(|g| (o, a, g)))
                    .flat_map(|(o, a, g)| [[0, 2], [1, 3]].map(|s| (o, a, g, s)))
                {
                    let cut = format!(
                        "{operand:?}, gap {gap}, convex {convex}, along {along}, agree {agree}, \
                         runs {sectors:?}"
                    );
                    let fan = site_fan(
                        operand,
                        &star,
                        Some(partner),
                        (&|_| None, &|h| seams.contains(&h).then_some(Sign::Zero)),
                        (face, face),
                        (along, agree, sectors),
                    )
                    .unwrap_or_else(|e| panic!("{cut}: {e:?}"));
                    let m = fan.entries.len();
                    let code = |e: &FanEntry| {
                        if e.inside {
                            SideCode::In
                        } else {
                            SideCode::Out
                        }
                    };
                    for (k, e) in fan.entries.iter().enumerate() {
                        if !e.real {
                            continue;
                        }
                        // On where the cap decides: inside the partner's
                        // wall across a convex rim, outside across a reflex.
                        let q = star.reals.iter().find(|r| r.0 == e.he).unwrap().1;
                        let cap_decides = wall_inside(operand, q, sectors, agree) == convex;
                        assert_eq!(e.on, cap_decides, "{cut}: whether the seam half {k} is on");
                        if !e.on {
                            continue;
                        }
                        let (before, after) =
                            (&fan.entries[(k + m - 1) % m], &fan.entries[(k + 1) % m]);
                        assert!(
                            !before.real && !after.real && code(before) != code(after),
                            "{cut}: the seam half {k} parts its sector across the cap"
                        );
                        assert_eq!(
                            code(e),
                            super::super::sectors::fold_on_bound(code(before), code(after)),
                            "{cut}: the seam half {k} folds"
                        );
                    }
                    for g in &fan.germs {
                        let beside = [g.before, (g.before + m - 1) % m]
                            .into_iter()
                            .find(|&j| fan.entries[j].on)
                            .map(|j| fan.entries[j].he);
                        assert_eq!(g.along, beside, "{cut}: {:?}'s edge", g.germ);
                        if g.along.is_some() {
                            assert!(
                                matches!(g.germ, NodeGerm::Trace(o, _) if o == operand.other()),
                                "{cut}: a germ along a seam is the partner's trace, got {:?}",
                                g.germ
                            );
                            along_seen[usize::from(convex)] = true;
                        }
                    }
                }
            }
        }
        assert_eq!(
            along_seen,
            [true, true],
            "a germ runs along a seam beside a reflex and a convex rim"
        );
    }

    /// **A rimless site with every edge in one sector refuses by name.**
    /// Which corner of its orbit goes the long way round, crossing all
    /// four rays, is not read, so the fan refuses `EdgesInOneSector`
    /// before its walk, which would cross no ray and find the orbit not
    /// turning through the node (`ClassificationInvariant`).
    #[test]
    fn a_rimless_site_with_every_edge_in_one_sector_refuses_by_name() {
        let face = crate::entity::FaceKey::default();
        let he = HalfEdgeKey::default();
        let star = SiteStar::<f64> {
            reals: vec![
                (he, 1, NodeCorner::Wall(face)),
                (he, 1, NodeCorner::Wall(face)),
            ],
            rim: None,
        };
        for operand in [Operand::A, Operand::B] {
            let fan = site_fan(
                operand,
                &star,
                None,
                (&|_| None, &|_| None),
                (face, face),
                (true, true, [0, 2]),
            );
            assert!(
                matches!(
                    fan.as_ref().err(),
                    Some(BooleanError::NodeUnbuilt {
                        why: super::super::NodeWhy::EdgesInOneSector(named),
                        ..
                    }) if *named == operand
                ),
                "{operand:?}: got {:?}",
                fan.err()
            );
        }
    }
}

#[cfg(test)]
#[path = "vtxfac_spline_rows.rs"]
mod vtxfac_spline_rows;

#[cfg(test)]
#[path = "vtxfac_review_rows.rs"]
mod vtxfac_review_rows;

#[cfg(test)]
#[path = "vtxfac_held_carrier_rows.rs"]
mod vtxfac_held_carrier_rows;

#[cfg(test)]
#[path = "vtxfac_tied_solids_rows.rs"]
mod vtxfac_tied_solids_rows;
