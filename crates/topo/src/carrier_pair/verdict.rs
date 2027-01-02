//! **Two faces decided one carrier over the faces read** ([`SameCarrier`]),
//! the one reading that decides it ([`read`]), and its use on the faces
//! an act acts on ([`CarrierUse`]).
//!
//! A verdict that two faces lie on one carrier is used over the faces:
//! one of the two is kept and the other dropped, or a sector of one is
//! lumped with the other's material. So it is decided over every face it
//! is read over (the two decided faces, and on a glue's moving side the
//! faces the glue moves), never over the arm of a corner where they
//! meet: each face's every point's stand-off from the other seat's
//! carrier, decided Zero over the face's own region
//! ([`geom_brep::claim::AllZero`]). Two carriers are a known point of a
//! face standing past the band from the other's
//! ([`geom_brep::claim::SomeNonzero`]); where neither is proved the pair
//! is in band and refused
//! (`crates/geom-core/README.md`, "The consumed extent").
//!
//! This module holds the verdict, that reading, the verdict's use and
//! what the glue records of a pair glued one carrier
//! ([`OneCarrierGlue`]): the fields of each are private to it. A pair a
//! fold step is given is restated as a use with no reading behind it
//! ([`OneCarrierGlue::unread_use_on`]).

use std::collections::BTreeSet;
use std::sync::Arc;

use geom_brep::claim::{
    All, AllRefused, AllZero, SomeNonzero, SomeRefused, all_points_between, some_point_as,
};
use geom_brep::one_net::{NetsUndecided, OneNetRead, hull_clearance, one_surface};
use geom_brep::{
    CarrierEqError, CarrierRelation, CoincidenceMeasure, PairSide, Reach, ScalarLanes,
};
use geom_core::decision::Names as _;
use geom_core::k_stats::{
    Answer, Answered, AttemptEnd, Ended, Says, Unanswered, read_in_turn_with,
};
use geom_core::{Band, Decided, Indeterminate, Margin, MarginDiag, Sign};

use super::{CarrierPairRead, PairUnread, seated_carriers};
use crate::Seat;
use crate::SurfaceKey;
use crate::body::Body;
use crate::entity::FaceKey;
use crate::face_regions::{FaceRegionUnread, FaceRegions};

/// **Two faces on one carrier over the region read**: every point of
/// each face read stands within the band of the other seat's carrier,
/// each proved over the face's own region ([`AllZero`]), with the
/// orientation their senses make, and what it is a verdict about.
///
/// It holds, for each of the two seats read (in the order read), the
/// surface record the seat's decided face wore, the faces read over on
/// that seat (the decided face, and on a glue's moving side every face
/// the glue moves), and for each of those faces its claim against the
/// other seat's carrier, in the seat's own body's frame. It holds the
/// margin that decided it, every claim's far row jointly. Two spline
/// faces' verdict holds no claim: it is read on the two nets, within the
/// band at every point of either whole patch ([`spline_pair`]), and its
/// margin is that reading's. This is the
/// two-seat reading the face-pair door takes today; a reading of one
/// moved face against a kept record with no face of its own read is not
/// one this type is minted for.
///
/// At each scalar the door reads at ([`ScalarLanes`]): at `f64` the
/// claims are the values read; at `Interval` their ranges enclose every
/// pose; at `Dual` and `Sym` they carry channels no reader of a verdict
/// reads, and the verdict is of the primal value; at the metering
/// `Probe` it is the `f64` verdict, its readings metered.
///
/// Only the face-pair door makes one
/// ([`carrier_pair_decided`](super::carrier_pair_decided),
/// [`seated_pair_decided`](super::seated_pair_decided)), from the faces,
/// so no reading of a corner's neighbourhood is one and no constructor
/// takes a relation:
///
/// ```compile_fail,E0451
/// let _ = topo::boolean::SameCarrier::<f64> {
///     aligned: true,
///     sides: unimplemented!(),
///     margin: unimplemented!(),
/// };
/// ```
///
/// What acts on faces takes a use of it (`CarrierUse`), which no code
/// outside the Boolean engine names, nor the tables that take one:
///
/// ```compile_fail,E0603
/// let _: Option<topo::boolean::CarrierUse> = None;
/// ```
///
/// ```compile_fail,E0603
/// let _ = topo::boolean::tables::surviving_copy;
/// ```
#[derive(Clone, Debug)]
pub struct SameCarrier<T: ScalarLanes> {
    aligned: bool,
    sides: [ReadSide<T>; 2],
    margin: MarginDiag,
}

/// One seat of a reading: the record its decided face wore, the faces
/// read over on it, in its body's keys, and each face's claim against
/// the other seat's carrier, in the faces' order.
#[derive(Clone, Debug)]
struct ReadSide<T: ScalarLanes> {
    record: SurfaceKey,
    faces: BTreeSet<FaceKey>,
    held: Vec<AllZero<T>>,
}

impl<T: ScalarLanes> SameCarrier<T> {
    /// Whether the two faces' outward normals agree (a continuation);
    /// opposed, they rest on each other.
    #[must_use]
    pub const fn aligned(&self) -> bool {
        self.aligned
    }

    /// The orientation as the carrier ladder spells it: `SameOriented`
    /// or `SameOpposite`, never `Distinct`.
    #[must_use]
    pub const fn relation(&self) -> CarrierRelation {
        if self.aligned {
            CarrierRelation::SameOriented
        } else {
            CarrierRelation::SameOpposite
        }
    }

    /// The margin the coincidence was decided on.
    #[must_use]
    pub const fn margin(&self) -> MarginDiag {
        self.margin
    }

