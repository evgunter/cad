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
//! This module holds the verdict and that reading: the verdict's field is
//! private to it. A pair a fold step is given is restated, not read
//! ([`SameCarrier::carried`]).

use geom_brep::carrier_eq::PairDoorReading;
use geom_brep::{CarrierEqError, CarrierRelation, CarrierVerdict};
use geom_core::{Band, Decided, MarginDiag};

use super::{PairExtent, PairUnread, glue_extent, seated_carriers, seated_extent};
use crate::Seat;
use crate::entity::FaceKey;

/// **Two faces on one carrier over the whole of both**: the pair's
/// displacement bound decided Zero at every point of a ball enclosing
/// the two faces, with the orientation their senses make.
///
/// Only the face-pair door makes one
/// ([`carrier_pair_decided`](super::carrier_pair_decided),
/// [`seated_pair_decided`](super::seated_pair_decided)), from the two
/// faces, so no reading of a corner's neighbourhood is one:
///
/// ```compile_fail,E0451
/// let _ = topo::boolean::SameCarrier { aligned: true };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SameCarrier {
    aligned: bool,
}

impl SameCarrier {
    /// Whether the two faces' outward normals agree (a continuation);
    /// opposed, they rest on each other.
    #[must_use]
    pub const fn aligned(self) -> bool {
        self.aligned
    }

    /// The orientation as the carrier ladder spells it: `SameOriented`
    /// or `SameOpposite`, never `Distinct`.
    #[must_use]
    pub const fn relation(self) -> CarrierRelation {
        if self.aligned {
            CarrierRelation::SameOriented
        } else {
            CarrierRelation::SameOpposite
        }
    }

    /// **A verdict an earlier operation's reading minted, restated for a
    /// pair a fold step is given** (`GivenDecision`): the step reads
    /// nothing of the carriers, and acts on the deciding operation's
    /// verdict under the orientation its record carries.
    ///
    /// It is not a mint from the faces: nothing is read, and the step's
    /// faces need not be the ones the deciding reading enclosed
    /// (`work/oneround/a-given-one-carrier-verdict-is-used-over-faces-it-was-not-read-over.md`).
    /// Its one caller is `GluedPair::verdict`.
    pub(in crate::boolean) const fn carried(aligned: bool) -> Self {
        Self { aligned }
    }

    /// A row's stated verdict, with no reading behind it.
    ///
    /// # Panics
    ///
    /// On `Distinct`, which is no one carrier.
    #[cfg(test)]
    #[allow(clippy::panic)]
    pub(in crate::boolean) fn fixture(relation: CarrierRelation) -> Self {
        match relation {
            CarrierRelation::SameOriented => Self { aligned: true },
            CarrierRelation::SameOpposite => Self { aligned: false },
            CarrierRelation::Distinct => panic!("two carriers are not one"),
        }
    }
}

/// **What the face-pair door decided of two faces**
/// ([`carrier_pair_decided`](super::carrier_pair_decided)).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PairVerdict {
    /// One carrier over both faces, and the margin that decided it.
    One {
        /// The verdict.
        verdict: SameCarrier,
        /// The margin the coincidence was decided on.
        margin: MarginDiag,
    },
    /// Two carriers of one kind read apart at the ball's lever, with that
    /// reading. A definite sign, not shown of the two faces (module
    /// docs).
    Apart(Decided),
    /// Two carriers of two kinds, which no reading compares.
    TwoKinds,
}

impl PairVerdict {
    /// The relation, as the carrier ladder spells it: `Distinct` for
    /// two carriers, which for [`Self::Apart`] is that reading and no
    /// more (module docs).
    #[must_use]
    pub const fn relation(self) -> CarrierRelation {
        match self {
            Self::One { verdict, .. } => verdict.relation(),
            Self::Apart(_) | Self::TwoKinds => CarrierRelation::Distinct,
        }
    }

    /// The one-carrier verdict and its margin; none for two carriers.
    #[must_use]
    pub const fn one(self) -> Option<(SameCarrier, MarginDiag)> {
        match self {
            Self::One { verdict, margin } => Some((verdict, margin)),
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
) -> Result<Result<PairVerdict, CarrierEqError>, PairUnread> {
    let (ca, cb) = seated_carriers((a, fa), (b, fb))?;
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
        CarrierVerdict::One { relation, margin } => PairVerdict::One {
            verdict: match relation {
                CarrierRelation::SameOriented => SameCarrier { aligned: true },
                CarrierRelation::SameOpposite => SameCarrier { aligned: false },
                CarrierRelation::Distinct => {
                    unreachable!("the ladder's one-carrier verdict holds an orientation")
                }
            },
            margin,
        },
        CarrierVerdict::Apart(decided) => PairVerdict::Apart(decided),
        CarrierVerdict::TwoKinds => PairVerdict::TwoKinds,
    }))
}
