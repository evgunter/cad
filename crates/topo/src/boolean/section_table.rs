//! **The section table**: the section of every cross-operand surface
//! pair whose faces' boxes meet and whose kinds the section value builds
//! ([`geom_brep::pair_section()`]), read once per operation at the glue
//! door ([`super::glue::section_door`]) and held on the reduction.
//!
//! Keyed by surface pair, A's surface then B's: two faces on one carrier
//! share its geometry, so the pieces a split leaves of one face, and the
//! faces of one solid that share a carrier, read one section, and chords
//! meeting at a vertex cut the same bits. Its readers:
//!
//! - the coincidence records ([`super::glue::section_door`]): a pair
//!   whose section stands on a coincidence decided `Zero` is recorded
//!   from it, never by a second reading;
//! - the interior-loop guard ([`super::section_cert::of_pair_section`]),
//!   which takes the pair's components, counted or carried, and decides
//!   its verdict from them with the reduction's events, so the verdict is
//!   the guard's, not the table's;
//! - the germ mint ([`super::join::germ_branch`]), which takes a site's
//!   component, its foot's on the carried section;
//! - the join's matcher, which takes a site's foot once per germ
//!   ([`SectionTable::germ_foot`]): on its component of the carried
//!   section, or on the closed conic of the conic edge the germ runs
//!   along; keyed by the germ's operand, its half-edge and the pair it
//!   was read on, and held with the lane that read it ([`FootLane`]).
//!
//! A pair the value reads elsewhere in its pose is held as the value's
//! own where its door lists the components on the value
//! ([`geom_brep::ClosedDoor::on_the_value`]: a cone with a sphere or a
//! torus on its axis, two cones of one aperture on parallel axes), its
//! section or its refusal. Any other (two planes, two cones through one
//! apex, a pair no reading classifies) is handed to no reader as a
//! section or a refusal, and the table says that it is one
//! ([`SectionTable::read_elsewhere`]), so a reader can tell it from a
//! pair no door read.
//!
//! **The record holds the decisions a section stands on once** ([`Kept`]).
//! The first ask that the record keeps holds them, and that need not be the
//! ask that took the reading. The glue door reads each pair, asks it for its
//! coincidences alone, and leaves nothing for a pair that has none
//! ([`super::glue::section_door`]). A germ's foot
//! ([`SectionTable::germ_foot`]) is held with no record of its own: the join
//! asks for it, inside no search.
//!
//! A pair the value classifies without a march is classified when the
//! table is built; a spline wall is held unread and classified on its
//! first read, against an implicit partner ([`SectionReader::hold`]) or
//! another spline wall ([`SectionReader::hold_splines`]). Two spline walls
//! are read with the rows and corners their faces share handed in: facts
//! of the two walls, gathered over every face pair on them (the corners that
//! stand on a side once the sweep has decided where the vertices land,
//! [`SectionTable::hold_landings`]), so the pair's
//! key is still its surfaces and the guard and the join read one section. A
//! pair is read whole and carried on its first read that needs a carrier
//! or a list no closed form counts, through the scalar's march door
//! ([`crate::AtRestPolicy::ssi_lane`]) held from the build: so only a
//! pair with a germ, one the guard reads whose components are the
//! march's, or one whose section may cross a closed wall's seam inside both
//! its faces ([`super::node::mint_joints`]), is ever marched. The table is read
//! through a [`SectionReader`], which takes the operation's one band and
//! one region at its making, so every pair is classified and carried at
//! that band. A pair that `geom_brep::reads_its_own_region` (which names
//! the traced kinds left out) is read over the region its own faces can
//! share (C3), which the glue door builds and hands it as a cover
//! ([`SectionReader::read`], [`PairRegion`], `glue::section_door`); any
//! other pair over the region [`PairRegion::without_its_own`] names: the
//! operation's for a traced pair, none for any other. The readers outside the
//! table read a held pair across its region's ball, and a pair the table
//! does not hold across the operation's ([`SectionTable::pair_ball`]). An
//! empty table (`Default`) is a reduction that read no section: a
//! sweep-only door's.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;

use geom_brep::{
    CarriedComponent, CarriedSection, CarryError, ExtentBall, PairSection, SectionError, SiteFoot,
    SiteRefusal,
};
use geom_core::k_stats::{CandidateRead, SearchSite, read_candidate};
use geom_core::{Band, Real};

use super::spline_known::{self, Known};
use super::{BooleanError, Operand};
use crate::body::Body;
use crate::entity::{EntityId, FaceKey, HalfEdgeKey};
use crate::geometry::SurfaceKey;
use crate::kept_reading::Kept;
use crate::live::proven;

/// [`SectionTable::hold_landings`]' face pairs.
const LANDED_PAIRS: SearchSite = SearchSite::new(
    "bool_landed_pairs",
    "the face pairs of two spline walls, read for a corner of one on a side of the other",
);

/// One component's seating ([`PairSection::seat`]).
type Seated<T> = Result<CarriedComponent<T>, CarryError>;