    /// **Each seat's claims**: for every face read over on the seat, in
    /// key order, every point's stand-off from the other seat's carrier
    /// decided Zero over the face's region, in the seat's body's frame.
    /// Empty on both seats for two spline faces, read on their nets.
    #[must_use]
    pub fn claims(&self) -> [&[AllZero<T>]; 2] {
        [&self.sides[0].held, &self.sides[1].held]
    }

    /// The surface record each seat's decided face wore when read, each
    /// in its seat's body's keys.
    #[must_use]
    pub fn records(&self) -> [SurfaceKey; 2] {
        [self.sides[0].record, self.sides[1].record]
    }

    /// The faces read over on each seat, each in its seat's body's keys.
    #[must_use]
    pub fn read_over(&self) -> [&BTreeSet<FaceKey>; 2] {
        [&self.sides[0].faces, &self.sides[1].faces]
    }

    /// **This verdict, for an act on `fa` of `a` and `fb` of `b`** (the
    /// first and second seat read): a use where each face is a face read
    /// over on its seat, by key, and the record `a` and `b` give it is the
    /// record read on that seat. A check by keys: it decides nothing and
    /// reads no carrier. None where either face was not read over or
    /// wears another record key.
    ///
    /// It does not know which bodies the verdict was read of: `a` and `b`
    /// are any bodies whose arenas hold those keys (a clone, a moved
    /// image, a body built alike), and a seated reading's frame is not
    /// checked against theirs. Its callers hand it the operands the glue
    /// read, or their carved clones.
    #[must_use]
    pub(crate) fn used_on(
        &self,
        (a, fa): (&Body<T>, FaceKey),
        (b, fb): (&Body<T>, FaceKey),
    ) -> Option<CarrierUse> {
        let read = |body: &Body<T>, face: FaceKey, side: &ReadSide<T>| {
            side.faces.contains(&face)
                && body
                    .get_face(face)
                    .is_some_and(|f| f.surface == side.record)
        };
        (read(a, fa, &self.sides[0]) && read(b, fb, &self.sides[1])).then_some(CarrierUse {
            aligned: self.aligned,
            faces: [fa, fb],
        })
    }
}

/// **What the glue records of a pair glued one carrier**: the face-pair
/// door's verdict, read in this operation, or, for a pair a fold step was
/// given, the orientation its decision carries with no reading in this
/// step. It hands out no use itself: a read glue's uses are its
/// verdict's key check ([`Self::verdict`], [`SameCarrier::used_on`]), and
/// a given glue's are minted by [`Self::unread_use_on`] alone, whose call
/// sites are counted (`scripts/gates/unread-carrier-use.sh`).
#[derive(Clone, Debug)]
pub(crate) struct OneCarrierGlue<T: ScalarLanes>(Grounds<T>);

/// What a one-carrier glue stands on.
#[derive(Clone, Debug)]
enum Grounds<T: ScalarLanes> {
    /// The face-pair door's verdict, read in this operation.
    Read(SameCarrier<T>),
    /// A fold step's given orientation, read in no step of this one.
    Given { aligned: bool },
}

impl<T: ScalarLanes> OneCarrierGlue<T> {
    /// The face-pair door's verdict, as the glue records it.
    pub(crate) fn read(verdict: SameCarrier<T>) -> Self {
        Self(Grounds::Read(verdict))
    }

    /// **A given pair's orientation, with no reading behind it**: a fold
    /// step's pair (`GivenDecision`), whose step faces need not be the
    /// faces the deciding reading enclosed
    /// (`work/onedoor/a-given-one-carrier-verdict-is-used-over-faces-it-was-not-read-over.md`).
    /// Its uses are minted by [`Self::unread_use_on`] alone.
    pub(crate) fn given(aligned: bool) -> Self {
        Self(Grounds::Given { aligned })
    }

    /// Whether the two faces' outward normals agree.
    pub(crate) fn aligned(&self) -> bool {
        match &self.0 {
            Grounds::Read(verdict) => verdict.aligned(),
            Grounds::Given { aligned } => *aligned,
        }
    }

    /// The verdict a read glue holds; none for a given one.
    pub(crate) fn verdict(&self) -> Option<&SameCarrier<T>> {
        match &self.0 {
            Grounds::Read(verdict) => Some(verdict),
            Grounds::Given { .. } => None,
        }
    }

    /// **A given glue's use on `fa` of `a` and `fb` of `b`**, A's face
    /// then B's: its orientation restated on the two faces, where each
    /// resolves, with no key check. The one mint of a use no verdict was
    /// read for; its call sites are counted
    /// (`scripts/gates/unread-carrier-use.sh`). None for a read glue,
    /// whose uses are its verdict's, and where a face does not resolve.
    pub(crate) fn unread_use_on(
        &self,
        (a, fa): (&Body<T>, FaceKey),
        (b, fb): (&Body<T>, FaceKey),
    ) -> Option<CarrierUse> {
        match &self.0 {
            Grounds::Read(_) => None,
            Grounds::Given { aligned } => (a.get_face(fa).is_some() && b.get_face(fb).is_some())
                .then_some(CarrierUse {
                    aligned: *aligned,
                    faces: [fa, fb],
                }),
        }
    }
}

/// **A one-carrier verdict in use on two faces**: what keeps one of two
/// coincident faces, lumps a sector with the other's material or drops a
/// shell takes one. It holds the two faces it was checked on and the
/// orientation, and decides nothing. Its mints are a verdict's key check
/// ([`SameCarrier::used_on`]) and a given pair's restatement
/// ([`OneCarrierGlue::unread_use_on`]); no code outside the Boolean engine
/// names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CarrierUse {
    aligned: bool,
    faces: [FaceKey; 2],
}

impl CarrierUse {
    /// Whether the two faces' outward normals agree (a continuation);
    /// opposed, they rest on each other.
    #[must_use]
    pub(crate) const fn aligned(self) -> bool {
        self.aligned
    }

