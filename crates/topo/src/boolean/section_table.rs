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
//! apex, a pair no reading classifies) is held among neither its
//! sections nor its refusals, and only its key is kept
//! ([`SectionTable::read_elsewhere`]), so a reader can tell it from a
//! pair no door read.
//!
//! A pair the value classifies without a march is classified when the
//! table is built; a spline wall is held unread and classified on its
//! first read, against an implicit partner ([`SectionReader::hold`]) or
//! another spline wall ([`SectionReader::hold_splines`]). Two spline walls
//! are read with the rows and corners their faces share handed in: facts
//! of the two walls, gathered over every face pair on them, so the pair's
//! key is still its surfaces and the guard and the join read one section. A
//! pair is read whole and carried on its first read that needs a carrier
//! or a list no closed form counts, through the scalar's march door
//! ([`crate::AtRestPolicy::ssi_lane`]) held from the build: so only a
//! pair with a germ, or one the guard reads whose components are the
//! march's, is ever marched. The table is read
//! through a [`SectionReader`], which takes the operation's one band and
//! one region at its making, so every pair is classified and carried at
//! that band, and every pair traced in ℝ³ over that region
//! ([`SectionTable::region_for`]). An
//! empty table (`Default`) is a reduction that read no section: a
//! sweep-only door's.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use geom_brep::{
    CarriedComponent, CarriedSection, CarryError, ExtentBall, PairSection, SectionError, SiteFoot,
    SiteRefusal,
};
use geom_core::{Band, Real};

use super::spline_known::{self, Known};
use super::{BooleanError, Operand};
use crate::body::Body;
use crate::entity::{EntityId, FaceKey, HalfEdgeKey};
use crate::geometry::SurfaceKey;
use crate::live::proven;

/// One component's seating ([`PairSection::seat`]).
type Seated<T> = Result<CarriedComponent<T>, CarryError>;

/// One surface pair's section, and the band its reader classified it at
/// (the table's one band), which it is carried at.
#[derive(Debug)]
struct Held<T: Real> {
    read: Classified<T>,
    band: Band,
    /// The section read whole where its classification reaches
    /// ([`PairSection::read_whole`]), on the first read that needs its
    /// list ([`SectionTable::listed`]).
    whole: OnceCell<Result<PairSection<T>, SectionError>>,
    carried: OnceCell<Result<CarriedSection<T>, CarryError>>,
    /// Each carried component, seated on the first ask for it
    /// ([`SectionTable::seated`]).
    seated: OnceCell<Vec<OnceCell<Seated<T>>>>,
}

/// **A held pair's classification**: the door's, or one waiting for its
/// first reader ([`SectionReader::hold`]).
#[derive(Debug)]
enum Classified<T: Real> {
    /// Classified at the door.
    Read(Result<PairSection<T>, SectionError>),
    /// Held unread: the pair's surfaces, A's then B's, classified on the
    /// first ask and kept.
    Deferred {
        surfaces: (geom::Surface<T>, geom::Surface<T>),
        read: OnceCell<Result<PairSection<T>, SectionError>>,
    },
    /// Two spline walls, held unread as [`Self::Deferred`] is, with what
    /// the faces on them share: every face pair's, gathered while the
    /// table is built ([`SectionReader::hold_splines`]).
    Splines {
        surfaces: (geom::Surface<T>, geom::Surface<T>),
        known: Known<T>,
        /// The refusal of each face pair, A's then B's, that shares a row
        /// which did not certify.
        uncertified: BTreeMap<(FaceKey, FaceKey), BooleanError>,
        read: OnceCell<Result<PairSection<T>, SectionError>>,
    },
}

impl<T: crate::props::AtRestPolicy> Held<T> {
    fn new(read: Classified<T>, band: Band) -> Self {
        Self {
            read,
            band,
            whole: OnceCell::new(),
            carried: OnceCell::new(),
            seated: OnceCell::new(),
        }
    }

