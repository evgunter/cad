//! **Two faces decided one carrier over the faces read** ([`SameCarrier`]),
//! the one reading that decides it ([`read`]), and its use on the faces
//! an act acts on ([`CarrierUse`]).
//!
//! A verdict that two faces lie on one carrier is used over the faces:
//! one of the two is kept and the other dropped, or a sector of one is
//! lumped with the other's material. So it is decided over every face it
//! is read over (the two decided faces, and on a glue's moving side the
//! faces the glue moves), never over the arm of a corner where they
//! meet: two planes' displacement over those faces themselves, read on
//! their boundaries, and every other kind's over a ball enclosing them,
//! built here from their covers, which levers every kind's angular data.
//!
//! The ball is read from above. The one-carrier verdict is a Zero, sound
//! over the faces read at that lever. The same reading's `Apart` is a
//! definite sign at that lever, which is not shown sound: two faces long
//! along the axis a tilt turns about read apart with every point of each
//! within the band of the other
//! (`work/lever/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`).
//!
//! This module holds the verdict, that reading, the verdict's use and
//! what the glue records of a pair glued one carrier
//! ([`OneCarrierGlue`]): the fields of each are private to it. A pair a
//! fold step is given is restated as a use with no reading behind it
//! ([`OneCarrierGlue::unread_use_on`]).

use std::collections::BTreeSet;

use geom_brep::carrier_eq::PairDoorReading;
use geom_brep::one_net::{NetsUndecided, OneNetRead, hull_clearance, one_surface};
use geom_brep::plane_gap::FacesReach;
use geom_brep::{CarrierEqError, CarrierRelation, CarrierVerdict, ExtentBall, ScalarLanes};
use geom_core::decision::Names as _;
use geom_core::k_stats::{
    Answer, Answered, AttemptEnd, Ended, Says, Unanswered, read_in_turn_with,
};
use geom_core::{Band, Decided, Margin, MarginDiag, Sign};

use super::{PairExtent, PairUnread, glue_extent, held_extent, seated_carriers, seated_extent};
use crate::Seat;
use crate::SurfaceKey;
use crate::body::Body;
use crate::entity::FaceKey;
use crate::face_balls::FaceBalls;

/// **Two faces on one carrier over the region read**: the pair's
/// displacement bound decided Zero over every face it was read over (two
/// planes' gap over those faces' own region, every other kind's bound
/// over a ball enclosing them), with the orientation their senses make,
/// and what it is a verdict about.
///
/// It holds, for each of the two seats read (in the order read), the
/// surface record the seat's decided face wore and the faces read over
/// on that seat: the decided face, and on a glue's moving side every
/// face the glue moves. It holds the region read, as read, and the
/// margin that decided it. This is the two-seat reading the face-pair
/// door takes today; a reading of one moved face against a kept record
/// with no face of its own read is not one this type is minted for.
///
/// At each scalar the door reads at ([`ScalarLanes`]): at `f64` the
/// region is the ball as rounded and the margin the value read; at
/// `Interval` the region is an enclosure of that ball; at `Dual` and
/// `Sym` the region carries channels no reader of a verdict reads, and
/// the verdict is of the primal value; at the metering `Probe` it is the
/// `f64` verdict, its readings metered.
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
///     region: unimplemented!(),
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
    sides: [ReadSide; 2],
    region: ExtentBall<T>,
    margin: MarginDiag,
}

/// One seat of a reading: the record its decided face wore and the
/// faces read over on it, in its body's keys.
#[derive(Clone, Debug)]
struct ReadSide {
    record: SurfaceKey,
    faces: BTreeSet<FaceKey>,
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