/// One surface pair's section, and what it is classified from: its
/// surfaces, A's then B's, the region its reader asked it over (a ball,
/// and the cover of where the pair's own faces can share where its
/// reader holds one, C3), and the band its reader asked it at (the
/// table's one band), which it is carried at.
#[derive(Debug)]
struct Held<T: Real> {
    surfaces: (geom::Surface<T>, geom::Surface<T>),
    /// For two spline walls, what the faces on them share: every face
    /// pair's, gathered while the table is built
    /// ([`SectionReader::hold_splines`]).
    shared: Option<Shared<T>>,
    region: Over<T>,
    band: Band,
    /// The pair's classification, on the first ask: the door's own, or
    /// the first reader's for a pair held unread ([`SectionReader::hold`]).
    /// Its section or its refusal, and `None` for a pair whose section the
    /// value reads elsewhere ([`geom_brep::SectionRead::Elsewhere`]) and
    /// whose door lists no components on the value.
    read: Kept<Option<Result<PairSection<T>, SectionError>>>,
    /// The section read whole where its classification reaches
    /// ([`PairSection::read_whole`]), on the first read that needs its
    /// list ([`SectionTable::listed`]).
    whole: Kept<Result<PairSection<T>, SectionError>>,
    carried: Kept<Result<CarriedSection<T>, CarryError>>,
    /// Each carried component, seated on the first ask for it
    /// ([`SectionTable::seated`]).
    seated: OnceCell<Vec<Kept<Seated<T>>>>,
}

/// What the faces on two spline walls share.
#[derive(Debug)]
struct Shared<T: Real> {
    known: Known<T>,
    /// The face pairs on the two walls the door asked, A's then B's, each
    /// with its refusal where it shares a row which did not certify.
    faces: BTreeMap<(FaceKey, FaceKey), Option<BooleanError>>,
}

impl<T: Real> Default for Shared<T> {
    fn default() -> Self {
        Self {
            known: Known::default(),
            faces: BTreeMap::new(),
        }
    }
}

/// **The region a door hands a pair to be read over**
/// ([`SectionReader::read`]).
#[derive(Clone, Debug)]
pub(super) enum PairRegion<T: Real> {
    /// The region the pair's own faces can share (C3), held as a cover:
    /// `glue::section_door`'s `pair_domains`, for a pair that
    /// `geom_brep::reads_its_own_region`.
    Own(geom::cover::Cover<T>),
    /// The operation's region (C5): a traced pair that does not read its
    /// own yet (`geom_brep::reads_its_own_region`), or one of whose face
    /// pairs has a cover on neither side (`glue::pair_domains`).
    Operation,
    /// No region: a pair not traced in ℝ³, none of whose arms reads one
    /// (every arm that reads a region is traced,
    /// [`geom_brep::pair_section::reads_region`]).
    Unread,
}

impl<T: Real> PairRegion<T> {
    /// **The region a pair of kinds `ka` and `kb` with none of its own is
    /// read over**: the operation's for a pair traced in ℝ³
    /// ([`geom_brep::pair_section::traced_in_r3`]; every arm that reads a
    /// region is one, [`geom_brep::pair_section::reads_region`]), none for
    /// any other. The one place the door's fallback is spelled
    /// (`glue::section_door`), and the one producer of
    /// [`Self::Operation`] outside rows that build a reader by hand.
    pub(super) fn without_its_own(ka: geom::SurfaceKind, kb: geom::SurfaceKind) -> Self {
        if geom_brep::pair_section::traced_in_r3(ka, kb) {
            Self::Operation
        } else {
            Self::Unread
        }
    }
}

/// **The region a held pair is read over**: a ball (the operation's, or
/// none), or the cover of where the pair's own faces can share (C3,
/// [`geom_brep::pair_section_over`]) with its ball, read once
/// ([`Over::cover`]), which a door listing the pair on the value reads.
#[derive(Debug)]
enum Over<T: Real> {
    Ball(Option<ExtentBall<T>>),
    Cover {
        cover: geom::cover::Cover<T>,
        ball: ExtentBall<T>,
    },
}

/// **What a held pair was read over**, for a row ([`SectionTable::held_over`]).
#[cfg(test)]
#[derive(Debug)]
pub(super) enum HeldOver<'a, T: Real> {
    /// The cover of where its own faces can share ([`PairRegion::Own`]).
    Own(&'a geom::cover::Cover<T>),
    /// A ball: the operation's, or none.
    Ball,
}

impl<T: Real> Over<T> {
    /// A cover and its ball.
    fn cover(cover: geom::cover::Cover<T>) -> Self {
        Self::Cover {
            ball: ExtentBall::of_cover(&cover),
            cover,
        }
    }

    /// The region's ball.
    fn ball(&self) -> Option<ExtentBall<T>> {
        match self {
            Self::Ball(ball) => *ball,
            Self::Cover { ball, .. } => Some(*ball),
        }
    }
}

impl<T: crate::props::AtRestPolicy> Held<T> {
    fn new((sa, sb): (&geom::Surface<T>, &geom::Surface<T>), region: Over<T>, band: Band) -> Self {
        Self {
            surfaces: (sa.clone(), sb.clone()),
            shared: None,
            region,
            band,
            read: Kept::new(),
            whole: Kept::new(),
            carried: Kept::new(),
            seated: OnceCell::new(),
        }
    }