    /// **The pair's classification**, through `lane`: the door's, or,
    /// for a pair held unread ([`SectionReader::hold`]), read now on the
    /// first ask and kept.
    fn read(&self, lane: Option<T::SsiLane>) -> &Result<PairSection<T>, SectionError> {
        match &self.read {
            Classified::Read(read) => read,
            Classified::Deferred {
                surfaces: (sa, sb),
                read,
            } => {
                read.get_or_init(
                    || match geom_brep::pair_section(sa, sb, None, lane, self.band) {
                        Ok(geom_brep::SectionRead::Built(section)) => Ok(section),
                        Ok(geom_brep::SectionRead::Elsewhere(_)) => {
                            unreachable!("the value builds every spline × implicit pair it holds")
                        }
                        Err(e) => Err(e),
                    },
                )
            }
            Classified::Splines {
                surfaces: (sa, sb),
                known,
                read,
                ..
            } => read.get_or_init(|| {
                geom_brep::spline_pair_section(sa, sb, known.pair().clone(), lane, self.band)
            }),
        }
    }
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

/// A germ's place on its section: its site's foot, and whether it leaves
/// that foot toward increasing parameter ([`SectionTable::germ_foot`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct GermFoot<T: Real> {
    pub(crate) foot: SiteFoot<T>,
    pub(crate) up: bool,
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
/// reading.
type HeldFoot<T> = (FootLane, Result<GermFoot<T>, FootRefusal>);

/// Why a germ has no place on its section.
#[derive(Clone, Debug)]
pub(crate) enum FootRefusal {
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

/// **The section table** (module docs).
#[derive(Debug)]
pub(crate) struct SectionTable<T: crate::props::AtRestPolicy> {
    pairs: BTreeMap<PairKey, Held<T>>,
    lane: Option<T::SsiLane>,
    region: Option<ExtentBall<T>>,
    feet: RefCell<BTreeMap<FootKey, HeldFoot<T>>>,
    /// Whether a glue door read the table ([`Self::reader`]), not a
    /// sweep-only door's empty one (`Default`).
    at_a_door: bool,
    /// The pairs the reader asked whose section the value reads
    /// elsewhere ([`geom_brep::SectionRead::Elsewhere`]) and whose door
    /// lists no components on the value: held nowhere above, and no
    /// desync ([`Self::read_elsewhere`]).
    elsewhere: BTreeSet<PairKey>,
}

/// **The table's one reader**: it reads pairs into a table at the band
/// it was made with, so one table holds one band
/// ([`SectionTable::reader`]); [`Self::finish`] hands the table on.
#[derive(Debug)]
pub(crate) struct SectionReader<T: crate::props::AtRestPolicy> {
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
            elsewhere: BTreeSet::new(),
        }
    }
}