    /// The ball enclosing every face the verdict was read over, in the
    /// reading's frame: the arm the ladder levered its angular data at,
    /// and the region a curved pair's bound was read over. Two planes'
    /// coincidence was read over the faces themselves.
    #[must_use]
    pub const fn region(&self) -> ExtentBall<T> {
        self.region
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
        let read = |body: &Body<T>, face: FaceKey, side: &ReadSide| {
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
    /// One carrier over both faces: the verdict, which holds the margin
    /// that decided it.
    One(SameCarrier<T>),
    /// Two carriers of one kind read apart at the ball's lever, with that
    /// reading. A definite sign, not shown of the two faces (module
    /// docs).
    // The Boolean has another `Apart`, which this is not.
    Apart(Decided),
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
    /// two carriers, which for [`Self::Apart`] is that reading and no
    /// more (module docs). `None` for two spline faces not decided one:
    /// `Distinct` licenses what reads two carriers as crossing at most
    /// along a curve, and neither [`Self::NoOneRecord`] nor
    /// [`Self::NetsUndecided`] says that.
    #[must_use]
    pub const fn relation(&self) -> Option<CarrierRelation> {
        match self {
            Self::One(verdict) => Some(verdict.relation()),
            Self::Apart(_) | Self::TwoKinds => Some(CarrierRelation::Distinct),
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
            Self::Apart(_) | Self::TwoKinds | Self::NoOneRecord(_) | Self::NetsUndecided(_) => None,
        }
    }
}

/// The region a pair's verdict is read over, beside the two faces.
pub(super) enum Over<'a, 'b, T: ScalarLanes> {
    /// The two faces alone ([`seated_extent`]).
    Pair,
    /// The two faces alone, both of the one body whose balls these are,
    /// each read as it stands ([`held_extent`]).
    Held(&'a mut FaceBalls<'b, T>),
    /// The two faces and every face the verdict moves, on the moving
    /// side ([`glue_extent`]).
    Moved(geom_brep::PairSide, &'a std::collections::BTreeSet<FaceKey>),
}

/// **The face-pair reading**: the carrier ladder on the two faces'
/// descriptions, each read from its seat, over one ball enclosing both
/// faces (and the faces `over` names), built from their covers, two
/// planes' displacement read over those faces themselves
/// ([`geom_brep::carrier_eq::pair_door_reading_over`]; a face no
/// boundary or cover reads leaves the pair on the ball); two torus faces the
/// ring reads apart are apart only where a point of one witnesses it
/// ([`super::torus_pair_witnessed`]). Two spline faces have no
/// description, and are read on their nets ([`spline_pair`]); nor has an
/// elliptic cylinder, which beside a plane is of another kind
/// ([`plane_and_elliptic`]).
///
/// # Errors
///
/// [`PairUnread`], as [`carrier_pair_relation`](super::carrier_pair_relation);
/// the ladder's own refusals ride inside the `Ok`.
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
        },
        ReadSide {
            record: record(b, fb),
            faces: [fb].into(),
        },
    ];
    if let Over::Moved(side, moved) = over {
        side.of(sides.each_mut())
            .faces
            .extend(moved.iter().copied());
    }
    let extent: PairExtent<T> = match over {
        Over::Pair => seated_extent((a, fa), (b, fb), band),
        Over::Held(balls) => held_extent(balls, fa, fb),
        Over::Moved(side, moved) => glue_extent(a.body(), fa, b.body(), fb, (side, moved), band),
    }
    .map_err(PairUnread::Extent)?;
    let (ca, cb) = match (carriers, splines) {
        (Some(carriers), _) => carriers,
        (None, Some(splines)) => {
            return Ok(Ok(spline_pair(
                [(a, fa), (b, fb)],
                &splines,
                (sides, extent.reach),
                band,
            )));
        }
        (None, None) => unreachable!("a pair with no spline surfaces reads its carriers"),
    };
    // Every face read over, as the pieces of its region, each in its
    // seat's frame; where one face does not read, none is read, and two
    // planes are read over the ball.
    let faces = || {
        [(a, &sides[0]), (b, &sides[1])]
            .into_iter()
            .try_fold(FacesReach::none(), |mut reach, (seat, side)| {
                let mut pieces = Vec::new();
                for &f in &side.faces {
                    pieces.extend(super::face_pieces(seat.body(), f, band)?);
                }
                reach.seat(seat.motion().copied(), pieces);
                Some(reach)
            })
            .unwrap_or_else(FacesReach::none)
    };
    let door =
        geom_brep::carrier_eq::pair_door_reading_over(&ca, &cb, &extent.consumed(), faces, band);
    if std::env::var_os("ZZ").is_some() {
        eprintln!(
            "DOOR {fa:?} {fb:?} ball R={:?} -> {door:?} ; faces sup={:?}",
            extent.reach,
            match (&ca, &cb) {
                (geom_brep::CarrierDesc::Plane(p), geom_brep::CarrierDesc::Plane(q)) => faces()
                    .sup(&geom_brep::plane_gap::PlaneGap::of(
                        p,
                        q,
                        CarrierRelation::Distinct
                    )),
                _ => None,
            }
        );
    }
    let ladder = match door {
        Ok(PairDoorReading::RingApart {
            relation, upper, ..
        }) => super::torus_pair_witnessed((a, fa, &ca), (b, fb, &cb), (relation, upper), band),
        Ok(PairDoorReading::Verdict(verdict)) => Ok(verdict),
        Err(refusal) => Err(refusal),
    };
    Ok(ladder.map(|verdict| match verdict {
        CarrierVerdict::One { relation, margin } => PairVerdict::One(SameCarrier {
            aligned: match relation {
                CarrierRelation::SameOriented => true,
                CarrierRelation::SameOpposite => false,
                CarrierRelation::Distinct => {
                    unreachable!("the ladder's one-carrier verdict holds an orientation")
                }
            },
            sides,
            region: extent.reach,
            margin,
        }),
        CarrierVerdict::Apart(decided) => PairVerdict::Apart(decided),
        CarrierVerdict::TwoKinds => PairVerdict::TwoKinds,
    }))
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
    (sides, region): ([ReadSide; 2], ExtentBall<T>),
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
            region,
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