    /// **The pair's classification**, through `lane`, read on the first
    /// ask and kept.
    fn read(&self, lane: Option<T::SsiLane>) -> &Option<Result<PairSection<T>, SectionError>> {
        let (sa, sb) = &self.surfaces;
        self.read.get(|| {
            if let Some(Shared { known, .. }) = &self.shared {
                let known = known.pair().clone();
                return Some(geom_brep::spline_pair_section(
                    sa, sb, known, lane, self.band,
                ));
            }
            let read = match &self.region {
                Over::Cover { cover, .. } => {
                    geom_brep::pair_section_over(sa, sb, Some(cover.clone()), lane, self.band)
                }
                &Over::Ball(ball) => geom_brep::pair_section(sa, sb, ball, lane, self.band),
            };
            match read {
                Ok(geom_brep::SectionRead::Built(section)) => Some(clear_of_poles(section)),
                // A door that lists the pair's components on the value (a
                // cone with a coaxial sphere or torus, two cones of one
                // aperture on parallel axes) is held as the value's own:
                // its pose read once, where the value decided it.
                Ok(geom_brep::SectionRead::Elsewhere(door)) => {
                    let read = door.on_the_value(sa, sb, self.region.ball(), self.band);
                    assert!(
                        read.is_some() || geom_brep::SplineImplicitPose::of(sa, sb).is_none(),
                        "the value builds every spline × implicit pair it holds"
                    );
                    read
                }
                Err(e) => Some(Err(e)),
            }
        })
    }
}

/// **`section`, where the Boolean reads it**: a plane through a pole of a spline
/// wall is not, though the split cuts along it
/// (`work/splice/a-boolean-with-a-plane-through-a-spline-walls-pole-refuses.md`).
///
/// # Errors
///
/// [`SectionError::Unaccounted`] for that section.
pub(super) fn clear_of_poles<T: geom_core::Decide>(
    section: PairSection<T>,
) -> Result<PairSection<T>, SectionError> {
    if section.through_a_pole() {
        return Err(SectionError::Unaccounted {
            cause:
                "a point that a side of the wall's chart collapses to is on the plane, and only \
                    a split reads the section from there yet"
                    .into(),
        });
    }
    Ok(section)
}

/// **The table's key**: A's surface, then B's. Both are keys of their
/// own body's arena, and the two arenas reuse keys, so the order is the
/// whole of the key's meaning. The two bodies are one type, so the
/// order is not a type: every reader names A's face then B's, the
/// `(fa, fb)` order of every face-pair reading in the Boolean, and the
/// key is made in one place ([`SectionTable::key`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct PairKey {
    a: SurfaceKey,
    b: SurfaceKey,
}

/// **A germ's place on its section as its mint reads it**
/// ([`geom_brep::LeftAlong::Arc`]).
#[derive(Clone, Copy, Debug)]
pub(in crate::boolean) struct GermPlace<T: Real> {
    /// The site's foot: at a joint, the end of the arc that the germ leaves
    /// along.
    pub(in crate::boolean) foot: SiteFoot<T>,
    /// Whether the germ leaves a joint or a pole forward along that arc;
    /// `None` off both, where the join reads it.
    pub(in crate::boolean) up: Option<bool>,
}

/// A germ's place on its section: its site's foot, and whether it leaves
/// that foot toward increasing parameter ([`SectionTable::germ_foot`]).
#[derive(Clone, Copy, Debug)]
pub(in crate::boolean) struct GermFoot<T: Real> {
    pub(in crate::boolean) foot: SiteFoot<T>,
    pub(in crate::boolean) up: bool,
}

/// **Which lane read a germ's foot** ([`SectionTable::germ_foot`]): the
/// carried lane, on a component of the pair's carried section, or the
/// edge lane, on the closed conic of the conic edge the germ runs along
/// (`join::edge_foot`). A germ rides one lane, so a foot held from one
/// and asked by the other is a desync, never the other lane's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::boolean) enum FootLane {
    /// A component of the pair's carried section.
    Carried,
    /// The closed conic of a conic edge.
    Edge,
}

/// A germ's foot as the cache holds it: the lane that read it, and its
/// reading. Beside the place that the germ holds from its mint
/// (`HalfGerm::place`), it holds the way the germ leaves along its carrier,
/// and both for a germ whose mint read no foot.
type HeldFoot<T> = (FootLane, Result<GermFoot<T>, FootRefusal>);

/// Why a germ has no place on its section.
#[derive(Clone, Debug)]
pub(in crate::boolean) enum FootRefusal {
    /// The site's own reading.
    Site(SiteRefusal),
    /// The germ's heading along its component, undecided.
    Heading(geom_core::Escalation<super::join::GermJoinRead>),
    /// A desync between the germ and its section.
    Desync(&'static str),
}

/// **A germ's key in the foot cache**: the operand whose half-edge
/// faces the germ, that half-edge, and the pair the foot is read on.
/// The two operands' arenas reuse keys, so the half-edge alone does not
/// name a germ; and the pair is the section the foot lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct FootKey {
    side: Operand,
    he: HalfEdgeKey,
    pair: PairKey,
}

