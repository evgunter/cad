//! **Two faces decided one carrier over both of them** ([`SameCarrier`]),
//! and the one reading that decides it ([`read`]).
//!
//! A verdict that two faces lie on one carrier is used over the faces:
//! one of the two is kept and the other dropped, or a sector of one is
//! lumped with the other's material. So it is decided over a ball
//! enclosing both faces, built here from their covers, never over the arm
//! of a corner where they meet.
//!
//! The ball is read from above. The one-carrier verdict is a Zero, sound
//! over both faces at that lever. The same reading's `Apart` is a
//! definite sign at that lever, which is not shown sound: two faces long
//! along the axis a tilt turns about read apart with every point of each
//! within the band of the other
//! (`work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`).
//!
//! This module holds the verdict, that reading, and the verdict's use
//! ([`CarrierUse`]): the fields of both are private to it. A pair a fold
//! step is given is restated as a use with no reading behind it
//! ([`CarrierUse::restated_unread`]).

use std::collections::BTreeSet;

use geom_brep::carrier_eq::PairDoorReading;
use geom_brep::{CarrierEqError, CarrierRelation, CarrierVerdict, ExtentBall};
use geom_core::{Band, Decided, MarginDiag, Real};

use super::{PairExtent, PairUnread, glue_extent, seated_carriers, seated_extent};
use crate::Seat;
use crate::SurfaceKey;
use crate::body::Body;
use crate::entity::FaceKey;

/// **Two faces on one carrier over the region read**: the pair's
/// displacement bound decided Zero at every point of a ball enclosing
/// every face it was read over, with the orientation their senses make,
/// and what it is a verdict about.
///
/// It holds, for each of the two seats read (in the order read), the
/// surface record the seat's decided face wore and the faces read over
/// on that seat (the decided face, and on a glue's moving side every
/// face the glue moves); the region read, as read; and the margin that
/// decided it. Its two seats are not interchangeable: each holds its own
/// record and its own faces, and a seat may hold faces the other does
/// not, so one record read against another over the faces of one seat
/// alone is a verdict of this type as well.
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
/// What acts on faces takes a [`CarrierUse`] of it, never the verdict:
///
/// ```compile_fail,E0308
/// fn keeps(verdict: topo::boolean::SameCarrier<f64>) {
///     let _ = topo::boolean::tables::surviving_copy(
///         topo::boolean::BooleanOp::Union,
///         verdict,
///     );
/// }
/// ```
#[derive(Clone, Debug)]
pub struct SameCarrier<T: Real> {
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

impl<T: Real> SameCarrier<T> {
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

    /// The region the verdict was read over: a ball enclosing every face
    /// it was read over, in the reading's frame.
    #[must_use]
    pub const fn region(&self) -> ExtentBall<T> {
        self.region
    }

    /// The surface record each seat's decided face wore when read, each
    /// in its body's keys.
    #[must_use]
    pub fn records(&self) -> [SurfaceKey; 2] {
        [self.sides[0].record, self.sides[1].record]
    }

    /// The faces read over on each seat, each in its body's keys.
    #[must_use]
    pub fn read_over(&self) -> [&BTreeSet<FaceKey>; 2] {
        [&self.sides[0].faces, &self.sides[1].faces]
    }

    /// **This verdict, for an act on `fa` of `a` and `fb` of `b`** (the
    /// first and second seat read): a use where each is a face read over
    /// on its seat and wears, now, the record read on it. A check by
    /// keys: it decides nothing and reads no carrier. None where either
    /// face was not read over or wears another record, of which the
    /// verdict says nothing.
    #[must_use]
    pub fn used_on(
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
            records: [self.sides[0].record, self.sides[1].record],
        })
    }
}

/// **A one-carrier verdict in use on two faces**: what keeps one of two
/// coincident faces, lumps a sector with the other's material, drops a
/// shell or moves a face onto another record takes one. It holds the
/// two faces acted on, the records they wore when checked and the
/// orientation, and decides nothing.
///
/// Its mint is a verdict's key check ([`SameCarrier::used_on`]); a pair
/// an n-ary fold step is given, which the step reads nothing of, and a
/// merge's run are restated with no reading behind them
/// ([`Self::restated_unread`]).
///
/// ```compile_fail,E0451
/// let _ = topo::boolean::CarrierUse {
///     aligned: true,
///     faces: unimplemented!(),
///     records: unimplemented!(),
/// };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarrierUse {
    aligned: bool,
    faces: [FaceKey; 2],
    records: [SurfaceKey; 2],
}

impl CarrierUse {
    /// Whether the two faces' outward normals agree (a continuation);
    /// opposed, they rest on each other.
    #[must_use]
    pub const fn aligned(self) -> bool {
        self.aligned
    }

    /// The orientation as the carrier ladder spells it.
    #[must_use]
    pub const fn relation(self) -> CarrierRelation {
        if self.aligned {
            CarrierRelation::SameOriented
        } else {
            CarrierRelation::SameOpposite
        }
    }

    /// The two faces the verdict is used on, in the order checked.
    #[must_use]
    pub const fn faces(self) -> [FaceKey; 2] {
        self.faces
    }

    /// The records the two faces wore when checked.
    #[must_use]
    pub const fn records(self) -> [SurfaceKey; 2] {
        self.records
    }

    /// **This use, acted on `fa` of the first seat and `fb` of the
    /// second**: the use itself, where they are the two faces it was
    /// checked against.
    ///
    /// # Panics
    ///
    /// Where they are not: an actor is handed the use of the pair it acts
    /// on, minted on that pair's own keys, so a miss is a kernel defect.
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