    /// **This use, acted on `fa` of the first seat and `fb` of the
    /// second**: the use itself, where they are the two faces it was
    /// checked on. Faces only: a use kept past a move of either face's
    /// record still passes.
    ///
    /// # Panics
    ///
    /// Where they are not the faces it was checked on: the two actors
    /// that call it are handed the use minted on the keys they act on
    /// (`fan::meeting`, the coincidence lump in `recl`).
    #[track_caller]
    pub(crate) fn on(self, fa: FaceKey, fb: FaceKey) -> Self {
        if self.faces != [fa, fb] {
            unreachable!(
                "a one-carrier use checked on {:?} is acted on {:?}",
                self.faces,
                [fa, fb]
            );
        }
        self
    }

    /// A row's stated use on `faces`, with no verdict behind it.
    ///
    /// # Panics
    ///
    /// On `Distinct`, which is no one carrier.
    #[cfg(test)]
    pub(crate) fn fixture_between(relation: CarrierRelation, faces: [FaceKey; 2]) -> Self {
        Self {
            faces,
            ..Self::fixture(relation)
        }
    }

    /// A row's stated use on no faces, with no verdict behind it.
    ///
    /// # Panics
    ///
    /// On `Distinct`, which is no one carrier.
    #[cfg(test)]
    #[allow(clippy::panic)]
    pub(crate) fn fixture(relation: CarrierRelation) -> Self {
        let aligned = match relation {
            CarrierRelation::SameOriented => true,
            CarrierRelation::SameOpposite => false,
            CarrierRelation::Distinct => panic!("two carriers are not one"),
        };
        Self {
            aligned,
            faces: [FaceKey::default(); 2],
        }
    }
}

/// **What the face-pair door decided of two faces**
/// ([`carrier_pair_decided`](super::carrier_pair_decided)).
#[derive(Clone, Debug)]
pub enum PairVerdict<T: ScalarLanes> {
    /// One carrier over both faces: the verdict, which holds each face's
    /// claim and the margin that decided it.
    One(SameCarrier<T>),
    /// Two carriers of one kind: a point known on one of the faces
    /// stands past the band from the other's carrier, in that face's
    /// body's frame.
    Two(SomeNonzero<T>),
    /// Two carriers of two kinds, which no reading compares.
    TwoKinds,
    /// **No one record holds two spline faces**: each has a point decided
    /// past the band from the whole patch the other is on, with those two
    /// readings, the first seat's face's first. It claims no more, and in
    /// particular not that the two do not meet: two walls that share an
    /// edge read so, and so do two faces that overlap along part of each.
    NoOneRecord([geom_core::SettledSign; 2]),
    /// Two spline faces read neither one nor on no one record, with why
    /// their nets did not decide them one.
    NetsUndecided(NetsUndecided),
}

impl<T: ScalarLanes> PairVerdict<T> {
    /// The relation, as the carrier ladder spells it: `Distinct` for
    /// two carriers. `None` for two spline faces not decided one:
    /// `Distinct` licenses what reads two carriers as crossing at most
    /// along a curve, and neither [`Self::NoOneRecord`] nor
    /// [`Self::NetsUndecided`] says that.
    #[must_use]
    pub const fn relation(&self) -> Option<CarrierRelation> {
        match self {
            Self::One(verdict) => Some(verdict.relation()),
            Self::Two(_) | Self::TwoKinds => Some(CarrierRelation::Distinct),
            Self::NoOneRecord(_) | Self::NetsUndecided(_) => None,
        }
    }

    /// This verdict where it says anything of the pair.
    ///
    /// # Errors
    ///
    /// Why not, where two splines' nets and points decide nothing
    /// ([`Self::NetsUndecided`]).
    pub fn settled(self) -> Result<Self, NetsUndecided> {
        match self {
            Self::NetsUndecided(why) => Err(why),
            verdict => Ok(verdict),
        }
    }

    /// The one-carrier verdict; none for every other.
    #[must_use]
    pub fn one(self) -> Option<SameCarrier<T>> {
        match self {
            Self::One(verdict) => Some(verdict),
            Self::Two(_) | Self::TwoKinds | Self::NoOneRecord(_) | Self::NetsUndecided(_) => None,
        }
    }
}