/// **What a refused section is to a search that asks a pair's section for
/// something**: its coincidences (`glue::section_door`) or its nodes
/// (`node::mint_nodes`).
///
/// Only two carriers decided one surface are an answer: they have no
/// section, so it holds neither, at every member of a box that decides the
/// coincidence. Whether they are one is the glue's to record. Every other
/// refusal leaves the pair unread.
pub(super) fn sectionless(why: &SectionError) -> CandidateRead {
    use CandidateRead::{Clear, Unread};
    match why {
        SectionError::CoincidentSurfaces => Clear,
        // Undecided: a member may read a section.
        SectionError::Escalated(_) | SectionError::ApexStandOff(_) => Unread,
        // The allowed work ran out, or the accounting did not close.
        SectionError::Spent(_) | SectionError::Unaccounted { .. } => Unread,
        // No arm is built, or none at this scalar.
        SectionError::RoutesToGeneralRung { .. } | SectionError::NoMarch { .. } => Unread,
        // The section exists, by its pose, and was not built: its curve has
        // no size or no carrier here.
        SectionError::Carrier(_) | SectionError::Size { .. } | SectionError::Spiric(_) => Unread,
        // A reading decided Zero, which stops the count and answers nothing:
        // where the components pinch there may be a node.
        SectionError::Pinched { .. }
        | SectionError::Unordered { .. }
        | SectionError::ConeAtTheBand { .. } => Unread,
        // A caller's defect, or an operand that does not read.
        SectionError::WrongLane { .. }
        | SectionError::NoRegion { .. }
        | SectionError::DegenerateOperand { .. } => Unread,
    }
}

/// **The section table** (module docs).
#[derive(Debug)]
pub(in crate::boolean) struct SectionTable<T: crate::props::AtRestPolicy> {
    pairs: BTreeMap<PairKey, Held<T>>,
    lane: Option<T::SsiLane>,
    region: Option<ExtentBall<T>>,
    feet: RefCell<BTreeMap<FootKey, HeldFoot<T>>>,
    /// Whether a glue door read the table ([`Self::reader`]), not a
    /// sweep-only door's empty one (`Default`).
    at_a_door: bool,
}

/// **The table's one reader**: it reads pairs into a table at the band
/// it was made with, so one table holds one band
/// ([`SectionTable::reader`]); [`Self::finish`] hands the table on.
#[derive(Debug)]
pub(in crate::boolean) struct SectionReader<T: crate::props::AtRestPolicy> {
    table: SectionTable<T>,
    band: Band,
}

impl<T: crate::props::AtRestPolicy> Default for SectionTable<T> {
    fn default() -> Self {
        Self {
            pairs: BTreeMap::new(),
            lane: None,
            region: None,
            feet: RefCell::new(BTreeMap::new()),
            at_a_door: false,
        }
    }
}

impl<T: crate::props::AtRestPolicy> SectionReader<T> {
    /// Reads surface `ka` of A against `kb` of B at the reader's band,
    /// the band the pair is classified and carried at, through the
    /// table's march door: the section on the pair's first read, the held
    /// one after, at the same band. The pair is read over `domain`, the
    /// region its door hands it ([`PairRegion`]): for a pair traced in
    /// ℝ³, the region its own faces can share (C3, `glue::section_door`'s
    /// `pair_domains`), held as a cover ([`geom_brep::pair_section_over`]),
    /// or the operation's region where the door reads it over that; for
    /// any other, none. `None` where
    /// the value does not build the kind pair. The glue door holds two splines
    /// unread ([`Self::hold_splines`]), with the rows and corners they share.
    pub(super) fn read(
        &mut self,
        (ka, sa): (SurfaceKey, &geom::Surface<T>),
        (kb, sb): (SurfaceKey, &geom::Surface<T>),
        domain: PairRegion<T>,
    ) -> Option<&Result<PairSection<T>, SectionError>> {
        let region = match domain {
            PairRegion::Own(cover) => Over::cover(cover),
            PairRegion::Operation => Over::Ball(self.table.region),
            PairRegion::Unread => Over::Ball(None),
        };
        let (lane, band) = (self.table.lane, self.band);
        self.table
            .pairs
            .entry(PairKey { a: ka, b: kb })
            .or_insert_with(|| Held::new((sa, sb), region, band))
            .read(lane)
            .as_ref()
    }

    /// **Holds surface `sa` of A against `sb` of B, a spline wall and a
    /// partner with an implicit residual** ([`geom_brep::SplineImplicitPose`]),
    /// unread: its classification marches, and it decides no coincidence
    /// the door records, so it is read on its first reader's ask, at the
    /// reader's band and through the table's march door, and an operation
    /// that refuses before any reader asks never marches it.
    pub(super) fn hold(
        &mut self,
        (ka, sa): (SurfaceKey, &geom::Surface<T>),
        (kb, sb): (SurfaceKey, &geom::Surface<T>),
    ) {
        let band = self.band;
        self.table
            .pairs
            .entry(PairKey { a: ka, b: kb })
            .or_insert_with(|| Held::new((sa, sb), Over::Ball(None), band));
    }