impl<T: crate::props::AtRestPolicy> SectionReader<T> {
    /// Reads surface `ka` of A against `kb` of B at the reader's band,
    /// the band the pair is classified and carried at, through the
    /// table's march door: the section on the pair's first read, the held
    /// one after, at the same band. `None` where the value does not build
    /// the kind pair. The glue door holds two splines unread
    /// ([`Self::hold_splines`]), with the rows and corners they share.
    pub(crate) fn read(
        &mut self,
        (ka, sa): (SurfaceKey, &geom::Surface<T>),
        (kb, sb): (SurfaceKey, &geom::Surface<T>),
    ) -> Option<&Result<PairSection<T>, SectionError>> {
        use std::collections::btree_map::Entry;
        let band = self.band;
        let region = self.table.region_for(sa, sb);
        let lane = self.table.lane;
        let key = PairKey { a: ka, b: kb };
        match self.table.pairs.entry(key) {
            Entry::Occupied(held) => Some(held.into_mut().read(lane)),
            Entry::Vacant(slot) => {
                let read = match geom_brep::pair_section(sa, sb, region, lane, band) {
                    // A door that lists the pair's components on the value
                    // (a cone with a coaxial sphere or torus, two cones of
                    // one aperture on parallel axes) is held as the value's
                    // own: its pose read once, where the value decided it.
                    Ok(geom_brep::SectionRead::Elsewhere(door)) => {
                        match door.on_the_value(sa, sb, region, band) {
                            Some(read) => read,
                            None => {
                                self.table.elsewhere.insert(key);
                                return None;
                            }
                        }
                    }
                    Ok(geom_brep::SectionRead::Built(section)) => Ok(section),
                    Err(e) => Err(e),
                };
                Some(
                    slot.insert(Held::new(Classified::Read(read), band))
                        .read(lane),
                )
            }
        }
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
            .or_insert_with(|| {
                Held::new(
                    Classified::Deferred {
                        surfaces: (sa.clone(), sb.clone()),
                        read: OnceCell::new(),
                    },
                    band,
                )
            });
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
    pub(super) fn hold_splines(
        &mut self,
        (a, fa, ka, sa): (&Body<T>, FaceKey, SurfaceKey, &geom::Surface<T>),
        (b, fb, kb, sb): (&Body<T>, FaceKey, SurfaceKey, &geom::Surface<T>),
        settled: &[(FaceKey, FaceKey)],
    ) {
        let band = self.band;
        let held = self
            .table
            .pairs
            .entry(PairKey { a: ka, b: kb })
            .or_insert_with(|| {
                Held::new(
                    Classified::Splines {
                        surfaces: (sa.clone(), sb.clone()),
                        known: Known::default(),
                        uncertified: BTreeMap::new(),
                        read: OnceCell::new(),
                    },
                    band,
                )
            });
        let Classified::Splines {
            known, uncertified, ..
        } = &mut held.read
        else {
            unreachable!("two spline walls are held as nothing else")
        };
        if let Err(e) = spline_known::share(known, (a, fa, sa), (b, fb, sb), settled, band) {
            uncertified.insert((fa, fb), e);
        }
    }

    /// The table read.
    pub(crate) fn finish(self) -> SectionTable<T> {
        self.table
    }
}

impl<T: crate::props::AtRestPolicy> SectionTable<T> {
    /// The reader of a table that classifies every pair at `band`, the
    /// operation's, and carries through `lane`.
    pub(crate) fn reader(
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

    /// **The region a pair of `sa` and `sb` is read over** (C3, C5): the
    /// operation's, for a pair traced in ℝ³
    /// ([`geom_brep::pair_section::traced_in_r3`]), and none otherwise.
    pub(crate) fn region_for(
        &self,
        sa: &geom::Surface<T>,
        sb: &geom::Surface<T>,
    ) -> Option<ExtentBall<T>> {
        geom_brep::pair_section::traced_in_r3(sa.kind(), sb.kind())
            .then_some(self.region)
            .flatten()
    }

    /// **Whether a pair this table does not hold is a desync**: a glue
    /// door reads every pair whose faces' boxes meet, so a pair the join
    /// meets and the table lacks is one the door never read; a
    /// sweep-only door's table (`Default`) reads none, and its pairs keep
    /// the routes that read their surfaces.
    pub(crate) fn unheld_is_desync(&self) -> bool {
        self.at_a_door
    }

    /// **Whether the reader asked A's face `fa` against B's `fb` and the
    /// value reads their section elsewhere** ([`geom_brep::ClosedDoor`]):
    /// a pair the table holds no section of and no desync, which a reader
    /// needing the value's section refuses typed.
    pub(super) fn read_elsewhere(&self, a: (&Body<T>, FaceKey), b: (&Body<T>, FaceKey)) -> bool {
        self.elsewhere.contains(&Self::key(a, b))
    }

    /// The section held for A's face `fa` against B's `fb`, by their
    /// surfaces' keys in `a` and `b`. `None` where the table holds no
    /// section for the pair: its kinds are read elsewhere.
    pub(crate) fn held(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
    ) -> Option<&Result<PairSection<T>, SectionError>> {
        self.entry(a, b).map(|h| h.read(self.lane))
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
        match &self.entry(a, b)?.read {
            Classified::Splines { uncertified, .. } => uncertified.get(&(a.1, b.1)),
            Classified::Read(_) | Classified::Deferred { .. } => None,
        }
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
        let held = self.entry(a, b)?;
        let read = held.read(self.lane);
        let Ok(section) = read else {
            return Some(read);
        };
        if !matches!(section.components(), geom_brep::Components::Reaching(_)) {
            return Some(read);
        }
        Some(
            held.whole
                .get_or_init(|| section.read_whole(self.lane, held.band)),
        )
    }

    /// **The pair's section carried** ([`PairSection::carry`]), on the
    /// first read, at the band the pair was read at: `None` where the
    /// table holds no section for the pair, the section's own refusal
    /// beside the carrying's.
    pub(crate) fn carried(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
    ) -> Option<Result<&CarriedSection<T>, Uncarried<'_>>> {
        let held = self.entry(a, b)?;
        let section = match self.listed(a, b)? {
            Ok(section) => section,
            Err(e) => return Some(Err(Uncarried::Section(e))),
        };
        Some(
            held.carried
                .get_or_init(|| section.carry(self.lane, held.band))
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
    pub(crate) fn seated(
        &self,
        a: (&Body<T>, FaceKey),
        b: (&Body<T>, FaceKey),
        k: usize,
        at: T,
    ) -> Option<Result<&CarriedComponent<T>, Uncarried<'_>>> {
        let held = self.entry(a, b)?;
        let section = match held.read(self.lane) {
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
        let slots = held.seated.get_or_init(|| {
            carried
                .components()
                .iter()
                .map(|_| OnceCell::new())
                .collect()
        });
        Some(
            slots[k]
                .get_or_init(|| section.seat(component, at))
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

    fn entry(&self, a: (&Body<T>, FaceKey), b: (&Body<T>, FaceKey)) -> Option<&Held<T>> {
        self.pairs.get(&Self::key(a, b))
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
pub(crate) enum Uncarried<'t> {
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
    use super::{FootLane, FootRefusal, SectionTable};
    use crate::boolean::Operand;
    use crate::entity::HalfEdgeKey;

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