/// The region a pair's verdict is read over, beside the two faces.
pub(super) enum Over<'a, 'b, T: ScalarLanes> {
    /// The two faces alone.
    Pair,
    /// The two faces alone, both of the one body whose regions these are,
    /// each read as it stands.
    Held(&'a mut FaceRegions<'b, T>),
    /// The two faces and every face the verdict moves, on the moving
    /// side.
    Moved(PairSide, &'a BTreeSet<FaceKey>),
}

/// The rows each face's every point's stand-off from the other seat's
/// carrier is decided under ([`all_points_between`]): its far row and its
/// floor.
pub(super) const PAIR_EVERY_POINT: [CarrierPairRead; 2] =
    [CarrierPairRead::EveryPoint, CarrierPairRead::EveryFloor];

/// One seat as the door reads it: its blame, its faces' own surfaces and
/// regions, and the other seat's carrier in its body's frame.
struct Held<T: ScalarLanes> {
    blame: PairSide,
    faces: Vec<(geom::Surface<T>, Arc<Reach<T>>)>,
    against: geom::Surface<T>,
}

/// **The face-pair reading**: each face read over has its region
/// ([`crate::face_reach::face_region`]), or the pair is unread; two faces
/// of two kinds are two carriers. Otherwise each face read over (the two
/// decided faces, and on a glue's moving side every face `over` names)
/// is read against the other seat's carrier: a point known on a face,
/// decided past the band by the Some door ([`some_point_as`]), is two
/// carriers (the one first found, asked first, so no claim of every
/// point is taken beside it); otherwise each face is held against the
/// other's carrier over its own region by the All door over two
/// carriers ([`all_points_between`]), and every face's every point
/// decided Zero is one carrier, its orientation the two descriptions'
/// ([`geom_brep::carrier_eq::carrier_orientation`]); otherwise the
/// points of each face's carrier decided to lie in the face are known on
/// its region too ([`crate::face_reach::face_region_inside`], looked for
/// only here), and one past the band is two carriers; otherwise the pair is
/// refused, quoting the first in-band reading (a face's, or where every
/// face was decided past the band with no point of it past the band, a
/// point's), and saying which: in band where a point inside the face it
/// quotes was known, unread ([`CoincidenceMeasure::Unread`]) where none
/// was. Where the orientation is itself undecided, its refusal is the
/// pair's. Two spline faces have no description and no signed distance,
/// and are read on their nets ([`spline_pair`]).
/// An elliptic cylinder has no description either, and beside a plane is of
/// another kind ([`plane_and_elliptic`]).
///
/// # Errors
///
/// [`PairUnread`], as [`carrier_pair_relation`](super::carrier_pair_relation);
/// the door's own refusals ride inside the `Ok`.
///
/// # Panics
///
/// Where a face's cover range and its tilt bound miss by more than a
/// band ([`AllRefused::Disjoint`]): each bounds every point of the face,
/// so one of the two is wrong, or the face stands off its own carrier
/// (the tilt reads the face's carrier, the cover the face). Likewise
/// where a face decided past the band at every point has a point of its
/// own read Zero, or read by no signed distance: the two bounds miss by
/// more than the band there too.
pub(super) fn read<T: ScalarLanes>(
    (a, fa): (Seat<'_, T>, FaceKey),
    (b, fb): (Seat<'_, T>, FaceKey),
    over: Over<'_, '_, T>,
    band: Band,
) -> Result<Result<PairVerdict<T>, CarrierEqError>, PairUnread> {
    if plane_and_elliptic((a, fa), (b, fb)) {
        return Ok(Ok(PairVerdict::TwoKinds));
    }
    let splines = spline_surfaces((a, fa), (b, fb));
    let carriers = match splines {
        Some(_) => None,
        None => Some(seated_carriers((a, fa), (b, fb))?),
    };
    // The carriers read, so both faces resolve.
    let record = |seat: Seat<'_, T>, face| seat.body().proven_face(face).record().surface;
    let mut sides = [
        ReadSide {
            record: record(a, fa),
            faces: [fa].into(),
            held: Vec::new(),
        },
        ReadSide {
            record: record(b, fb),
            faces: [fb].into(),
            held: Vec::new(),
        },
    ];
    let mut held_regions = match over {
        Over::Pair => None,
        Over::Held(regions) => Some(regions),
        Over::Moved(side, moved) => {
            side.of(sides.each_mut())
                .faces
                .extend(moved.iter().copied());
            None
        }
    };
    let mut of_side = |side: PairSide, face: FaceKey| match &mut held_regions {
        Some(regions) => regions.region(face),
        None => crate::face_reach::face_region(side.of([a, b]).body(), face, band),
    };
    let held = [
        held((a, PairSide::First, &sides[0].faces), (b, fb), &mut of_side)?,
        held(
            (b, PairSide::Second, &sides[1].faces),
            (a, fa),
            &mut of_side,
        )?,
    ];
    let (ca, cb) = match (carriers, splines) {
        (Some(carriers), _) => carriers,
        (None, Some(splines)) => {
            return Ok(Ok(spline_pair([(a, fa), (b, fb)], &splines, sides, band)));
        }
        (None, None) => unreachable!("a pair with no spline surfaces reads its carriers"),
    };
    // Read after the regions, so a face with none is unread whatever
    // its kind.
    if ca.kind() != cb.kind() {
        return Ok(Ok(PairVerdict::TwoKinds));
    }
    // A point known past the band first: where one stands, no claim of
    // every point is proved beside it, so none is taken, and no reading
    // the verdict does not stand on reaches the decision log.
    if let Some(two) = first_known(&held, band) {
        return Ok(Ok(PairVerdict::Two(two)));
    }
    let (every, in_band) = claims(&mut sides, &held, band)?;
    // Two planes' cosine is levered at the first face's reach: within the
    // band of one plane, |cos| is all but one at any arm.
    let orientation = || {
        let arm = held[0].faces.first().map_or_else(
            || unreachable!("each seat reads its decided face"),
            |(_, reach)| reach.ball().lever(),
        );
        geom_brep::carrier_eq::carrier_orientation(&ca, &cb, arm, band)
            .unwrap_or_else(|| unreachable!("two descriptions of one kind"))
    };
    if every {
        let relation = match orientation() {
            Ok(relation) => relation,
            Err(refusal) => return Ok(Err(refusal)),
        };
        let margin = sides
            .iter()
            .flat_map(|side| side.held.iter().map(AllZero::margin))
            .reduce(MarginDiag::jointly)
            .unwrap_or_else(|| unreachable!("each seat holds its decided face's claim"));
        return Ok(Ok(PairVerdict::One(SameCarrier {
            aligned: match relation {
                CarrierRelation::SameOriented => true,
                CarrierRelation::SameOpposite => false,
                CarrierRelation::Distinct => {
                    unreachable!("an orientation of one carrier is never Distinct")
                }
            },
            sides,
            margin,
        })));
    }
    // A face decided past the band at every point, with no point of it
    // read past the band: the bound over the cover and the readings at
    // points are two computations, whose roundings may fall on different
    // sides of the band's edge. A refusal is right there and a panic is
    // not, so it is refused in band, quoting the point's own reading. No
    // known pair reaches it (two reviews fuzzed 100,000 calls each way
    // over planes, cylinders and cones), so no row pins it; the
    // knife-edge rows are no-panic guards.
    let (measure, quoted) = match in_band {
        Some(read) => read,
        None => first_in_band(&held, band)
            .map(|(diag, at)| (CoincidenceMeasure::not_zero(diag), at))
            .unwrap_or_else(|| {
                unreachable!(
                    "a face decided past the band at every point has no point read past the band \
                     or in band: a bound over the face's cover and a reading at a point of it \
                     miss by more than the band, so one is wrong, or the face stands off its own \
                     carrier"
                )
            }),
    };
    // The boundary's points leave the pair in band: the points of each
    // face's carrier decided to lie in the face are known on it too
    // ([`inside_pass`]), looked for only here, and one past the band is
    // two carriers.
    let (inside, known_inside) = inside_pass([a, b], &sides, &held, band)?;
    if let Some(two) = first_known(&inside, band) {
        return Ok(Ok(PairVerdict::Two(two)));
    }
    // Refused, saying which: in band where a point inside the face whose
    // reading is quoted was known, unread where none inside it is.
    let quoted_known = known_inside[quoted.0]
        .get(quoted.1)
        .copied()
        .unwrap_or(false);
    let coincidence = match measure {
        CoincidenceMeasure::Undecided(diag) if !quoted_known => CoincidenceMeasure::Unread(diag),
        measure => measure,
    };
    // The orientation's own refusal wins over the coincidence's: the
    // coincidence's refusal carries a decided orientation
    // ([`CarrierEqError::Undecided`]'s relation), and a pair whose
    // orientation is itself undecided has none to carry. Its refusal
    // quotes the orientation's reading; the coincidence's is not kept.
    Ok(match orientation() {
        Ok(relation) => Err(CarrierEqError::Undecided {
            coincidence,
            relation,
        }),
        Err(refusal) => Err(refusal),
    })
}

/// **The claims pass**: each face read over, held against the other
/// seat's carrier over its own region by the All door over two carriers
/// ([`all_points_between`]), its every point decided Zero kept on its
/// side. Answers whether every face's was, and what the first face left
/// undecided read, with that face (seat, and place among the seat's faces
/// read). A face whose two bounds miss in the band
/// ([`AllRefused::MissInBand`]) goes before one read in band: its
/// stand-off was not read at all, so the pair is not known to be near one
/// carrier whatever the other faces read.
///
/// # Errors
///
/// [`PairUnread::Extent`] where a face has no region or bound to read.
///
/// # Panics
///
/// Where a face's cover range and its tilt bound miss by more than a
/// band ([`AllRefused::Disjoint`]), as [`read`] says.
#[expect(
    clippy::type_complexity,
    reason = "the first undecided reading and the face it was read on, used once by `read`"
)]
fn claims<T: ScalarLanes>(
    sides: &mut [ReadSide<T>; 2],
    held: &[Held<T>; 2],
    band: Band,
) -> Result<(bool, Option<(CoincidenceMeasure, (usize, usize))>), PairUnread> {
    let mut in_band = None;
    let mut missed = None;
    let mut every = true;
    for (s_ix, (side, seat)) in sides.iter_mut().zip(held).enumerate() {
        for (f_ix, (on, reach)) in seat.faces.iter().enumerate() {
            match all_points_between(reach, on, &seat.against, PAIR_EVERY_POINT, band) {
                Ok(All::Zero(claim)) => side.held.push(claim),
                Ok(All::Nonzero(_)) => every = false,
                Err(AllRefused::InBand(diag)) => {
                    every = false;
                    in_band.get_or_insert((CoincidenceMeasure::not_zero(diag), (s_ix, f_ix)));
                }
                Err(AllRefused::MissInBand(gap)) => {
                    every = false;
                    missed.get_or_insert((CoincidenceMeasure::bounds_miss(gap), (s_ix, f_ix)));
                }
                Err(AllRefused::Disjoint(gap)) => unreachable!(
                    "a face's cover range and its tilt bound against the other seat's carrier miss \
                     by {gap:?}: each bounds every point of the face, so one bound is wrong, or the \
                     face stands off its own carrier"
                ),
                Err(AllRefused::NoRegion | AllRefused::NoBound) => {
                    return Err(PairUnread::Extent(seat.blame));
                }
            }
        }
    }
    Ok((every, missed.or(in_band)))
}

/// What [`inside_pass`] answers: each seat held again over its widened
/// regions, and, face by face, whether any point inside it is known.
type InsideRead<T> = ([Held<T>; 2], [Vec<bool>; 2]);

/// **The inside pass**: the points of each face's carrier decided to lie
/// in the face, known on its region too
/// ([`crate::face_reach::face_region_inside`]), each seat held again
/// over the regions they widen; and, face by face, whether any point
/// inside it is known.
///
/// # Errors
///
/// [`PairUnread::InsideDisagrees`] where a point placed inside a face
/// stands past the band off the face's own cover.
fn inside_pass<T: ScalarLanes>(
    seats: [Seat<'_, T>; 2],
    sides: &[ReadSide<T>; 2],
    held: &[Held<T>; 2],
    band: Band,
) -> Result<InsideRead<T>, PairUnread> {
    let mut known_inside = [Vec::new(), Vec::new()];
    let mut inside = Vec::with_capacity(2);
    for (s_ix, ((seat, side), seat_held)) in seats.into_iter().zip(sides).zip(held).enumerate() {
        let mut faces = Vec::with_capacity(seat_held.faces.len());
        for (&face, (on, reach)) in side.faces.iter().zip(&seat_held.faces) {
            let read = crate::face_reach::face_region_inside(seat.body(), face, reach, band)
                .map_err(|refused| PairUnread::InsideDisagrees {
                    side: seat_held.blame,
                    face,
                    gap: Box::new(super::InsideGap::of(&refused)),
                })?;
            known_inside[s_ix].push(read.known);
            faces.push((on.clone(), read.region));
        }
        inside.push(Held {
            blame: seat_held.blame,
            faces,
            against: seat_held.against.clone(),
        });
    }
    let inside: [Held<T>; 2] = inside
        .try_into()
        .unwrap_or_else(|_| unreachable!("one held seat per seat of the pair"));
    Ok((inside, known_inside))
}

/// **One seat as the door holds it**: each of `faces`, its own surface
/// and its region, and the other seat's carrier (`other`'s face `fo`)
/// read into this seat's body's frame through the two seats' relative
/// motion, so each face is read where it stands. `region` reads the region
/// of a face of a seat.
///
/// # Errors
///
/// [`PairUnread::Extent`] blaming this seat where a face has no region,
/// and blaming the other where its carrier does not read into this frame.
fn held<T: ScalarLanes>(
    (seat, blame, faces): (Seat<'_, T>, PairSide, &BTreeSet<FaceKey>),
    (other, fo): (Seat<'_, T>, FaceKey),
    region: &mut impl FnMut(PairSide, FaceKey) -> Result<Arc<Reach<T>>, FaceRegionUnread>,
) -> Result<Held<T>, PairUnread> {
    let other_blame = match blame {
        PairSide::First => PairSide::Second,
        PairSide::Second => PairSide::First,
    };
    let into = seat
        .relative(&other)
        .map_err(|_| PairUnread::Extent(other_blame))?;
    let surface = other
        .body()
        .proven_face(fo)
        .surface()
        .map_err(|_| PairUnread::OutsideInventory)?;
    let against = Seat::from_motion(other.body(), into)
        .surface(surface)
        .ok_or(PairUnread::Extent(other_blame))?;
    let faces = faces
        .iter()
        .map(|&f| {
            let on = seat
                .body()
                .proven_face(f)
                .surface()
                .map_err(|_| PairUnread::Extent(blame))?
                .clone();
            let reach = region(blame, f).map_err(|_| PairUnread::Extent(blame))?;
            Ok((on, reach))
        })
        .collect::<Result<_, _>>()?;
    Ok(Held {
        blame,
        faces,
        against,
    })
}

/// **One face's own reading against the other's carrier, over its
/// region** ([`FacesParted::Unparted`]): the All door's claim of every
/// point Zero, or the in-band reading it refused on.
#[derive(Clone, Copy, Debug)]
pub enum UnpartedReading {
    /// Every point of the face decided Zero from the other's carrier: the
    /// claim's margin.
    Zero(MarginDiag),
    /// The face's reading in band.
    InBand(Indeterminate),
}

/// **Whether each of two plane faces is parted from the other's
/// carrier** ([`faces_parted`]): holds a corner decided past the band
/// from it, each face read over its own region. A reader whose question is
/// the area the two faces share reads it so: that area is part of each
/// face, so where one face is not parted, nothing shows two carriers
/// over it, whatever the other face does elsewhere.
#[derive(Clone, Copy, Debug)]
pub enum FacesParted {
    /// Each face holds a known point decided past the band from the
    /// other's carrier.
    Each,
    /// No corner of one face (the first such face) stands past the band
    /// from the other's carrier. With that face's own reading, and the two
    /// carriers' orientation (its refusal where it is undecided).
    Unparted {
        /// Its own reading over its region.
        reading: UnpartedReading,
        /// The two descriptions' orientation.
        relation: Result<CarrierRelation, CarrierEqError>,
    },
}

/// **[`FacesParted`] of two plane faces** of the body whose regions
/// `regions` holds, each read as it stands: each
/// face held against the other's carrier over its own region, as [`read`]
/// holds it; a face is parted where a known point of its boundary is
/// decided past the band by the Some door ([`some_point_as`]). Its
/// boundary alone answers: a plane's stand-off from another plane is
/// affine over the face, so it is farthest at a corner, and a face with no
/// corner past the band has no point inside past it either. Read only by
/// a reader whose question is the area the faces share, after [`read`]
/// answered [`PairVerdict::Two`]: [`read`] stops at the first point past
/// the band, so the second face's reading is paid here alone.
///
/// # Errors
///
/// [`PairUnread`], as [`read`].
///
/// # Panics
///
/// Where either face's carrier is not a plane: its boundary alone does not
/// answer there, so the caller has read the wrong pair. Otherwise as
/// [`read`].
pub(super) fn faces_parted<T: ScalarLanes>(
    regions: &mut FaceRegions<'_, T>,
    fa: FaceKey,
    fb: FaceKey,
) -> Result<FacesParted, PairUnread> {
    let (seat, band) = (Seat::own(regions.body()), regions.band());
    let (ca, cb) = seated_carriers((seat, fa), (seat, fb))?;
    assert!(
        matches!(
            (&ca, &cb),
            (
                geom_brep::CarrierDesc::Plane(_),
                geom_brep::CarrierDesc::Plane(_)
            )
        ),
        "faces_parted reads two plane faces: a curved face's boundary alone does not bound its \
         stand-off, and {} against {} was asked",
        ca.kind(),
        cb.kind()
    );
    let mut region = |_, face| regions.region(face);
    let held = [
        held(
            (seat, PairSide::First, &[fa].into()),
            (seat, fb),
            &mut region,
        )?,
        held(
            (seat, PairSide::Second, &[fb].into()),
            (seat, fa),
            &mut region,
        )?,
    ];
    for seat_held in &held {
        let (on, reach) = seat_held
            .faces
            .first()
            .unwrap_or_else(|| unreachable!("each seat reads its decided face"));
        let parted = reach.known().iter().any(|&point| {
            some_point_as(
                reach,
                point,
                &seat_held.against,
                CarrierPairRead::SomePoint,
                band,
            )
            .is_ok()
        });
        if parted {
            continue;
        }
        let reading =
            match all_points_between(reach, on, &seat_held.against, PAIR_EVERY_POINT, band) {
                Ok(All::Zero(claim)) => UnpartedReading::Zero(claim.margin()),
                Err(AllRefused::InBand(diag)) => UnpartedReading::InBand(diag),
                Ok(All::Nonzero(_)) => reach
                    .known()
                    .iter()
                    .find_map(|&point| {
                        match some_point_as(
                            reach,
                            point,
                            &seat_held.against,
                            CarrierPairRead::SomePoint,
                            band,
                        ) {
                            Err(SomeRefused::InBand(diag)) => Some(UnpartedReading::InBand(diag)),
                            _ => None,
                        }
                    })
                    .unwrap_or_else(|| {
                        unreachable!(
                            "a plane face decided past the band at every point has no corner read \
                         past the band or in band: the range over its cover and the readings at \
                         its corners are one computation, so one is wrong"
                        )
                    }),
                Err(AllRefused::MissInBand(_) | AllRefused::Disjoint(_)) => {
                    unreachable!("two planes have no tilt, so one bound is read and none misses it")
                }
                Err(AllRefused::NoRegion | AllRefused::NoBound) => {
                    return Err(PairUnread::Extent(seat_held.blame));
                }
            };
        let arm = held[0].faces.first().map_or_else(
            || unreachable!("each seat reads its decided face"),
            |(_, reach)| reach.ball().lever(),
        );
        let relation = geom_brep::carrier_eq::carrier_orientation(&ca, &cb, arm, band)
            .unwrap_or_else(|| unreachable!("two descriptions of one kind"));
        return Ok(FacesParted::Unparted { reading, relation });
    }
    Ok(FacesParted::Each)
}

/// **A point known on a face read, past the band from the other seat's
/// carrier** ([`some_point_as`]): the first, seat by seat, face by face
/// in key order, point by point as the region lists them; `None` where
/// no known point of any face stands past it.
fn first_known<T: ScalarLanes>(held: &[Held<T>; 2], band: Band) -> Option<SomeNonzero<T>> {
    held.iter()
        .flat_map(|seat| {
            seat.faces.iter().flat_map(move |(_, reach)| {
                reach.known().iter().filter_map(move |&point| {
                    some_point_as(
                        reach,
                        point,
                        &seat.against,
                        CarrierPairRead::SomePoint,
                        band,
                    )
                    .ok()
                })
            })
        })
        .next()
}

/// **A point known on a face read, whose reading from the other seat's
/// carrier lies in the band** ([`some_point_as`]'s
/// [`SomeRefused::InBand`]): the first, in [`first_known`]'s order.
/// With the face it was read on, as the seat and the place among its
/// faces read.
fn first_in_band<T: ScalarLanes>(
    held: &[Held<T>; 2],
    band: Band,
) -> Option<(Indeterminate, (usize, usize))> {
    held.iter()
        .enumerate()
        .flat_map(|(s_ix, seat)| {
            seat.faces
                .iter()
                .enumerate()
                .flat_map(move |(f_ix, (_, reach))| {
                    reach.known().iter().filter_map(move |&point| {
                        match some_point_as(
                            reach,
                            point,
                            &seat.against,
                            CarrierPairRead::SomePoint,
                            band,
                        ) {
                            Err(SomeRefused::InBand(diag)) => Some((diag, (s_ix, f_ix))),
                            _ => None,
                        }
                    })
                })
        })
        .next()
}

/// Whether one face is on a plane and the other on an elliptic cylinder:
/// two kinds, as the ladder answers of two that it holds. It holds no
/// elliptic cylinder, since beside a round one a kind says nothing of
/// whether the two are one.
fn plane_and_elliptic<T: ScalarLanes>(
    (a, fa): (Seat<'_, T>, FaceKey),
    (b, fb): (Seat<'_, T>, FaceKey),
) -> bool {
    use geom::SurfaceKind::{EllipticCylinder, Plane};
    let kind = |seat: Seat<'_, T>, face| {
        let surface = seat.body().face(face)?.surface().ok()?;
        Some(surface.kind())
    };
    matches!(
        (kind(a, fa), kind(b, fb)),
        (Some(Plane), Some(EllipticCylinder)) | (Some(EllipticCylinder), Some(Plane))
    )
}

/// The two faces' spline surfaces, each mapped through its seat's motion;
/// `None` where either face's is of another kind or does not resolve.
fn spline_surfaces<T: ScalarLanes>(
    a: (Seat<'_, T>, FaceKey),
    b: (Seat<'_, T>, FaceKey),
) -> Option<[std::sync::Arc<geom::NurbsSurface<T>>; 2]> {
    let spline = |(seat, face): (Seat<'_, T>, FaceKey)| {
        let surface = seat.body().face(face)?.surface().ok()?;
        if !matches!(surface, geom::Surface::Nurbs(_)) {
            return None;
        }
        match seat.surface(surface)? {
            geom::Surface::Nurbs(net) => Some(net),
            _ => None,
        }
    };
    Some([spline(a)?, spline(b)?])
}

/// **Two spline faces**, read on the nets of their surfaces
/// (`geom_brep::one_net`), each surface in the reading's frame.
///
/// - **One** where one map of the parameters carries one net to the other
///   within the band's zero: every point of either whole patch is then that
///   near its partner on the other, so of either face, and of any other
///   face on the same record. The faces' normals agree where their senses
///   and the map's turn say so.
/// - **No one record** where each face has a point decided past the band
///   from the other's whole patch. The points are the face's boundary
///   vertices and its edges' midpoints, and where those do not part it,
///   points inside it ([`crate::spline_region::farthest_inside`]): two faces
///   may share their whole boundary.
/// - **Undecided** otherwise.
fn spline_pair<T: ScalarLanes>(
    faces: [(Seat<'_, T>, FaceKey); 2],
    [na, nb]: &[std::sync::Arc<geom::NurbsSurface<T>>; 2],
    sides: [ReadSide<T>; 2],
    band: Band,
) -> PairVerdict<T> {
    let sense = |(seat, face): (Seat<'_, T>, FaceKey)| {
        seat.body().proven_face(face).record().sense.same_sense()
    };
    let materials_agree = sense(faces[0]) == sense(faces[1]);
    // How far a face's points stand off the other's patch: its boundary's,
    // and with `inside` those inside it.
    let off = |(seat, face): (Seat<'_, T>, FaceKey), patch: &geom::NurbsSurface<T>, inside| {
        let clearance = |p| hull_clearance(patch, seat.point(p));
        let boundary = super::face_witnesses(seat.body(), face)
            .into_iter()
            .flatten()
            .chain(super::edge_midpoints(seat.body(), face))
            .map(clearance);
        let within = if inside {
            crate::spline_region::farthest_inside(seat.body(), face, band, clearance)
        } else {
            None
        };
        let far = boundary.chain(within).reduce(T::max)?;
        Some(geom_core::k_stats::decide_reported(
            OneNetRead::OffPatch,
            Margin::of(far),
            band,
        ))
    };
    // A face's reading off the other's patch, or why it says nothing.
    let parted = |read: Option<Result<Decided, _>>| match read {
        Some(Ok(read)) if read.sign == Sign::Positive => Ok(read.margin),
        Some(Err(diag)) => Err(AttemptEnd::Undecided(OneNetRead::erase(diag))),
        Some(Ok(_)) | None => Err(AttemptEnd::Unread),
    };
    // `None` is the report of the points' attempts: the refusal says why the
    // nets did not decide.
    let ended = |ending, report| Ended { ending, report };
    let read = read_in_turn_with(
        OneNetRead::Pair,
        [Ask::Nets, Ask::Boundary, Ask::Inside],
        |ask, _| {
            Ok::<_, core::convert::Infallible>(match ask {
                Ask::Nets => match one_surface(na, nb, band) {
                    Ok(one) => {
                        let aligned = materials_agree == one.charts_agree;
                        Ok(Answered::with(
                            SplinePair::One { aligned },
                            (one.margin, one.margin),
                        ))
                    }
                    Err(why) => Err(ended(nets_end(&why), Some(why))),
                },
                Ask::Boundary | Ask::Inside => {
                    let inside = matches!(ask, Ask::Inside);
                    parted(off(faces[0], nb, inside))
                        .and_then(|first| Ok((first, parted(off(faces[1], na, inside))?)))
                        .map(|read| Answered::with(SplinePair::NoOneRecord, read))
                        .map_err(|ending| ended(ending, None))
                }
            })
        },
    );
    let read = match read {
        Ok(read) => read,
        Err(never) => match never {},
    };
    match read {
        Ok(Answered {
            answer: SplinePair::One { aligned },
            value: Some((margin, _)),
        }) => PairVerdict::One(SameCarrier {
            aligned,
            sides,
            margin,
        }),
        Ok(Answered {
            answer: SplinePair::NoOneRecord,
            value: Some((first, second)),
        }) => PairVerdict::NoOneRecord([first, second].map(|margin| geom_core::SettledSign {
            sign: Sign::Positive,
            margin,
        })),
        Ok(Answered { value: None, .. }) => {
            unreachable!("the reader door returns the value every answer here carries")
        }
        // reader_door: refusal — the pair is undecided; the report says why its nets did not decide it
        Err(Unanswered::Escalated { attempts, .. } | Unanswered::Unrecorded { attempts }) => {
            match attempts.into_iter().find_map(|(_, why)| why) {
                Some(why) => PairVerdict::NetsUndecided(why),
                None => unreachable!("the nets are read first, and end with why"),
            }
        }
    }
}

/// The readings of [`spline_pair`], in turn.
#[derive(Clone, Copy)]
enum Ask {
    /// The two nets, for one surface.
    Nets,
    /// Each face's boundary points against the other's patch, for no one
    /// record.
    Boundary,
    /// The same, with points inside each face.
    Inside,
}

/// How the nets' attempt ended.
fn nets_end(why: &NetsUndecided) -> AttemptEnd {
    match *why {
        NetsUndecided::InBand(diag) => AttemptEnd::Undecided(diag),
        // Read off structure, or decided. A fold whose other maps are open
        // is here too: their escalation is on the attempt's own record.
        NetsUndecided::NoBasis | NetsUndecided::Past(_) | NetsUndecided::Folded(_) => {
            AttemptEnd::Unread
        }
    }
}

/// What [`spline_pair`] answers, whole on the record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SplinePair {
    /// One surface, the two faces' normals agreeing where `aligned`.
    One { aligned: bool },
    /// No one record.
    NoOneRecord,
}

impl Answer for SplinePair {
    fn says(self) -> Says {
        match self {
            Self::One { aligned } => Says {
                sign: Sign::Zero,
                beside: [
                    Some((
                        OneNetRead::Facing.erased(),
                        if aligned {
                            Sign::Positive
                        } else {
                            Sign::Negative
                        },
                    )),
                    None,
                ],
            },
            Self::NoOneRecord => Says {
                sign: Sign::Positive,
                beside: [None, None],
            },
        }
    }

    fn carries(self) -> bool {
        true
    }
}

#[cfg(test)]
#[path = "verdict_rows.rs"]
pub(super) mod rows;