    /// **Holds surface `sa` of A against `sb` of B, two spline walls, with
    /// what their faces `fa` and `fb` share handed in** ([`Known`]):
    /// unread, as [`Self::hold`] holds a wall against an implicit partner.
    /// Each face pair on the two walls adds what it shares, so the one
    /// reading takes them all: a row or a corner is a fact of the walls,
    /// and a reading with more of them reads the same section or refuses
    /// less. `settled` is the face pairs the operation settled one
    /// carrier. A row whose certificate refuses is not handed in, and its
    /// refusal is kept for the face pair it was asked of
    /// ([`SectionTable::uncertified`]): another pair on the walls has no
    /// edge there, and is read as it would be alone.
    ///
    /// **A row handed in is still in the section.** The reading lists it,
    /// a component that ends on a side of each wall and has no carrier
    /// ([`geom_brep::NoCarrier::RowRegion`]), so a reader that asks for one
    /// there refuses by name and none reads the walls as apart. Nor can it
    /// run through the inside of a face it was not read off: it lies along
    /// a side of both charts, and no face reaches past its chart.
    ///
    /// **The corners of one wall that stand on a side of the other come
    /// later** ([`SectionTable::hold_landings`]), since the sweep decides
    /// them and it runs after the door. The walls stay unread until then: the
    /// readers of their section (the reduction's germs, the guard and the
    /// join) all come after the sweep, which holds the table mutably while it
    /// runs ([`super::reduce::sweep_and_settle`]), so none can read it early.
    ///
    /// Answers how the pair was read: unread where a row it shares did not
    /// certify, and standing otherwise, never clear, since the section is
    /// read later on what was decided here.
    pub(super) fn hold_splines(
        &mut self,
        (a, fa, ka, sa): (&Body<T>, FaceKey, SurfaceKey, &geom::Surface<T>),
        (b, fb, kb, sb): (&Body<T>, FaceKey, SurfaceKey, &geom::Surface<T>),
        settled: &[(FaceKey, FaceKey)],
    ) -> CandidateRead {
        let band = self.band;
        let held = self
            .table
            .pairs
            .entry(PairKey { a: ka, b: kb })
            .or_insert_with(|| Held::new((sa, sb), Over::Ball(None), band));
        let Shared { known, faces } = held.shared.get_or_insert_default();
        let refused =
            spline_known::add_shared(known, (a, fa, sa), (b, fb, sb), settled, band).err();
        let read = match refused {
            Some(_) => CandidateRead::Unread,
            None => CandidateRead::Stands,
        };
        faces.insert((fa, fb), refused);
        read
    }

    /// The table read.
    pub(in crate::boolean) fn finish(self) -> SectionTable<T> {
        self.table
    }
}

impl<T: crate::props::AtRestPolicy> SectionTable<T> {
    /// The reader of a table that classifies every pair at `band`, the
    /// operation's, and carries through `lane`.
    pub(in crate::boolean) fn reader(
        lane: Option<T::SsiLane>,
        region: Option<ExtentBall<T>>,
        band: Band,
    ) -> SectionReader<T> {
        SectionReader {
            table: Self {
                lane,
                region,
                at_a_door: true,
                ..Self::default()
            },
            band,
        }
    }

    /// **Hands every pair of spline walls the corners of one that stand on a
    /// side of the other** ([`spline_known::add_stands`]), as the sweep of `a`
    /// and `b` ends, `landed` where it decided each vertex inside an edge
    /// ([`super::Mints::landed`]). Each face pair the door held the walls for
    /// is asked. [`SectionReader::hold_splines`] says why it is apart.
    pub(super) fn hold_landings(&mut self, a: &Body<T>, b: &Body<T>, landed: &[super::Landed]) {
        if landed.is_empty() {
            return;
        }
        for (at, held) in self.pairs.values_mut().enumerate() {
            let Some(Shared { known, faces }) = &mut held.shared else {
                continue;
            };
            let ((sa, sb), band) = (&held.surfaces, held.band);
            for (k, &(fa, fb)) in faces.keys().enumerate() {
                read_candidate(LANDED_PAIRS, [at, k], || {
                    spline_known::add_stands(known, (a, fa, sa), (b, fb, sb), landed, band);
                    // Standing, never clear, as the door's reading of the
                    // pair is: the section is read later on what is decided
                    // here.
                    (CandidateRead::Stands, ())
                });
            }
        }
    }

    /// The corners that stand on a side, held for these two faces' walls.
    #[cfg(test)]
    pub(super) fn stands(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
    ) -> &[geom_brep::ssi::PairStand<T>] {
        let shared = self.pairs[&Self::key(a, b)].shared.as_ref();
        shared.map_or(&[], |s| &s.known.pair().stands)
    }