    /// **A use with no reading behind it**: `aligned` restated on `fa`
    /// of `a` and `fb` of `b` and the records they wear. Nothing is read,
    /// and nothing ties the faces to any reading: a fold step's given
    /// pair (`GivenDecision`), whose faces need not be the ones the
    /// deciding reading enclosed
    /// (`work/oneround/a-given-one-carrier-verdict-is-used-over-faces-it-was-not-read-over.md`),
    /// and a merge's run, which its own margins decided outside the
    /// face-pair door
    /// (`work/topo/the-merge-reads-two-planes-beside-the-face-pair-door-and-acts-on-a-bare-relation.md`).
    /// Its sites are counted (`scripts/gates/unread-carrier-use.sh`).
    /// None where either face does not resolve.
    pub(crate) fn restated_unread<T: Real>(
        aligned: bool,
        (a, fa): (&Body<T>, FaceKey),
        (b, fb): (&Body<T>, FaceKey),
    ) -> Option<Self> {
        Some(Self {
            aligned,
            faces: [fa, fb],
            records: [a.get_face(fa)?.surface, b.get_face(fb)?.surface],
        })
    }

    /// A row's stated use on `fa` of `a` and `fb` of `b`, with no
    /// verdict behind it.
    ///
    /// # Panics
    ///
    /// On `Distinct`, which is no one carrier, or a face that does not
    /// resolve.
    #[cfg(test)]
    #[allow(clippy::panic)]
    pub(crate) fn fixture_on<T: Real>(
        relation: CarrierRelation,
        (a, fa): (&Body<T>, FaceKey),
        (b, fb): (&Body<T>, FaceKey),
    ) -> Self {
        let mut stated = Self::fixture(relation);
        stated.faces = [fa, fb];
        stated.records = [
            a.proven_face(fa).record().surface,
            b.proven_face(fb).record().surface,
        ];
        stated
    }

    /// A row's stated use on `faces`, on no records, with no verdict
    /// behind it.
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
            records: [SurfaceKey::default(); 2],
        }
    }
}

/// **What the face-pair door decided of two faces**
/// ([`carrier_pair_decided`](super::carrier_pair_decided)).
#[derive(Clone, Debug)]
pub enum PairVerdict<T: Real> {
    /// One carrier over both faces: the verdict, which holds the margin
    /// that decided it.
    One(SameCarrier<T>),
    /// Two carriers of one kind read apart at the ball's lever, with that
    /// reading. A definite sign, not shown of the two faces (module
    /// docs).
    Apart(Decided),
    /// Two carriers of two kinds, which no reading compares.
    TwoKinds,
}

impl<T: Real> PairVerdict<T> {
    /// The relation, as the carrier ladder spells it: `Distinct` for
    /// two carriers, which for [`Self::Apart`] is that reading and no
    /// more (module docs).
    #[must_use]
    pub const fn relation(&self) -> CarrierRelation {
        match self {
            Self::One(verdict) => verdict.relation(),
            Self::Apart(_) | Self::TwoKinds => CarrierRelation::Distinct,
        }
    }

    /// The one-carrier verdict; none for two carriers.
    #[must_use]
    pub fn one(self) -> Option<SameCarrier<T>> {
        match self {
            Self::One(verdict) => Some(verdict),
            Self::Apart(_) | Self::TwoKinds => None,
        }
    }
}

/// The region a pair's verdict is read over, beside the two faces.
pub(super) enum Over<'a> {
    /// The two faces alone ([`seated_extent`]).
    Pair,
    /// The two faces and every face the verdict moves, on the moving
    /// side ([`glue_extent`]).
    Moved(
        crate::boolean::Operand,
        &'a std::collections::BTreeSet<FaceKey>,
    ),
}

/// **The face-pair reading**: the carrier ladder on the two faces'
/// descriptions, each read from its seat, over one ball enclosing both
/// faces (and the faces `over` names), built from their covers
/// ([`geom_brep::carrier_eq::pair_door_reading`]); two torus faces the
/// ring reads apart are apart only where a point of one witnesses it
/// ([`super::torus_pair_witnessed`]).
///
/// # Errors
///
/// [`PairUnread`], as [`carrier_pair_relation`](super::carrier_pair_relation);
/// the ladder's own refusals ride inside the `Ok`.
pub(super) fn read<T: geom_brep::ScalarLanes>(
    (a, fa): (Seat<'_, T>, FaceKey),
    (b, fb): (Seat<'_, T>, FaceKey),
    over: &Over<'_>,
    band: Band,
) -> Result<Result<PairVerdict<T>, CarrierEqError>, PairUnread> {
    let (ca, cb) = seated_carriers((a, fa), (b, fb))?;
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
    if let Over::Moved(side, moved) = *over {
        sides[side.index()].faces.extend(moved.iter().copied());
    }
    let extent: PairExtent<T> = match *over {
        Over::Pair => seated_extent((a, fa), (b, fb), band),
        Over::Moved(side, moved) => glue_extent(a.body(), fa, b.body(), fb, (side, moved), band),
    }
    .map_err(PairUnread::Extent)?;
    let ladder = match geom_brep::carrier_eq::pair_door_reading(&ca, &cb, &extent.consumed(), band)
    {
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
            sides: sides.clone(),
            region: extent.reach,
            margin,
        }),
        CarrierVerdict::Apart(decided) => PairVerdict::Apart(decided),
        CarrierVerdict::TwoKinds => PairVerdict::TwoKinds,
    }))
}