    /// **The ball a pair of A's face `fa` and B's `fb` is read across**
    /// by a reader outside the table (the interior-loop guard's own
    /// classifier, `ops::pair_verdict`; the sphere cut-in's loop,
    /// `interior_cuts::loop_cut_in`): a held pair's region's ball, the
    /// region its own faces can share (C3) where its door handed it one,
    /// and for a pair the table does not hold the operation's region
    /// ([`Self::region_for`]), which no door narrowed.
    pub(super) fn pair_ball(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
    ) -> Option<ExtentBall<T>> {
        match self.pairs.get(&Self::key(a, b)) {
            Some(held) => held.region.ball(),
            None => {
                let kind =
                    |(body, f): (&Body<T>, FaceKey)| body.proven_face(f).expect_described().kind();
                self.region_for(kind(a), kind(b))
            }
        }
    }

    /// Whether a reader has asked for the section of a pair held
    /// ([`SectionReader::hold`]).
    #[cfg(test)]
    pub(super) fn is_read(&self, a: (&Body<T>, FaceKey), b: (&Body<T>, FaceKey)) -> bool {
        self.pairs[&Self::key(a, b)].read.is_taken()
    }

    /// **What a held pair was read over** (C3), `None` for a pair the
    /// table does not hold.
    #[cfg(test)]
    pub(super) fn held_over(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
    ) -> Option<HeldOver<'_, T>> {
        self.pairs
            .get(&Self::key(a, b))
            .map(|held| match &held.region {
                Over::Cover { cover, .. } => HeldOver::Own(cover),
                Over::Ball(_) => HeldOver::Ball,
            })
    }

    /// **The operation's region, for a pair of kinds `ka` and `kb`** (C3,
    /// C5): the ball where the operands' covers meet, for a pair the door
    /// would read over it ([`PairRegion::without_its_own`]), and none
    /// otherwise. Every pair the table
    /// holds is read over the region its door handed it
    /// ([`SectionReader::read`]); this one serves only a pair the table
    /// does not hold ([`Self::pair_ball`]).
    pub(super) fn region_for(
        &self,
        ka: geom::SurfaceKind,
        kb: geom::SurfaceKind,
    ) -> Option<ExtentBall<T>> {
        match PairRegion::<T>::without_its_own(ka, kb) {
            PairRegion::Operation => self.region,
            PairRegion::Own(_) | PairRegion::Unread => None,
        }
    }

    /// **Whether a pair this table does not hold is a desync**: a glue
    /// door reads every pair whose faces' boxes meet, so a pair the join
    /// meets and the table lacks is one the door never read; a
    /// sweep-only door's table (`Default`) reads none, and its pairs keep
    /// the routes that read their surfaces.
    pub(in crate::boolean) fn unheld_is_desync(&self) -> bool {
        self.at_a_door
    }

    /// **Whether the reader asked A's face `fa` against B's `fb` and the
    /// value reads their section elsewhere** ([`geom_brep::ClosedDoor`]):
    /// a pair the table holds no section of and no desync, which a reader
    /// needing the value's section refuses typed.
    pub(super) fn read_elsewhere(&self, a: (&Body<T>, FaceKey), b: (&Body<T>, FaceKey)) -> bool {
        self.pairs
            .get(&Self::key(a, b))
            .is_some_and(|h| h.read(self.lane).is_none())
    }

    /// The section held for A's face `fa` against B's `fb`, by their
    /// surfaces' keys in `a` and `b`. `None` where the table holds no
    /// section for the pair: its kinds are read elsewhere.
    pub(in crate::boolean) fn held(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
    ) -> Option<&Result<PairSection<T>, SectionError>> {
        self.entry(a, b).map(|(_, read)| read)
    }

    /// **The refusal of a row these two faces on held spline walls share**,
    /// where one did not certify ([`SectionReader::hold_splines`]): the
    /// boolean's finding, which the guard returns before it reads the
    /// section.
    pub(super) fn uncertified(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
    ) -> Option<&BooleanError> {
        let held = self.pairs.get(&Self::key(a, b))?;
        held.shared.as_ref()?.faces.get(&(a.1, b.1))?.as_ref()
    }

    /// **The pair's section as it lists its components**: the held
    /// section, or its whole reading where its classification reaches
    /// ([`PairSection::read_whole`], through the table's march door), read
    /// once for the operation: the one listing the guard reads
    /// (`ops::pair_verdict`) and the carry carries. `None` where the table
    /// holds no section for the pair; the section's own refusal, or the
    /// whole reading's.
    pub(super) fn listed(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
    ) -> Option<&Result<PairSection<T>, SectionError>> {
        let (held, read) = self.entry(a, b)?;
        let Ok(section) = read else {
            return Some(read);
        };
        if !matches!(section.components(), geom_brep::Components::Reaching(_)) {
            return Some(read);
        }
        Some(held.whole.get(|| section.read_whole(self.lane, held.band)))
    }

    /// **The pair's section carried** ([`PairSection::carry`]), on the
    /// first read, at the band the pair was read at: `None` where the
    /// table holds no section for the pair, the section's own refusal
    /// beside the carrying's.
    pub(in crate::boolean) fn carried(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
    ) -> Option<Result<&CarriedSection<T>, Uncarried<'_>>> {
        let (held, _) = self.entry(a, b)?;
        let section = match self.listed(a, b)? {
            Ok(section) => section,
            Err(e) => return Some(Err(Uncarried::Section(e))),
        };
        Some(
            held.carried
                .get(|| section.carry(self.lane, held.band))
                .as_ref()
                .map_err(Uncarried::Carry),
        )
    }

    /// **Component `k` of the pair's carried section, seated**
    /// ([`PairSection::seat`]) at its parameter `at`, on the first ask
    /// for that component, and held for the operation: every chord cut
    /// from the component reads the one seated carrier, so both
    /// operands' chords cut the same bits. `None` where the table holds
    /// no section for the pair.
    ///
    /// **`at` is the component's seat, the same on every ask**: the join
    /// reads it once per component, from the section and its sites alone
    /// (`join::carried_seats`), before any chord is cut, so the seat held
    /// is the one every later ask names, whichever segment asks first.
    pub(in crate::boolean) fn seated(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
        k: usize,
        at: T,
    ) -> Option<Result<&CarriedComponent<T>, Uncarried<'_>>> {
        let (held, read) = self.entry(a, b)?;
        let section = match read {
            Ok(section) => section,
            Err(e) => return Some(Err(Uncarried::Section(e))),
        };
        let carried = match self.carried(a, b)? {
            Ok(carried) => carried,
            Err(e) => return Some(Err(e)),
        };
        let Some(component) = carried.components().get(k) else {
            return Some(Err(Uncarried::Component));
        };
        let slots = held
            .seated
            .get_or_init(|| carried.components().iter().map(|_| Kept::new()).collect());
        Some(
            slots[k]
                .get(|| section.seat(component, at))
                .as_ref()
                .map_err(Uncarried::Carry),
        )
    }

    /// **The place on the section of A's face `fa` against B's `fb` of
    /// the germ that operand `side`'s half `he` faces**, read by `read`
    /// on the first ask and held for the operation: a germ's site and
    /// direction do not move while the join matches, so every candidate
    /// pairing reads the one answer. Held by operand, half-edge and pair
    /// ([`FootKey`]), with the lane that read it ([`FootLane`]): a foot
    /// asked by another lane than the one that read it is
    /// [`FootRefusal::Desync`], so one lane never reads another's foot.
    ///
    /// # Panics
    ///
    /// Where `a`'s or `b`'s face, a germ's face the join reads, does not
    /// resolve ([`Self::key`]).
    pub(in crate::boolean) fn germ_foot(
        &self,
        (side, he): (Operand, HalfEdgeKey),
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
        (lane, read): (FootLane, impl FnOnce() -> Result<GermFoot<T>, FootRefusal>),
    ) -> Result<GermFoot<T>, FootRefusal> {
        let key = FootKey {
            side,
            he,
            pair: Self::key(a, b),
        };
        if let Some((held_by, held)) = self.feet.borrow().get(&key) {
            return if *held_by == lane {
                held.clone()
            } else {
                Err(FootRefusal::Desync(
                    "a germ's foot read on one lane was asked by the other",
                ))
            };
        }
        let answer = read();
        self.feet.borrow_mut().insert(key, (lane, answer.clone()));
        answer
    }

    /// The pair's entry and its section, `None` for a pair the table does
    /// not hold or whose section is read elsewhere.
    #[allow(clippy::type_complexity)] // (the entry, its section or refusal)
    fn entry(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
    ) -> Option<(&Held<T>, &Result<PairSection<T>, SectionError>)> {
        let held = self.pairs.get(&Self::key(a, b))?;
        Some((held, held.read(self.lane).as_ref()?))
    }

    /// The key of A's face `fa` against B's `fb`: their surfaces' keys.
    /// Every reader of the table asks it of faces of its operands, which
    /// the kernel enumerated or recorded, so a stale face key panics.
    #[track_caller]
    fn key((a, fa): (&Body<T>, FaceKey), (b, fb): (&Body<T>, FaceKey)) -> PairKey {
        let surface = |body: &Body<T>, f| proven(&body.faces, f, EntityId::Face).surface;
        PairKey {
            a: surface(a, fa),
            b: surface(b, fb),
        }
    }
}

/// Why a held pair's section is not carried: the section's own refusal,
/// or the carrying's.
#[derive(Clone, Copy, Debug)]
pub(in crate::boolean) enum Uncarried<'t> {
    /// The pair's section refused at the glue door.
    Section(&'t SectionError),
    /// The section did not carry, or a component did not seat.
    Carry(&'t CarryError),
    /// A germ names a component the carried section does not have.
    Component,
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::{CandidateRead, FootLane, FootRefusal, SectionTable};
    use crate::boolean::Operand;
    use crate::entity::HalfEdgeKey;
    use geom_core::{Band, Interval, Real as _};

    /// A body, and two of its faces on different surfaces: built twice
    /// alike, its keys coincide across the two builds.
    fn twins() -> (crate::body::Body<f64>, crate::FaceKey, crate::FaceKey) {
        let mut body = crate::fixtures::ops_genus2(geom_core::Tol::witness());
        let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
        let (f, g) = (faces[0], faces[1]);
        let other = body.add_pending_surface();
        body.get_face_mut(g).expect("a face of the body").surface = other;
        (body, f, g)
    }

    /// What a search makes of the section of two upright rods of radii 1 and
    /// `r`, their axes `x` apart; `None` where the section is built.
    fn of_two_rods<T: crate::props::AtRestPolicy>(x: T, r: T) -> Option<CandidateRead> {
        let (zero, one) = (T::zero(), T::one());
        let rod = |x: T, r: T| geom::Surface::Cylinder {
            frame: geom::Frame::new(
                geom_core::Point3::new(x, zero, zero),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let reach = T::from_f64(4.0);
        let region = geom_brep::ExtentBall::fixture(geom_core::Point3::origin(), reach);
        let band = Band::linear(geom_core::Tol::witness()).expect("the run's band");
        let lane = None::<T::SsiLane>;
        let read = geom_brep::pair_section(&rod(zero, one), &rod(x, r), Some(region), lane, band);
        read.err().map(|why| super::sectionless(&why))
    }

    /// **Two walls decided one surface have no section, and any that may
    /// have one are unread**: the first at every member of the box that
    /// decides it. A box that reaches past the coincidence leaves the pair
    /// unread, and a member of it off the coincidence has a section. Red
    /// where every refusal is an answer, or none is.
    #[test]
    fn a_pair_has_no_section_only_where_its_walls_are_decided_one() {
        let eps = geom_core::Tol::witness().eps();
        let clear = Some(CandidateRead::Clear);
        let within = Interval::from_bounds(-0.01 * eps, 0.01 * eps);
        assert_eq!(of_two_rods(within, Interval::from_f64(1.0)), clear, "a box");
        for x in [-0.01 * eps, 0.0, 0.01 * eps] {
            assert_eq!(of_two_rods(x, 1.0), clear, "{x:e} apart");
        }
        let past = Interval::from_bounds(-0.1, 0.1);
        let unread = Some(CandidateRead::Unread);
        assert_eq!(of_two_rods(past, Interval::from_f64(1.0)), unread, "axes");
        let wider = Interval::from_f64(1.0) + past;
        assert_eq!(of_two_rods(Interval::from_f64(0.0), wider), unread, "radii");
        for (x, r) in [(0.1, 1.0), (0.0, 1.1)] {
            assert_eq!(of_two_rods(x, r), None, "{x} apart, of radius {r}");
        }
    }

    /// **A germ's foot is its own operand's, on its own pair**: the two
    /// operands' arenas reuse keys, so an A germ and a B germ can face
    /// half-edges with one key, and each reads its own foot; one
    /// operand's half-edge read on two pairs reads each pair's. (Red on
    /// a cache keyed by the half-edge alone, which served the second
    /// read the first's answer.)
    #[test]
    fn two_operands_germs_on_one_key_read_their_own_feet() {
        let table = SectionTable::<f64>::default();
        let he = HalfEdgeKey::default();
        let (a, fa, ga) = twins();
        let (b, fb, _) = twins();
        let foot = |side, (fa, fb), what| {
            table.germ_foot(
                (side, he),
                (&a, fa),
                (&b, fb),
                (FootLane::Carried, || Err(FootRefusal::Desync(what))),
            )
        };
        assert!(matches!(
            foot(Operand::A, (fa, fb), "A's"),
            Err(FootRefusal::Desync("A's"))
        ));
        let b_read = foot(Operand::B, (fa, fb), "B's");
        assert!(
            matches!(b_read, Err(FootRefusal::Desync("B's"))),
            "B read {b_read:?}"
        );
        let other = foot(Operand::A, (ga, fb), "A's other pair");
        assert!(
            matches!(other, Err(FootRefusal::Desync("A's other pair"))),
            "the other pair read {other:?}"
        );
        assert!(
            matches!(
                foot(Operand::A, (fa, fb), "again"),
                Err(FootRefusal::Desync("A's"))
            ),
            "a second ask reads the held answer"
        );
    }

    /// **A germ's foot is the lane's that read it**: a foot the carried
    /// lane read and the edge lane asks for is a desync, never the
    /// carried lane's answer, and the carried lane still reads its own.
    /// (Red on a cache that serves any lane the held foot.)
    #[test]
    fn a_foot_read_on_one_lane_is_a_desync_on_the_other() {
        let table = SectionTable::<f64>::default();
        let he = HalfEdgeKey::default();
        let (a, fa, _) = twins();
        let (b, fb, _) = twins();
        let foot = |lane, what| {
            table.germ_foot(
                (Operand::A, he),
                (&a, fa),
                (&b, fb),
                (lane, || Err(FootRefusal::Desync(what))),
            )
        };
        assert!(matches!(
            foot(FootLane::Carried, "carried"),
            Err(FootRefusal::Desync("carried"))
        ));
        let edge = foot(FootLane::Edge, "edge");
        assert!(
            matches!(
                edge,
                Err(FootRefusal::Desync(what)) if what != "carried" && what != "edge"
            ),
            "the edge lane asked the carried lane's foot: {edge:?}"
        );
        assert!(matches!(
            foot(FootLane::Carried, "again"),
            Err(FootRefusal::Desync("carried"))
        ));
    }
}
