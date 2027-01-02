//! **`carrier_eq`** — the oriented-carrier-equality ladder,
//! kind-generalized (CONTACT-DESIGN C4's `Rest` table).
//!
//! [`crate::oriented_plane_eq`] answers "same plane?" through two
//! rungs: definite geometric difference, else a coincidence decided by
//! its margin — Zero glues, in band refuses. `Rest` generalizes S1's
//! planar vocabulary to every carrier kind, so the ladder generalizes
//! with it: the same three verdicts ([`CarrierRelation`]) and the same
//! refusal type ([`CarrierEqError`]) for every kind. The plane, sphere,
//! cylinder and cone arms walk their data on the same rungs; the torus
//! arm reads the pair's own coincidence over the whole ring (below):
//!
//! | kind | defining data | margins, each at its named lever arm |
//! |------|---------------|--------------------------------------|
//! | plane | origin, outward normal | `PlaneEqRead::Parallel` (·arm), `PlaneEqRead::Offset` |
//! | sphere | centre, radius | `CarrierEqRead::SphereCenter`, `CarrierEqRead::SphereRadius` |
//! | cylinder | axis line, radius | `CarrierEqRead::CylAxisParallel` (·arm), `CarrierEqRead::CylAxisOffset`, `CarrierEqRead::CylRadius` |
//! | torus | centre, axis line, both radii | the pair's own coincidence ([`crate::tori_coincide`]): `TorusDatum::AxisTilt` (·the larger major radius), `TorusDatum::Centre`, `TorusDatum::MajorRadius`, `TorusDatum::MinorRadius`, `TorusCoincidenceRead::Coincident` |
//! | cone | apex, axis line, slope | `CarrierEqRead::ConeApex`, `CarrierEqRead::ConeAxisParallel` (·arm), `CarrierEqRead::ConeHalfAngle` (the sine of the half-angles' difference, ·arm) |
//!
//! The lever arms: an ANGULAR margin (two normalized directions
//! crossed) is dimensionless, so it is metered at the extent over which
//! the verdict is consumed ([`ConsumedExtent`]), turning it into the
//! displacement the misalignment induces there. A LENGTH margin (a
//! centre separation, a radius difference, a point-to-axis distance) is
//! already in metres and is metered at unit arm; multiplying it by the
//! extent would price the same error twice. The torus is the exception:
//! its coincidence reads the whole ring, its tilt levered at the larger
//! major radius, so a datum past the band moves the ring by that much
//! somewhere, not necessarily on the faces. Its `Apart` is the ring's;
//! the face-pair door, which holds the faces, asks them for a witness
//! of it ([`PairDoorReading::RingApart`]).
//!
//! **At the face-pair door a coincidence is read as one
//! displacement**, not datum by datum: each datum just inside the band
//! would let the carriers stand nearly twice the band apart where their
//! errors add up. That door ([`pair_door_reading`]) glues a pair only
//! where the displacement's upper bound over the pair's consumed extent
//! decides Zero too. A corner site reads each datum on its own over its
//! own arm, since there every verdict but `Distinct` refuses an unglued
//! pair, and a glued pair is read through its record, never the ladder.
//!
//! **Orientation across kinds.** The plane arm's Same± verdict is a
//! statement about MATERIAL SIDES, and so is every other arm's: a
//! sphere's, cylinder's, torus's or cone's description carries the
//! `outward` bit saying whether the face's outward normal points away
//! from the centre, the axis or the tube's spine circle (S10's sense
//! fold, one dimension curved).
//! `Rest` contact is precisely [`CarrierRelation::SameOpposite`] — a
//! peg's convex wall against a bore's concave wall is the curved
//! spelling of two boxes' opposed faces. Aligned coincidence is
//! CONTAINMENT, not contact (the C1 lemma); the carrier ladder
//! reports it honestly as `SameOriented`, and it is the caller's
//! contact door that refuses it.
//!
//! **A margin decided Zero glues** (D10, Booleans). Two independently
//! authored spheres with equal radii and centres are one carrier
//! exactly as two equal planes are, and the decided margin rides out
//! with the verdict ([`CarrierVerdict`]) for the caller to record.
//! Whether they are one CONSTRUCTION is the
//! document's coincidence door's question, never the kernel's. A datum
//! in band is a sliver and refuses ([`CarrierEqError::Undecided`]).

use geom_core::decision::Escalation;
use geom_core::ladder::{IdentityLadder, Kept};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, MarginDiag, Point3, Sign, UnitVec3, Vec3,
};

use geom_core::k_stats::decide_reported;

use crate::plane_eq::{PlaneDesc, PlaneRung, plane_ladder};
use crate::plane_gap::{FacesReach, PlaneGap};

geom_core::decisions! {
    /// Whether two surfaces share one carrier, datum by datum, and how
    /// far apart two that do not are.
    pub enum CarrierEqRead {
        /// Two spheres share a centre.
        SphereCenter,
        /// Two spheres share a radius.
        SphereRadius,
        /// Two cylinders' axes are parallel.
        CylAxisParallel,
        /// Two cylinders' axes are one line.
        CylAxisOffset,
        /// Two cylinders share a radius.
        CylRadius,
        /// Two cones share an apex.
        ConeApex,
        /// Two cones' axes are parallel.
        ConeAxisParallel,
        /// Two cones share a half-angle.
        ConeHalfAngle,
        /// Two cones' axes make an acute angle.
        ConeAxesAcute,
        /// Two planes stand apart over their reach.
        PlaneReach,
        /// Two planes' reach decides both ways.
        PlaneReachStraddle,
        /// Two spheres stand apart over their reach.
        SphereReach,
        /// Two spheres' reach decides both ways.
        SphereReachStraddle,
        /// Two cylinders stand apart over their reach.
        CylReach,
        /// Two cylinders' reach decides both ways.
        CylReachStraddle,
        /// Two cones stand apart over their reach.
        ConeReach,
        /// Two cones' reach decides both ways.
        ConeReachStraddle,
    }
}

/// The relation between two oriented carriers: the three outcomes
/// every kind's ladder produces.
///
/// This is ONE type across kinds, the plane ladder's
/// ([`crate::oriented_plane_eq`]) included. A parallel per-kind verdict
/// enum would let a caller handle "same carrier" for planes and forget
/// it for cylinders.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CarrierRelation {
    /// Same carrier, same material side (the ⁺ case of Eq. 15.3 and
    /// its curved analogues) — flush walls, and the merge stage's
    /// pair.
    SameOriented,
    /// Same carrier, opposite material sides (the ⁻ case) — this, and
    /// only this, is `Rest` contact.
    SameOpposite,
    /// Definitely different carriers.
    Distinct,
}

/// **What the ladder decided of two carriers**, with the reading it
/// decided on: the carriers' identity holds on the margin that decided
/// it, they differ on the datum decided past the band, or they are two
/// kinds, which no datum decides. A verdict on the carriers' data, not
/// on any face of them: what a pair of faces holds is the face-pair
/// door's (`topo::boolean::PairVerdict`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CarrierVerdict {
    /// The identity holds: the decided orientation
    /// ([`CarrierRelation::SameOriented`] or
    /// [`CarrierRelation::SameOpposite`], never `Distinct`), and the margin
    /// that decided it: every datum's Zero, with the displacement's bound
    /// where the face-pair door read it.
    Holds {
        /// The decided orientation.
        relation: CarrierRelation,
        /// The margin that decided the coincidence.
        margin: MarginDiag,
    },
    /// Two carriers of one kind differ: the reading of the datum decided
    /// past the band, and the reading of the displacement's upper bound
    /// over the extent (each kind's sum, a torus pair's ring bound): how
    /// far apart the carriers stand there at most.
    Differs {
        /// The datum decided past the band.
        by: Decided,
        /// The displacement's upper bound, as read.
        upper: MarginDiag,
    },
    /// Two carriers of two kinds: a plane is not a cylinder at any
    /// radius, so no datum is read.
    TwoKinds,
}

impl CarrierVerdict {
    /// The verdict as a relation: `Distinct` for two carriers.
    #[must_use]
    pub const fn relation(self) -> CarrierRelation {
        match self {
            Self::Holds { relation, .. } => relation,
            Self::Differs { .. } | Self::TwoKinds => CarrierRelation::Distinct,
        }
    }

    /// The orientation and margin of one carrier; `None` for two.
    #[must_use]
    pub const fn one(self) -> Option<(CarrierRelation, MarginDiag)> {
        match self {
            Self::Holds { relation, margin } => Some((relation, margin)),
            Self::Differs { .. } | Self::TwoKinds => None,
        }
    }
}

/// Typed refusal of [`carrier_eq`] and of the plane ladder
/// ([`crate::oriented_plane_eq`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CarrierEqError {
    /// A rung of the plane ladder could not decide: the only rungs that
    /// escalate here (the curved data rungs refuse `Undecided` instead).
    Escalated {
        /// The rung that could not decide.
        rung: PlaneRung,
        /// Its diagnostics: the margin in band, or the one the rung
        /// decided at zero where zero does not pass.
        diag: Indeterminate,
    },
    /// A pair whose coincidence did not decide: a datum, or the
    /// displacement's bound, in band (a sliver, F6), over an enclosure
    /// spanning past the band (a box wider than it), or poisoned, or the
    /// data decided `Zero` beside a bound decided past the band (a
    /// straddle). Which of these a reading is, its margin says
    /// ([`geom_core::Indeterminate::edge_reach`]). Carries
    /// the orientation the data rungs had ALREADY decided before the
    /// refusal (alignment is settled before the coincidence margins are
    /// taken), so a refusal can name the class a glue would take without
    /// re-running any decide on the error path.
    Undecided {
        /// What the coincidence measure read.
        coincidence: CoincidenceMeasure,
        /// The decided orientation: [`CarrierRelation::SameOriented`]
        /// or [`CarrierRelation::SameOpposite`], never `Distinct`.
        relation: CarrierRelation,
    },
}

impl CarrierEqError {
    /// The margin the refusal quotes: the escalated rung's, or the
    /// undecided coincidence's measure.
    #[must_use]
    pub const fn reported(&self) -> Indeterminate {
        match *self {
            Self::Escalated { diag, .. } => diag,
            Self::Undecided { coincidence, .. } => coincidence.reported(),
        }
    }
}

/// What an undecided coincidence's measure read
/// ([`CarrierEqError::Undecided`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CoincidenceMeasure {
    /// A datum, or the displacement over the pair's extent, did not
    /// decide: in band; over an enclosure spanning past the band; or read
    /// `Zero` from below and past the band from above, a straddle
    /// ([`geom_core::ladder::data_beneath_sum`]). The first lies inside
    /// both of the band's edges; the other two reach one
    /// ([`geom_core::Indeterminate::edge_reach`]).
    Undecided(Indeterminate),
    /// A datum is not finite: poisoned input, which no move of the
    /// faces reads. A value was read and is no number; contrast
    /// [`Self::Unread`], where every value read is a number and the
    /// point that would decide was never found.
    Poisoned(Indeterminate),
    /// No point the claim needs is known: the boundary's points read in
    /// band and no point inside the face whose reading is quoted was
    /// decided to lie in it (the placement door placed none; a face too
    /// thin or degenerate for one is a common reason). Quotes the
    /// boundary's in-band reading, a finite one, unlike
    /// [`Self::Poisoned`].
    Unread(Indeterminate),
    /// The two bounds on every point of a face, its cover's own range and
    /// its tilt's, miss by a gap in the band
    /// ([`crate::claim::AllRefused::MissInBand`]). Quotes the gap, which is
    /// between the bounds: no face's stand-off from a carrier was read, so
    /// nothing says the faces are near one carrier.
    BoundsMiss(Indeterminate),
}

impl CoincidenceMeasure {
    /// The margin the measure read, with its band, as the payload a
    /// refusal quotes.
    #[must_use]
    pub const fn reported(self) -> Indeterminate {
        match self {
            Self::Undecided(diag)
            | Self::Poisoned(diag)
            | Self::Unread(diag)
            | Self::BoundsMiss(diag) => diag,
        }
    }

    /// One coincidence datum decided ([`ladder::decided`]): its sign and
    /// the margin the band decided, or the measure it leaves where it
    /// decides nothing. A datum that is not finite (NaN or ±∞) is
    /// unreadable whatever sign it reads: an infinite offset is no more a
    /// locus than a NaN one.
    ///
    /// [`ladder::decided`]: geom_core::ladder::decided
    pub fn decide<N: geom_core::decision::Names, T: Decide>(
        name: N,
        margin: Margin<T>,
        band: Band,
    ) -> Result<Decided, Self> {
        geom_core::ladder::decided(name, margin, band).map_err(Self::of_kept)
    }

    /// A measure that did not decide zero, as what it is ([`Kept::of`]).
    pub fn not_zero(diag: Indeterminate) -> Self {
        Self::of_kept(Kept::of(diag))
    }

    /// The gap between two bounds that did not decide
    /// ([`crate::claim::AllRefused::MissInBand`]), as what it is: poisoned
    /// where it is not finite.
    #[must_use]
    pub fn bounds_miss(diag: Indeterminate) -> Self {
        match Self::not_zero(diag) {
            Self::Undecided(diag) => Self::BoundsMiss(diag),
            measure => measure,
        }
    }

    /// A kept reading's measure: a limit is unreadable, an in-band
    /// reading undecided.
    fn of_kept(kept: Kept<Indeterminate>) -> Self {
        match kept {
            Kept::InBand(diag) => Self::Undecided(diag),
            Kept::Blocked(diag) => Self::Poisoned(diag),
        }
    }
}

/// One carrier's conventional oriented description.
///
/// Every variant carries the MATERIAL side, not the chart's: the
/// plane arm folds the face sense into `normal` (S10), and the curved
/// arms carry it as `outward`. A description built from a raw chart
/// normal would make the Same± verdict a statement about nothing.
#[derive(Clone, Copy, Debug)]
pub enum CarrierDesc<T: geom_core::Real> {
    /// A plane, by a point on it and its unit outward normal: the
    /// plane ladder's own description.
    Plane(PlaneDesc<T>),
    /// A sphere, by centre and radius.
    Sphere {
        /// The centre.
        center: Point3<T>,
        /// The radius (positive).
        radius: T,
        /// Whether the face's outward normal points AWAY from the
        /// centre (a convex wall) rather than toward it (a cavity).
        outward: bool,
    },
    /// A cylinder, by a point on its axis, the unit axis direction,
    /// and the radius. The axis is a LINE: its direction sign carries
    /// no material information, so it never enters the Same± verdict.
    Cylinder {
        /// A point on the axis.
        origin: Point3<T>,
        /// The unit axis direction.
        axis: UnitVec3<T>,
        /// The radius (positive).
        radius: T,
        /// Whether the face's outward normal points AWAY from the
        /// axis (a shaft) rather than toward it (a bore).
        outward: bool,
    },
    /// A torus, by centre, the unit axis of revolution, and the two
    /// radii. Unlike a cylinder's, the centre is a POINT of the
    /// carrier's own data (it is where the tube's midplane meets the
    /// axis), so the two carriers' centres are compared directly and
    /// no perpendicular projection is taken. The axis is a LINE: a
    /// torus is carried onto itself by reversing it, so its direction
    /// sign holds no material information.
    Torus {
        /// The centre.
        center: Point3<T>,
        /// The unit axis of revolution.
        axis: UnitVec3<T>,
        /// The radii, the ring the torus holds ([`geom::RingTorus`]).
        ring: geom::RingTorus<T>,
        /// Whether the face's outward normal points OUT of the tube (a
        /// pipe wall) rather than into it (a toroidal cavity).
        outward: bool,
    },
    /// A cone, by apex, the unit axis direction, and the slope. The
    /// carrier is the DOUBLE cone: a face's chart may place it on either
    /// nappe, so the axis is a LINE and its direction sign carries no
    /// material information. Angular data are metered from the apex,
    /// where the two carriers' displacement is the apexes' alone.
    Cone {
        /// The apex.
        apex: Point3<T>,
        /// The unit axis direction.
        axis: UnitVec3<T>,
        /// The slope of the generators off the axis.
        slope: geom::ConeSlope<T>,
        /// Whether the face's outward normal points AWAY from the axis
        /// (a spike) rather than toward it (a countersink). The chart
        /// normal points away from the axis on both nappes.
        outward: bool,
    },
}

impl<T: geom_core::Real> CarrierDesc<T> {
    /// The kind's name, for messages and the kind-mismatch rung: the
    /// surface kind's own spelling ([`geom::SurfaceKind::name`]).
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Plane { .. } => geom::SurfaceKind::Plane,
            Self::Sphere { .. } => geom::SurfaceKind::Sphere,
            Self::Cylinder { .. } => geom::SurfaceKind::Cylinder,
            Self::Torus { .. } => geom::SurfaceKind::Torus,
            Self::Cone { .. } => geom::SurfaceKind::Cone,
        }
        .name()
    }
}

/// **The region a carrier verdict is consumed on**, a ball
/// ([`crate::ExtentBall`]) that bounds the displacement between the
/// carriers from ABOVE at every consumed point and levers the angular
/// data. A pair's number is read over the extent its verdict is used over
/// (`crates/topo/README.md`, tier 3′): a coincidence makes the two faces
/// one over all of both, so its ball encloses both faces; a touch is
/// used only where both faces are, so a face–face tangency's is the ball
/// about the two faces' meet, at the door that glues it and at rest
/// alike.
#[derive(Clone, Copy, Debug)]
pub struct ConsumedExtent<T: geom_core::Real> {
    /// The ball the verdict is read over.
    pub reach: crate::ExtentBall<T>,
}

impl<T: geom_core::Real> ConsumedExtent<T> {
    /// The extent a ball enclosing it names.
    #[must_use]
    pub fn new(reach: crate::ExtentBall<T>) -> Self {
        Self { reach }
    }

    /// The ball of radius `arm` about the origin: the extent a bare arm
    /// names, for the rows that meter at one (test builds, and `topo`'s
    /// through `test-support`).
    #[cfg(any(test, feature = "test-support"))]
    #[doc(hidden)]
    pub fn arm(arm: T) -> Self {
        Self::new(crate::ExtentBall::fixture(Point3::origin(), arm))
    }
}

/// The ladder's inventory as its refusals name it: a literal, so a
/// refusal can `concat!` it, which [`INVENTORY`]'s row checks.
macro_rules! inventory_named {
    () => {
        "plane, sphere, cylinder, torus, cone"
    };
}

/// **The surface kinds the ladder carries a description for**
/// ([`CarrierDesc`]): the `Rest` table's inventory. A face on any other
/// kind (a spline, a fitted surface) has no description to compare
/// (`carrier_pair::PairUnread::OutsideInventory`), and is not
/// declarable, save beside a spline face where it is one: two of them are
/// read on their nets ([`crate::one_net`]).
pub const INVENTORY: [geom::SurfaceKind; 5] = [
    geom::SurfaceKind::Plane,
    geom::SurfaceKind::Sphere,
    geom::SurfaceKind::Cylinder,
    geom::SurfaceKind::Torus,
    geom::SurfaceKind::Cone,
];

/// Is `kind` in the ladder's [`INVENTORY`]?
pub fn in_inventory(kind: geom::SurfaceKind) -> bool {
    INVENTORY.contains(&kind)
}

/// The refusal of a glued face outside [`INVENTORY`], at the glue door
/// and in the contact lane.
pub const OUTSIDE_REST_INVENTORY: &str = concat!(
    "a glued face's surface kind is outside the Rest ladder's inventory (",
    inventory_named!(),
    ")"
);

/// **The curved kinds the ladder decides exactly**, on its
/// sphere and cylinder data rungs: the curved surfaces whose aligned
/// pairs the census reads as one carrier. A subset of [`INVENTORY`]:
/// the census's same-side arm reads a pair's shared interior through
/// the faces' tangent cones at its witnesses, which it reads for these
/// two kinds; a torus or cone pair stays the census's
/// (`work/atrest/curved-copies-filling-one-volume-read-as-undecidable.md`).
pub fn exact_curved<T: geom_core::Real>(s: &geom::Surface<T>) -> bool {
    matches!(
        s,
        geom::Surface::Cylinder { .. } | geom::Surface::Sphere { .. }
    )
}

/// **`carrier_eq`** — module docs for the ladder. `extent` is the
/// region the verdict is consumed on, which levers the ANGULAR margins;
/// `band` the run's linear band.
///
/// # Errors
///
/// [`CarrierEqError`] — sliver escalation, or an undecided coincidence.
pub fn carrier_eq<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    extent: &ConsumedExtent<T>,
    band: Band,
) -> Result<CarrierRelation, CarrierEqError> {
    carrier_eq_reading(c1, c2, extent, band).map(CarrierVerdict::relation)
}

/// [`carrier_eq`] with the reading that decided it, which the caller
/// records as the coincidence's row: each datum read
/// on its own, the angular ones levered at the extent
/// ([`at_consumed_extent`]).
pub(crate) fn carrier_eq_reading<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    extent: &ConsumedExtent<T>,
    band: Band,
) -> Result<CarrierVerdict, CarrierEqError> {
    ladder_reading(c1, c2, extent, band).map(PairDoorReading::verdict)
}

/// **What the face-pair door read of two carriers**
/// ([`pair_door_reading`]): the ladder's verdict, or two tori the ring
/// reads apart, which the faces need not be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PairDoorReading {
    /// The ladder's verdict.
    Verdict(CarrierVerdict),
    /// Two tori whose ring a datum reads apart
    /// ([`crate::TorusCoincidence::Apart`]): the caller's face-pair
    /// door, which holds the faces, asks them for a witness of it.
    RingApart {
        /// The orientation the two tori's senses make.
        relation: CarrierRelation,
        /// The datum's reading.
        by: Decided,
        /// The ring's upper bound, decided past the band with the datum.
        upper: Decided,
    },
}

impl PairDoorReading {
    /// The reading as the ladder's verdict: the ring apart is two
    /// carriers, on its datum's reading.
    #[must_use]
    pub const fn verdict(self) -> CarrierVerdict {
        match self {
            Self::Verdict(verdict) => verdict,
            Self::RingApart { by, upper, .. } => CarrierVerdict::Differs {
                by,
                upper: upper.margin,
            },
        }
    }
}

/// The ladder over each kind's data ([`carrier_eq_reading`]), the ring's
/// apart kept apart for the face-pair door ([`PairDoorReading`]).
fn ladder_reading<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    extent: &ConsumedExtent<T>,
    band: Band,
) -> Result<PairDoorReading, CarrierEqError> {
    let (c1, c2, arm) = at_consumed_extent(c1, c2, extent.reach);
    let verdict = match (&c1, &c2) {
        (CarrierDesc::Plane(p1), CarrierDesc::Plane(p2)) => plane_ladder(p1, p2, extent, band),
        (
            CarrierDesc::Sphere {
                center: p1,
                radius: r1,
                outward: w1,
            },
            CarrierDesc::Sphere {
                center: p2,
                radius: r2,
                outward: w2,
            },
        ) => data_rungs(
            &sphere_data(*p1, *r1, *p2, *r2),
            *w1 == *w2,
            || upper_read(&c1, &c2, extent.reach, band),
            band,
        ),
        (
            CarrierDesc::Cylinder {
                origin: p1,
                axis: a1,
                radius: r1,
                outward: w1,
            },
            CarrierDesc::Cylinder {
                origin: p2,
                axis: a2,
                radius: r2,
                outward: w2,
            },
        ) => data_rungs(
            &cylinder_data((*p1, a1.get(), *r1), (*p2, a2.get(), *r2), arm),
            *w1 == *w2,
            || upper_read(&c1, &c2, extent.reach, band),
            band,
        ),
        (
            CarrierDesc::Torus {
                center: p1,
                axis: a1,
                ring: r1,
                outward: w1,
            },
            CarrierDesc::Torus {
                center: p2,
                axis: a2,
                ring: r2,
                outward: w2,
            },
        ) => {
            let same = if w1 == w2 {
                CarrierRelation::SameOriented
            } else {
                CarrierRelation::SameOpposite
            };
            let undecided = |coincidence| CarrierEqError::Undecided {
                coincidence,
                relation: same,
            };
            return match crate::tori_coincide(torus((*p1, *a1, *r1)), torus((*p2, *a2, *r2)), band)
            {
                crate::TorusCoincidence::One(margin) => {
                    Ok(PairDoorReading::Verdict(CarrierVerdict::Holds {
                        relation: same,
                        margin,
                    }))
                }
                crate::TorusCoincidence::Apart { by, upper, .. } => {
                    Ok(PairDoorReading::RingApart {
                        relation: same,
                        by,
                        upper,
                    })
                }
                crate::TorusCoincidence::Undecided(diag) => {
                    Err(undecided(CoincidenceMeasure::not_zero(diag)))
                }
            };
        }
        (
            CarrierDesc::Cone {
                apex: p1,
                axis: a1,
                slope: t1,
                outward: w1,
            },
            CarrierDesc::Cone {
                apex: p2,
                axis: a2,
                slope: t2,
                outward: w2,
            },
        ) => data_rungs(
            &cone_data((*p1, a1.get(), *t1), (*p2, a2.get(), *t2), arm),
            *w1 == *w2,
            || upper_read(&c1, &c2, extent.reach, band),
            band,
        ),
        // Different kinds: definitely different carriers. A plane is
        // not a cylinder at any radius, so this needs no numerics.
        _ => Ok(CarrierVerdict::TwoKinds),
    };
    verdict.map(PairDoorReading::Verdict)
}

/// [`carrier_eq_reading`] at the FACE-PAIR door: a coincidence glues
/// the pair only where the displacement's upper bound over the pair's
/// extent decides Zero too ([`coincident_over_extent`]). A torus pair's
/// coincidence already stands on that bound
/// ([`crate::tori_coincide`]), and a torus pair the ring reads apart
/// comes back as such, for the door to ask the faces for a witness
/// ([`PairDoorReading::RingApart`]).
///
/// This reads every kind's bound over the extent's ball: the door for
/// a reader that holds no faces. A door that holds them reads two
/// planes over the faces themselves ([`pair_door_reading_over`]).
///
/// # Errors
///
/// As [`carrier_eq`].
pub fn pair_door_reading<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    extent: &ConsumedExtent<T>,
    band: Band,
) -> Result<PairDoorReading, CarrierEqError> {
    pair_door_reading_over(c1, c2, extent, FacesReach::none, band)
}

/// [`pair_door_reading`] with two planes' displacement read over the
/// faces the verdict is read over ([`FacesReach`]): the two planes' gap
/// ([`PlaneGap`]), its largest magnitude over every piece of those
/// faces' regions, read here. Two planes whose faces read decide their
/// coincidence on that reading, under the same rows; with no faces
/// ([`FacesReach::none`]), on the ball's bound. Every other kind reads
/// the ball's bound, its displacement not affine in the point. A
/// displacement that does not decide `Zero` (in band, spanning past the
/// band, or a straddle) is [`CarrierEqError::Undecided`].
///
/// The region a verdict is used over is the faces' regions, read as
/// their covers; the ball is that region's payload (`crates/geom-core/README.md`,
/// the consumed extent; DESIGN `[coincidence.door]`). Each face lies in
/// the ball, so on two planes the faces' reading is that region's, from
/// above, where the ball's bounds it over the whole ball. The door reads
/// the faces' geometry itself: no caller hands it a bound. `faces` is
/// asked, and what its reading decides logged, only for two planes the
/// ladder has read as one.
///
/// # Errors
///
/// As [`carrier_eq`].
pub fn pair_door_reading_over<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    extent: &ConsumedExtent<T>,
    faces: impl FnOnce() -> FacesReach<T>,
    band: Band,
) -> Result<PairDoorReading, CarrierEqError> {
    match ladder_reading(c1, c2, extent, band)? {
        PairDoorReading::Verdict(CarrierVerdict::Holds { relation, margin }) => {
            let over_faces = match (c1, c2) {
                (CarrierDesc::Plane(p1), CarrierDesc::Plane(p2)) => {
                    faces().sup(&PlaneGap::of(p1, p2, relation))
                }
                _ => None,
            };
            let margin = coincident_over_extent(c1, c2, extent, over_faces, margin, band).map_err(
                |diag| CarrierEqError::Undecided {
                    coincidence: CoincidenceMeasure::not_zero(diag),
                    relation,
                },
            )?;
            Ok(PairDoorReading::Verdict(CarrierVerdict::Holds {
                relation,
                margin,
            }))
        }
        reading => Ok(reading),
    }
}

/// **The orientation two descriptions of one kind make**, as the ladder
/// labels a coincidence: two planes' normals' cosine decided a side,
/// levered at `arm` ([`crate::plane_eq::orientation`]); every curved
/// kind's material-side bits, equal or not. `None` for two kinds.
///
/// # Errors
///
/// [`CarrierEqError::Escalated`] on [`PlaneRung::Orientation`], where two
/// planes' cosine is in the band at `arm`.
pub fn carrier_orientation<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Option<Result<CarrierRelation, CarrierEqError>> {
    let same = |w1: bool, w2: bool| {
        Ok(if w1 == w2 {
            CarrierRelation::SameOriented
        } else {
            CarrierRelation::SameOpposite
        })
    };
    Some(match (c1, c2) {
        (CarrierDesc::Plane(p1), CarrierDesc::Plane(p2)) => {
            crate::plane_eq::orientation(p1.normal.dot(p2.normal), arm, band)
        }
        (CarrierDesc::Sphere { outward: w1, .. }, CarrierDesc::Sphere { outward: w2, .. })
        | (CarrierDesc::Cylinder { outward: w1, .. }, CarrierDesc::Cylinder { outward: w2, .. })
        | (CarrierDesc::Torus { outward: w1, .. }, CarrierDesc::Torus { outward: w2, .. })
        | (CarrierDesc::Cone { outward: w1, .. }, CarrierDesc::Cone { outward: w2, .. }) => {
            same(*w1, *w2)
        }
        _ => return None,
    })
}

/// A margin the ladder reads, by its predicate's name.
type Datum<T> = (CarrierEqRead, Margin<T>);

/// The sphere's data: centre separation, radius difference.
fn sphere_data<T: Decide>(p1: Point3<T>, r1: T, p2: Point3<T>, r2: T) -> Vec<Datum<T>> {
    vec![
        (CarrierEqRead::SphereCenter, Margin::norm3(p1 - p2)),
        (CarrierEqRead::SphereRadius, Margin::of(r1 - r2)),
    ]
}

/// The cylinder's data. The axis LINE, not the axis ray: parallelism
/// is metered on the cross product (sign-free by construction) at
/// `arm`, and the offset is the perpendicular distance from the second
/// axis point to the first axis — the two data a cylinder's axis
/// actually has.
fn cylinder_data<T: Decide>(
    (p1, a1, r1): (Point3<T>, Vec3<T>, T),
    (p2, a2, r2): (Point3<T>, Vec3<T>, T),
    arm: geom_core::Lever<T>,
) -> Vec<Datum<T>> {
    let CylinderPairData {
        tilt,
        offset,
        radius,
    } = cylinder_datum((p1, a1, r1), (p2, a2, r2), arm);
    vec![
        (CarrierEqRead::CylAxisParallel, tilt),
        (CarrierEqRead::CylAxisOffset, offset),
        (CarrierEqRead::CylRadius, radius),
    ]
}

/// **Two cylinders' data, as the ladder reads them** ([`cylinder_data`]
/// names them; topo's `cylinder_pair_data` hands them to a reader that
/// decides them under its own names).
#[derive(Clone, Copy, Debug)]
pub struct CylinderPairData<T> {
    /// The axes' tilt `|a1 × a2|`, levered at the pair's arm.
    pub tilt: Margin<T>,
    /// The second axis's distance from the first axis, read at the
    /// second axis's point nearest the pair's extent (the foot of the
    /// extent's centre on it).
    pub offset: Margin<T>,
    /// The radii's difference.
    pub radius: Margin<T>,
}

/// The one computation of [`CylinderPairData`]. Its offset and radius
/// are [`cylinder_offset`] and [`cylinder_radius`], which the pair's
/// displacement over its extent ([`reading`]) reads too.
fn cylinder_datum<T: Decide>(
    (p1, a1, r1): (Point3<T>, Vec3<T>, T),
    (p2, a2, r2): (Point3<T>, Vec3<T>, T),
    arm: geom_core::Lever<T>,
) -> CylinderPairData<T> {
    CylinderPairData {
        tilt: Margin::levered(a1.cross(a2).norm(), arm),
        offset: cylinder_offset(p1, a1, p2),
        radius: cylinder_radius(r1, r2),
    }
}

/// A second cylinder axis's distance from the first (`p1`, `a1`), read
/// at its point `p2`.
fn cylinder_offset<T: Decide>(p1: Point3<T>, a1: Vec3<T>, p2: Point3<T>) -> Margin<T> {
    Margin::norm3(perpendicular(p2 - p1, a1))
}

/// Two cylinders' radii's difference.
fn cylinder_radius<T: Decide>(r1: T, r2: T) -> Margin<T> {
    Margin::of(r1 - r2)
}

/// **Two cylinders' data over `reach`**, as [`ladder_reading`] reads
/// them: each description at the pivot [`at_consumed_extent`] puts it
/// at, the tilt at its arm. `None` where either is not a cylinder.
pub fn cylinder_data_at<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    reach: crate::ExtentBall<T>,
) -> Option<CylinderPairData<T>> {
    let (c1, c2, arm) = at_consumed_extent(c1, c2, reach);
    match (c1, c2) {
        (
            CarrierDesc::Cylinder {
                origin: p1,
                axis: a1,
                radius: r1,
                ..
            },
            CarrierDesc::Cylinder {
                origin: p2,
                axis: a2,
                radius: r2,
                ..
            },
        ) => Some(cylinder_datum((p1, a1.get(), r1), (p2, a2.get(), r2), arm)),
        _ => None,
    }
}

/// The cone's data: the apexes' separation, and the axis lines'
/// parallelism and the half-angles' difference, each by its sine
/// levered at `arm`, the reach from the apex.
fn cone_data<T: Decide>(
    (p1, a1, t1): (Point3<T>, Vec3<T>, geom::ConeSlope<T>),
    (p2, a2, t2): (Point3<T>, Vec3<T>, geom::ConeSlope<T>),
    arm: geom_core::Lever<T>,
) -> Vec<Datum<T>> {
    vec![
        (CarrierEqRead::ConeApex, Margin::norm3(p1 - p2)),
        (
            CarrierEqRead::ConeAxisParallel,
            Margin::levered(a1.cross(a2).norm(), arm),
        ),
        (
            CarrierEqRead::ConeHalfAngle,
            Margin::levered(t1.sine_from(t2), arm),
        ),
    ]
}

/// A torus description's data as the pair's coincidence reads them.
fn torus<T: geom_core::Real>(
    (center, axis, ring): (Point3<T>, UnitVec3<T>, geom::RingTorus<T>),
) -> crate::TorusData<T> {
    crate::TorusData { center, axis, ring }
}

/// `v`'s part perpendicular to the unit `axis`.
fn perpendicular<T: geom_core::Real>(v: Vec3<T>, axis: Vec3<T>) -> Vec3<T> {
    v - axis * v.dot(axis)
}

use crate::line_tilt;

/// **The arm the ladder levers a pair's angular data at** over
/// `reach` ([`at_consumed_extent`]'s third part): the reach from the
/// pivot each kind's position datum is read at.
pub fn consumed_arm<T: geom_core::Real>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    reach: crate::ExtentBall<T>,
) -> geom_core::Lever<T> {
    at_consumed_extent(c1, c2, reach).2
}

/// **The pair as the ladder reads it when its verdict is
/// consumed over `reach`**: each description anchored where its
/// position datum is read nearest the extent's centre, and the lever
/// arm for its angular data, the extent's farthest reach from that
/// pivot ([`crate::ExtentBall`]'s module docs). Each datum is
/// decided on its own: a definite one says the carriers differ, and the
/// face-pair door then reads the data as one sum
/// ([`coincident_over_extent`]).
///
/// - plane — the plane ladder reads the extent itself (offsets at its
///   centre, the arm its radius) and the pair passes through;
/// - cylinder — the axis offset is read at the second description's
///   axis point, re-anchored along its axis at the foot of the
///   extent's centre ([`crate::anchored_at`], the one re-anchoring a
///   face's measure takes too);
/// - torus — the pair's coincidence reads no extent
///   ([`crate::tori_coincide`]), and the pair passes through;
/// - cone — the angular data are levered at the extent's reach from
///   either apex ([`crate::ExtentBall::lever_from_either`]), so the arm
///   holds whichever cone is turned about its own.
///
/// Sphere pairs and mixed kinds carry no angular datum; they pass
/// through with the arm read from the extent's centre.
fn at_consumed_extent<T: geom_core::Real>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    reach: crate::ExtentBall<T>,
) -> (CarrierDesc<T>, CarrierDesc<T>, geom_core::Lever<T>) {
    let centre = reach.center();
    let (c1, c2, pivot) = match (*c1, *c2) {
        (
            c1,
            CarrierDesc::Cylinder {
                origin,
                axis,
                radius,
                outward,
            },
        ) if matches!(c1, CarrierDesc::Cylinder { .. }) => {
            let foot = crate::anchored_at(origin, crate::Forgets::Axis(axis), centre);
            (
                c1,
                CarrierDesc::Cylinder {
                    origin: foot,
                    axis,
                    radius,
                    outward,
                },
                foot,
            )
        }
        (CarrierDesc::Cone { apex: p1, .. }, CarrierDesc::Cone { apex: p2, .. }) => {
            return (*c1, *c2, reach.lever_from_either(p1, p2));
        }
        (c1, c2) => (c1, c2, centre),
    };
    (c1, c2, reach.lever_from(pivot))
}

/// **A coincidence read as one displacement over the pair's extent.**
/// Every datum decided zero says "one carrier"; the face-pair door reads
/// the data's SUM, the displacement's upper bound at every point of the
/// extent's ball, so the coincidence stands only where that sum decides
/// zero too, whatever K. Where it decides zero, the coincidence's margin
/// is `data`, the data's `Zero` as the identity ladder keeps it (the
/// first datum's reading), standing for the sum's Zero too
/// ([`MarginDiag::jointly`]). Where it decides past the band beside the
/// data, the two straddle it under the kind's straddle row
/// ([`geom_core::ladder::data_beneath_sum`]); the data bound the
/// carriers' separation from below, not the displacement over the
/// extent, so the straddle says only that neither answers for it. Where
/// it decides nothing, the refusal carries its reading.
///
/// Per kind (`c` the ball's centre, `R` its radius, `t` the tilt as
/// [`line_tilt`]'s chord, which bounds how far a unit offset turns):
///
/// - plane — the pair's offset ([`crate::plane_eq::PairReading`]) plus
///   `‖n̂₁ × n̂₂‖·R` ([`reading`]);
/// - sphere — the centre separation plus the radius difference;
/// - cylinder — the axis offset at `p` (the foot of `c` on the second
///   axis) plus `t` times the reach from `p` or from its foot on the
///   first axis, whichever is farther (so it holds from either axis),
///   plus the radius difference;
/// - cone — the apexes' separation plus `t` and the sine of the
///   half-angles' difference, times the reach from either apex,
///   whichever is farther: `t` turns a point at distance `s` from one
///   apex to one at that distance from the other, in a meridian of the
///   other cone, and its foot on that meridian's generator is `s` times
///   the sine away;
/// - torus — the pair's coincidence already stands on its own bound
///   ([`crate::tori_coincide`]), and reads nothing more here.
fn coincident_over_extent<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    extent: &ConsumedExtent<T>,
    over_faces: Option<T>,
    data: MarginDiag,
    band: Band,
) -> Result<MarginDiag, Indeterminate> {
    // Two tori's coincidence already stands on this bound.
    let Some(((row, straddle), over_ball)) = reading(c1, c2, extent.reach) else {
        return Ok(data);
    };
    let upper = over_faces.unwrap_or(over_ball);
    match decide_reported(row, Margin::of(upper), band) {
        Ok(Decided {
            sign: Sign::Zero,
            margin,
            ..
        }) => Ok(data.jointly(margin)),
        upper => Err(geom_core::ladder::data_beneath_sum(
            straddle,
            data,
            upper.map_err(Escalation::erased),
            band,
        )),
    }
}

/// [`reading`]'s rows: each kind's predicate and its straddle row.
const PLANE_REACH: (CarrierEqRead, CarrierEqRead) =
    (CarrierEqRead::PlaneReach, CarrierEqRead::PlaneReachStraddle);
const SPHERE_REACH: (CarrierEqRead, CarrierEqRead) = (
    CarrierEqRead::SphereReach,
    CarrierEqRead::SphereReachStraddle,
);
const CYL_REACH: (CarrierEqRead, CarrierEqRead) =
    (CarrierEqRead::CylReach, CarrierEqRead::CylReachStraddle);
const CONE_REACH: (CarrierEqRead, CarrierEqRead) =
    (CarrierEqRead::ConeReach, CarrierEqRead::ConeReachStraddle);

/// The displacement's upper bound between a same-kind, non-torus pair
/// over `reach`, with its predicate's name and its straddle row's
/// ([`coincident_over_extent`]); `None` for a kind mismatch or two
/// tori.
///
/// The bound is of the distance from a point of either carrier in the
/// ball to the other carrier, and is the same with the two exchanged.
/// At `f64` it is that bound to rounding; at `Interval` its upper end
/// is a certified bound for every pose the descriptions admit. At a
/// symbolic scalar the plane arm is zero as an expression where the
/// pair's offset and the normals' cross product are; the cylinder and
/// cone arms read the axes' chord under the nearer sign
/// ([`line_tilt`]), which is zero as an expression only where both axes
/// carry one sign spelling.
///
/// The plane arm, in [`crate::plane_eq::PairReading`]'s terms: a point `x` of the second plane in the ball stands
/// `|n₁·(x − p₂) + e₁₂|` off the first, and `x − p₂` lies in the second
/// plane no longer than `R`, so that is at most `‖n₁ × n₂‖·R + |e₁₂|`;
/// a point of the first stands off the second by at most
/// `‖n₁ × n₂‖·R + |e₂₁|`. The offset is the larger of the two, so the
/// one sum bounds both.
fn reading<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    reach: crate::ExtentBall<T>,
) -> Option<((CarrierEqRead, CarrierEqRead), T)> {
    Some(match (*c1, *c2) {
        (
            CarrierDesc::Plane(PlaneDesc {
                origin: o1,
                normal: n1,
            }),
            CarrierDesc::Plane(PlaneDesc {
                origin: o2,
                normal: n2,
            }),
        ) => {
            let (p1, p2) = (
                PlaneDesc {
                    origin: o1,
                    normal: n1,
                },
                PlaneDesc {
                    origin: o2,
                    normal: n2,
                },
            );
            (PLANE_REACH, plane_pair_bound(&p1, &p2, reach))
        }
        (
            CarrierDesc::Sphere {
                center: p1,
                radius: r1,
                ..
            },
            CarrierDesc::Sphere {
                center: p2,
                radius: r2,
                ..
            },
        ) => (SPHERE_REACH, (r1 - r2).abs() + (p1 - p2).norm()),
        (
            CarrierDesc::Cylinder {
                origin: o1,
                axis: a1,
                radius: r1,
                ..
            },
            CarrierDesc::Cylinder {
                origin: o2,
                axis: a2,
                radius: r2,
                ..
            },
        ) => {
            let pivot = reach.foot_on(geom::Line {
                origin: o2,
                dir: a2,
            });
            // The datum's offset and radius ([`cylinder_offset`],
            // [`cylinder_radius`]); the tilt is the chord [`line_tilt`] at
            // the reach from the offset's two ends, `pivot` and its foot on
            // the first axis, not the datum's sine.
            let apart = cylinder_offset(o1, a1.get(), pivot).value();
            let first = geom::Line {
                origin: o1,
                dir: a1,
            };
            let arm = reach.lever_from_either(pivot, first.foot(pivot));
            let core = apart + Margin::levered(line_tilt(a1.get(), a2.get()), arm).value();
            (CYL_REACH, cylinder_radius(r1, r2).value().abs() + core)
        }
        (
            CarrierDesc::Cone {
                apex: p1,
                axis: a1,
                slope: t1,
                ..
            },
            CarrierDesc::Cone {
                apex: p2,
                axis: a2,
                slope: t2,
                ..
            },
        ) => {
            let apart = (p1 - p2).norm();
            let arm = reach.lever_from_either(p1, p2);
            let core = apart
                + Margin::levered(line_tilt(a1.get(), a2.get()) + t1.sine_from(t2).abs(), arm)
                    .value();
            (CONE_REACH, core)
        }
        _ => return None,
    })
}

/// **The displacement's upper bound between two descriptions of one
/// kind over `reach`**: the distance from any point of either carrier in
/// the ball to the other carrier is at most this. The plane, sphere,
/// cylinder and cone arms are [`reading`]'s (derived there); two tori
/// take their displacement's bound ([`crate::TorusDisplacement`]'s
/// `upper`), which holds at every point of both tori whatever the ball,
/// their axes tilted or not. `None` for two kinds.
///
/// **Two cones are bounded only where their axes stand within a right
/// angle** (`CarrierEqRead::ConeAxesAcute`, decided at the rounding band on the
/// axes' cosine). [`reading`]'s cone arm turns the axes by their LINE
/// tilt, the nearer of `|a₁ − a₂|` and `|a₁ + a₂|`, which bounds the
/// move of a double cone; a face lies on one nappe, and the nappe its
/// description names turns by the directed chord `|a₁ − a₂|`. Within a
/// right angle the two chords are one; past it, or undecided, the pair
/// has no bound here (`None`), so two cones whose axes point apart
/// (opposite nappes, whose bound would read zero) are never held one.
///
/// A sound bound at an enclosure scalar (its upper end), and the bound
/// to rounding at `f64`, as [`reading`]'s. A reader holding two
/// descriptions of one surface over a face's region decides it at its
/// own band, under its own name: topo's class reading
/// (`one_record::worst_cell`, ledger row F51 in
/// `docs/predicate-dimension-audit.md`).
pub fn displacement_over<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    reach: crate::ExtentBall<T>,
) -> Option<T> {
    match (*c1, *c2) {
        (
            CarrierDesc::Torus {
                center: p1,
                axis: a1,
                ring: r1,
                ..
            },
            CarrierDesc::Torus {
                center: p2,
                axis: a2,
                ring: r2,
                ..
            },
        ) => Some(crate::TorusDisplacement::of(torus((p1, a1, r1)), torus((p2, a2, r2))).upper),
        (CarrierDesc::Cone { axis: a1, .. }, CarrierDesc::Cone { axis: a2, .. }) => {
            let acute = decide_reported(
                CarrierEqRead::ConeAxesAcute,
                Margin::of(a1.get().dot(a2.get())),
                Band::rounding(),
            );
            acute
                .is_ok_and(|d| d.sign == Sign::Positive)
                .then(|| reading(c1, c2, reach).map(|(_, upper)| upper))
                .flatten()
        }
        _ => reading(c1, c2, reach).map(|(_, upper)| upper),
    }
}

/// **The displacement's upper bound over `reach`, as read** by its
/// kind's row ([`reading`]): the bound a verdict that the carriers differ
/// holds beside the datum that decided it. Read, not decided: past the
/// band, in it or Zero, its margin is what it read.
pub(crate) fn upper_read<T: Decide>(
    c1: &CarrierDesc<T>,
    c2: &CarrierDesc<T>,
    reach: crate::ExtentBall<T>,
    band: Band,
) -> MarginDiag {
    let Some((_, upper)) = reading(c1, c2, reach) else {
        unreachable!("a pair of one kind the data rungs read has a displacement bound")
    };
    let name = match c1 {
        CarrierDesc::Plane(_) => CarrierEqRead::PlaneReach,
        CarrierDesc::Sphere { .. } => CarrierEqRead::SphereReach,
        CarrierDesc::Cylinder { .. } => CarrierEqRead::CylReach,
        CarrierDesc::Cone { .. } => CarrierEqRead::ConeReach,
    };
    geom_core::k_stats::quote(name, Margin::of(upper), band, "F110")
}

/// [`reading`]'s plane arm: the pair's offset plus the normals' sine
/// levered at the ball's radius.
pub(crate) fn plane_pair_bound<T: Decide>(
    p1: &PlaneDesc<T>,
    p2: &PlaneDesc<T>,
    reach: crate::ExtentBall<T>,
) -> T {
    let pair = crate::plane_eq::PairReading::of(p1, p2, reach);
    pair.offset + Margin::levered(pair.cross.norm(), reach.lever()).value()
}

/// The curved arms' rungs: the kind's margin list read as an identity
/// ladder ([`geom_core::ladder::read_identity`]). A datum decided apart
/// means `Distinct`, every datum decided Zero is one carrier, and
/// otherwise the ladder's undecided datum is the typed `Undecided`
/// refusal.
fn data_rungs<T: Decide>(
    margins: &[Datum<T>],
    aligned: bool,
    upper: impl FnOnce() -> MarginDiag,
    band: Band,
) -> Result<CarrierVerdict, CarrierEqError> {
    let same = if aligned {
        CarrierRelation::SameOriented
    } else {
        CarrierRelation::SameOpposite
    };
    match geom_core::ladder::read_identity(margins.iter().copied(), band) {
        IdentityLadder::Apart { decided, .. } => Ok(CarrierVerdict::Differs {
            by: decided,
            upper: upper(),
        }),
        IdentityLadder::Zero(Some(margin)) => Ok(CarrierVerdict::Holds {
            relation: same,
            margin,
        }),
        IdentityLadder::Zero(None) => {
            unreachable!("every curved kind's ladder reads at least one datum")
        }
        IdentityLadder::Undecided(diag) => Err(CarrierEqError::Undecided {
            coincidence: CoincidenceMeasure::not_zero(diag.erased()),
            // The alignment this traversal was run under.
            relation: same,
        }),
    }
}

/// **The carrier ladder's test fixtures**, one spelling of each for
/// this crate's rows and `topo`'s (through `test-support`): each kind's
/// description from plain arrays, and the orientation rung's zero-band
/// poses. The band is each row's own: minting the witness is a test's
/// act, never library code's (`scripts/gates/witness-not-ambient.sh`).
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub mod fixtures {
    use super::{CarrierDesc, ConsumedExtent};
    use crate::plane_eq::PlaneDesc;
    use geom_core::{Band, Point3, Vec3};

    /// A plane through `o` with outward normal `n`.
    #[must_use]
    pub fn plane(o: [f64; 3], n: [f64; 3]) -> PlaneDesc<f64> {
        PlaneDesc {
            origin: Point3::from_array(o),
            normal: Vec3::from_array(n),
        }
    }

    /// A sphere about `c` of radius `r`.
    #[must_use]
    pub fn sphere(c: [f64; 3], r: f64, outward: bool) -> CarrierDesc<f64> {
        CarrierDesc::Sphere {
            center: Point3::from_array(c),
            radius: r,
            outward,
        }
    }

    /// A cylinder through `o` along `a` of radius `r`.
    #[must_use]
    pub fn cyl(o: [f64; 3], a: [f64; 3], r: f64, outward: bool) -> CarrierDesc<f64> {
        CarrierDesc::Cylinder {
            origin: Point3::from_array(o),
            axis: geom_core::UnitVec3::along(Vec3::from_array(a)),
            radius: r,
            outward,
        }
    }

    /// A torus about `c` on axis `a`.
    #[must_use]
    pub fn torus(
        c: [f64; 3],
        a: [f64; 3],
        major: f64,
        minor: f64,
        outward: bool,
        tol: geom_core::Tol,
    ) -> CarrierDesc<f64> {
        CarrierDesc::Torus {
            center: Point3::from_array(c),
            axis: geom_core::UnitVec3::along(Vec3::from_array(a)),
            ring: geom::RingTorus::fixture(major, minor, tol),
            outward,
        }
    }

    /// A cone from `apex` along `a`.
    #[must_use]
    pub fn cone(apex: [f64; 3], a: [f64; 3], half_angle: f64, outward: bool) -> CarrierDesc<f64> {
        CarrierDesc::Cone {
            apex: Point3::from_array(apex),
            axis: geom_core::UnitVec3::along(Vec3::from_array(a)),
            slope: geom::ConeSlope::fixture_half_angle(half_angle),
            outward,
        }
    }

    /// One pose of [`orientation_in_zero_band`].
    pub struct OrientationPose {
        /// The pose, as a row's message names it.
        pub what: String,
        /// The plane `z = 0`, facing up.
        pub up: PlaneDesc<f64>,
        /// `up` itself, or its flip.
        pub other: PlaneDesc<f64>,
        /// A ball about the origin whose arm lies inside the zero band.
        pub extent: ConsumedExtent<f64>,
        /// The orientation's margin there: the normals' cosine times
        /// the arm.
        pub cos_arm: f64,
    }

    /// **The orientation rung's zero-band poses**: the plane `z = 0`
    /// facing up against its flip and against itself, each over an arm
    /// inside the zero band. Parallelism reads zero at that arm, and
    /// the orientation's margin `cos · arm` lies within the zero band
    /// too, so the rung refuses.
    #[must_use]
    pub fn orientation_in_zero_band(band: Band) -> Vec<OrientationPose> {
        let up = plane([0.0; 3], [0.0, 0.0, 1.0]);
        let down = plane([0.0; 3], [0.0, 0.0, -1.0]);
        [0.1, 0.5, 1.0]
            .into_iter()
            .flat_map(|frac| {
                let arm = frac * band.zero();
                [(down, -1.0), (up, 1.0)].map(|(other, cos)| OrientationPose {
                    what: format!("arm {arm:e}, cos {cos}"),
                    up,
                    other,
                    extent: ConsumedExtent::arm(arm),
                    cos_arm: cos * arm,
                })
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::fixtures::{cone, cyl, sphere, torus};
    use super::*;
    use geom_core::Tol;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **Two cone descriptions are one carrier when they describe one
    /// double cone**: its axis reversed is the same carrier, since a
    /// face's chart may put it on either nappe. An axis tilted so the
    /// generators part by a thousand bands across the extent is another
    /// carrier, and a half-angle off by a few bands is in band.
    /// **The inventory's refusals name the inventory**: the literal the
    /// refusals `concat!` is [`INVENTORY`] in its order, and each kind
    /// in it has a description.
    #[test]
    fn two_cones_are_bounded_over_a_region_only_within_a_right_angle() {
        // A point of the up cone (half-angle 0.5 about +z, apex at the
        // origin), one unit up its axis: it stands about one unit off the
        // down cone, whose nappe is the other one.
        let up = cone([0.0; 3], [0.0, 0.0, 1.0], 0.5, true);
        let p = Point3::new(0.5_f64.tan(), 0.0, 1.0);
        let ball = crate::ExtentBall::fixture(p, 0.25);
        for (what, axis) in [
            ("opposite nappes", [0.0, 0.0, -1.0]),
            ("axes past a right angle", [0.3, 0.0, -1.0]),
            ("axes at a right angle", [1.0, 0.0, 0.0]),
        ] {
            let other = cone([0.0; 3], axis, 0.5, true);
            assert_eq!(
                displacement_over(&up, &other, ball),
                None,
                "{what}: a line's tilt is no bound on a cone's"
            );
        }
        let near = cone([0.0; 3], [1e-3, 0.0, 1.0], 0.5, true);
        let bound = displacement_over(&up, &near, ball).expect("acute axes are bounded");
        assert!(bound > 0.0 && bound < 1e-2, "{bound}");
        assert_eq!(displacement_over(&up, &up, ball), Some(0.0));
    }

    #[test]
    fn the_inventory_named_is_the_inventory() {
        let names: Vec<&str> = INVENTORY.iter().map(|k| k.name()).collect();
        assert_eq!(inventory_named!(), names.join(", "));
        // The complement is the definition the inventory answers to: the
        // ladder describes every kind with a closed-form carrier, and the
        // kinds without one are the spline and the fitted surface, which
        // `geom` holds as a net rather than as data a rung can compare
        // (`geom::Surface::nurbs`), and the spindle sheet, the spheroid
        // and the elliptic cylinder, whose rungs are not written yet (`face_carrier_desc`
        // answers them `None`). A new
        // analytic kind turns this red until the ladder carries it or
        // is named here.
        for kind in geom::SurfaceKind::ALL {
            assert_eq!(
                in_inventory(kind),
                !matches!(
                    kind,
                    geom::SurfaceKind::Nurbs
                        | geom::SurfaceKind::Approx
                        | geom::SurfaceKind::Spindle
                        | geom::SurfaceKind::Spheroid
                        | geom::SurfaceKind::EllipticCylinder
                ),
                "{kind:?}: the ladder describes every analytic kind"
            );
        }
    }

    #[test]
    fn a_cone_is_one_carrier_under_its_reversed_axis() {
        let b = band();
        let arm = 2.0;
        let one = cone([0.0, 1.0, 0.0], [0.0, 1.0, 0.0], 0.5, true);
        let read = |other: &CarrierDesc<f64>| {
            pair_door_reading(&one, other, &ConsumedExtent::arm(arm), b)
                .map(PairDoorReading::verdict)
        };
        for (what, other) in [
            ("itself", one),
            (
                "reversed",
                cone([0.0, 1.0, 0.0], [0.0, -1.0, 0.0], 0.5, true),
            ),
        ] {
            assert!(
                matches!(
                    read(&other),
                    Ok(CarrierVerdict::Holds {
                        relation: CarrierRelation::SameOriented,
                        ..
                    })
                ),
                "{what}: one carrier, {:?}",
                read(&other)
            );
        }
        let tilt = 1000.0 * b.escalate() / arm;
        let tilted = cone(
            [0.0, 1.0, 0.0],
            Vec3::new(tilt, 1.0, 0.0).normalize().to_array(),
            0.5,
            true,
        );
        assert!(
            matches!(
                read(&tilted),
                Ok(CarrierVerdict::Differs {
                    by: Decided {
                        sign: Sign::Positive,
                        ..
                    },
                    ..
                })
            ),
            "tilted, on the tilt's reading: {:?}",
            read(&tilted)
        );
        let wider = cone(
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            0.5 + 3.0 * b.zero() / arm,
            true,
        );
        assert!(
            matches!(read(&wider), Err(CarrierEqError::Undecided { .. })),
            "a half-angle off by a few bands: {:?}",
            read(&wider)
        );
    }

    /// **The summed bound reads at the face-pair door only.** Two
    /// spheres whose centres stand `0.6·ε` apart and whose radii differ
    /// by `0.6·ε`: each datum decides zero, their sum (`1.2·ε`) does not.
    /// The ladder as the corner sites read it calls the pair one carrier
    /// (every margin decided at zero); the face-pair door, which glues
    /// only where the displacement over the extent decides zero, refuses
    /// it with the sum's in-band reading instead.
    #[test]
    fn the_summed_bound_reads_at_the_pair_door_and_not_at_the_corners() {
        let e = band().zero();
        let a = sphere([0.0, 0.0, 0.0], 2.0, true);
        let b = sphere([0.6 * e, 0.0, 0.0], 2.0 + 0.6 * e, true);
        match carrier_eq_reading(&a, &b, &ConsumedExtent::arm(1.0), band()) {
            Ok(CarrierVerdict::Holds {
                relation: CarrierRelation::SameOriented,
                margin,
            }) => {
                assert!(
                    !margin.is_invalid(),
                    "the first datum's decided margin rides"
                );
            }
            other => panic!("the corner sites' ladder: {other:?}"),
        }
        match pair_door_reading(&a, &b, &ConsumedExtent::arm(1.0), band()) {
            Err(CarrierEqError::Undecided {
                coincidence: CoincidenceMeasure::Undecided(diag),
                ..
            }) => {
                assert!(
                    !diag.margin.is_invalid() && diag.predicate == SPHERE_REACH.0.erased(),
                    "the sum in band: {diag:?}"
                );
            }
            other => panic!("the pair door: {other:?}"),
        }
    }

    /// **Two planes decide on the faces' own region where the door holds
    /// it.** Planes `0.6·ε` apart at the ball's centre and tilted `0.6·ε`
    /// across its radius: each datum decides zero, the ball's sum
    /// (`1.2·ε`) does not. A face whose corners lie where the gap is at
    /// most `0.36·ε` (one side read as a segment's cover) glues the pair;
    /// with no faces the door reads the ball's sum, in band. A sphere pair
    /// reads the ball whatever faces it is handed. Mutants: the faces'
    /// reading ignored refuses the first; the faces asked about a curved
    /// pair glue the last.
    #[test]
    fn two_planes_decide_on_the_faces_region_and_on_the_ball_without_it() {
        use crate::plane_gap::{FacesReach, RegionPiece};
        let e = band().zero();
        let t = 0.6 * e;
        let a = CarrierDesc::Plane(fixtures::plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
        let b = CarrierDesc::Plane(fixtures::plane(
            [0.0, 0.0, 0.6 * e],
            [t.sin(), 0.0, t.cos()],
        ));
        let extent = ConsumedExtent::arm(1.0);
        let corner = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let mut faces = FacesReach::none();
        faces.seat(
            None,
            vec![
                RegionPiece::point(corner(0.4, -0.3)),
                RegionPiece::point(corner(0.9, 0.3)),
                RegionPiece::cover(
                    geom::cover::Cover::segment(corner(0.4, 0.3), corner(0.9, -0.3)).unwrap(),
                ),
            ],
        );
        match pair_door_reading_over(&a, &b, &extent, || faces.clone(), band()) {
            Ok(PairDoorReading::Verdict(CarrierVerdict::Holds {
                relation: CarrierRelation::SameOriented,
                ..
            })) => {}
            other => panic!("read over the faces: {other:?}"),
        }
        match pair_door_reading(&a, &b, &extent, band()) {
            Err(CarrierEqError::Undecided {
                coincidence: CoincidenceMeasure::Undecided(diag),
                ..
            }) => assert_eq!(diag.predicate, PLANE_REACH.0.erased(), "{diag:?}"),
            other => panic!("read over the ball: {other:?}"),
        }
        let s1 = sphere([0.0, 0.0, 0.0], 2.0, true);
        let s2 = sphere([0.6 * e, 0.0, 0.0], 2.0 + 0.6 * e, true);
        assert_eq!(
            pair_door_reading_over(&s1, &s2, &extent, || faces.clone(), band()),
            pair_door_reading(&s1, &s2, &extent, band()),
            "a sphere pair reads the ball"
        );
    }

    /// **A coincidence at the face-pair door stands for every Zero it
    /// rests on**: the data's and the reach's. In a deferring session each
    /// Zero is left on the list; two copies of one sphere read one carrier
    /// on the centre's and the radius's Zeros at the corner, and on the
    /// reach's too at the face-pair door, so the door's margin names three
    /// forms where the corner's names two. Mutant: the door's margin the
    /// data's alone names two, the reach's alone one.
    #[test]
    fn a_coincidence_at_the_pair_door_stands_for_the_data_and_the_reach() {
        use geom_core::sym::deferred::{render, with_deferred_session};
        use geom_core::{Real, Sym, SymBudget, SymRetry, SymRules};
        type S = Sym<f64>;
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 64,
        };
        let (forms, _) =
            with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), || {
                let k = |v: f64| S::from_f64(v);
                let ball = CarrierDesc::Sphere {
                    center: Point3::new(k(1.0), k(2.0), k(3.0)),
                    radius: k(2.0),
                    outward: true,
                };
                let extent = ConsumedExtent::arm(k(1.0));
                let margin = |read: Result<CarrierVerdict, CarrierEqError>| {
                    read.unwrap().one().expect("one carrier").1
                };
                let at_corner = margin(carrier_eq_reading(&ball, &ball, &extent, band()));
                let at_door = margin(
                    pair_door_reading(&ball, &ball, &extent, band()).map(PairDoorReading::verdict),
                );
                (render(at_corner).len(), render(at_door).len())
            });
        assert_eq!(forms, (2, 3), "the corner's Zeros, and the door's");
    }

    /// **A curved datum that is not finite is unreadable, and is
    /// reported ahead of a datum in band.** Two spheres whose centres
    /// stand apart inside the ambiguity band, the second's radius NaN
    /// or `+∞`: the radius decides no sign, so the pair is neither
    /// apart nor in band, and the refusal names the radius.
    #[test]
    fn an_unreadable_curved_datum_is_reported_ahead_of_one_in_band() {
        let b = band();
        let apart = (b.zero() + b.escalate()) / 2.0;
        let a = sphere([0.0, 0.0, 0.0], 2.0, true);
        for radius in [f64::NAN, f64::INFINITY] {
            let poisoned = sphere([apart, 0.0, 0.0], radius, true);
            match carrier_eq(&a, &poisoned, &ConsumedExtent::arm(1.0), b) {
                Err(CarrierEqError::Undecided {
                    coincidence: CoincidenceMeasure::Poisoned(diag),
                    ..
                }) => {
                    assert!(diag.margin.is_invalid(), "{radius}: {diag:?}");
                    assert_eq!(
                        diag.predicate,
                        CarrierEqRead::SphereRadius.erased(),
                        "{radius}"
                    );
                }
                other => panic!("a radius of {radius} is unreadable: {other:?}"),
            }
        }
    }

    /// **An infinite coincidence datum is a limit, recorded as an
    /// escalation and never as a verdict**: the ladder's one non-finite
    /// rule ([`geom_core::ladder::decided`]), read here too.
    #[test]
    fn an_infinite_datum_is_unreadable_and_recorded_as_an_escalation() {
        for poison in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            let bracket = geom_core::k_stats::Bracket::open();
            let got = CoincidenceMeasure::decide(
                geom_core::test_support::StandIn::Reading,
                Margin::of(poison),
                band(),
            );
            let recorded = bracket.finish();
            let Err(CoincidenceMeasure::Poisoned(diag)) = got else {
                panic!("{poison}: unreadable: {got:?}")
            };
            assert!(diag.margin.is_invalid(), "{poison}: {diag:?}");
            assert!(
                recorded.verdicts.is_empty(),
                "{poison}: no verdict recorded"
            );
            assert_eq!(recorded.escalations.len(), 1, "{poison}: one escalation");
        }
    }

    /// The peg-in-bore row: value-equal radii, opposed material
    /// sides. A margin decided Zero is the `Rest` verdict.
    #[test]
    fn sphere_value_equal_is_one_carrier() {
        let a = sphere([0.0, 0.0, 0.0], 2.0, true);
        let b = sphere([0.0, 0.0, 0.0], 2.0, false);
        assert_eq!(
            carrier_eq(&a, &b, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::SameOpposite
        );
    }

    /// Aligned coincidence is reported honestly as `SameOriented` —
    /// the carrier ladder's job is the carrier; refusing containment
    /// is the contact door's job (module docs, C1 lemma).
    #[test]
    fn sphere_aligned_is_same_oriented_not_a_carrier_error() {
        let a = sphere([1.0, 0.0, 0.0], 2.0, true);
        let b = sphere([1.0, 0.0, 0.0], 2.0, true);
        assert_eq!(
            carrier_eq(&a, &b, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::SameOriented
        );
    }

    /// ε-row on the sphere's radius: in band it is undecided, typed
    /// (in-band is never a silent pass); a definite difference is two
    /// carriers.
    #[test]
    fn sphere_radius_epsilon_row() {
        let b = band();
        let a = sphere([0.0, 0.0, 0.0], 2.0, true);
        let in_band = sphere(
            [0.0, 0.0, 0.0],
            2.0 + (b.zero() + b.escalate()) * 0.5,
            false,
        );
        assert!(
            matches!(
                carrier_eq(&a, &in_band, &ConsumedExtent::arm(1.0), band()),
                Err(CarrierEqError::Undecided { .. })
            ),
            "in band: undecided"
        );
        let definite = sphere([0.0, 0.0, 0.0], 2.001, false);
        assert_eq!(
            carrier_eq(&a, &definite, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::Distinct,
            "definite: two carriers"
        );
    }

    /// A cylinder's axis is a LINE: reversing the stored direction is
    /// the same carrier, and the material side comes from `outward`
    /// alone.
    #[test]
    fn cylinder_axis_direction_sign_is_not_material() {
        let a = cyl([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0, true);
        let b = cyl([0.0, 0.0, 5.0], [0.0, 0.0, -1.0], 3.0, false);
        assert_eq!(
            carrier_eq(&a, &b, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::SameOpposite
        );
    }

    /// A parallel-but-offset axis is a definitely different cylinder.
    #[test]
    fn cylinder_offset_axis_is_distinct() {
        let a = cyl([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0, true);
        let b = cyl([0.5, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0, false);
        assert_eq!(
            carrier_eq(&a, &b, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::Distinct
        );
    }

    /// ε-row on the cylinder's own margins — the row the sphere already
    /// had, owed to every new margin. The radius datum carries it: in
    /// band the pair is undecided; definite, it is two carriers.
    #[test]
    fn cylinder_radius_epsilon_row() {
        // Derived from the RUN's band, never a literal: the same
        // number is a gap at one ε and nothing at another, and a row
        // that only means what it says at one ε is not an ε row.
        let b = band();
        let a = cyl([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0, true);
        let in_band = cyl(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            3.0 + (b.zero() + b.escalate()) * 0.5,
            false,
        );
        assert!(
            matches!(
                carrier_eq(&a, &in_band, &ConsumedExtent::arm(1.0), band()),
                Err(CarrierEqError::Undecided { .. })
            ),
            "in band: undecided"
        );
        let definite = cyl(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            3.0 + b.escalate() * 1000.0,
            false,
        );
        assert_eq!(
            carrier_eq(&a, &definite, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::Distinct,
            "definite: two carriers"
        );
    }

    /// The cylinder's ANGULAR margin is metered at its named lever
    /// arm, which is the arm the caller passes: a tilt that is
    /// indecisive over a 1 m consumption extent is definite over a
    /// 1000 km one. Same geometry, two arms, two honest answers.
    #[test]
    fn cylinder_axis_tilt_is_decided_at_the_lever_arm() {
        let b = band();
        let a = cyl([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0, true);
        // A tilt whose displacement is sub-band over 1 m and decisive
        // over 1000 km — stated in band units so the row survives
        // every ε the matrix runs.
        let tilt = b.zero() * 0.1;
        let tilted = cyl([0.0, 0.0, 0.0], [tilt, 0.0, 1.0], 3.0, false);
        assert_eq!(
            carrier_eq(&a, &tilted, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::SameOpposite,
            "at a 1 m arm the tilt is below the band: one carrier"
        );
        assert_eq!(
            carrier_eq(&a, &tilted, &ConsumedExtent::arm(1e6), band()).unwrap(),
            CarrierRelation::Distinct,
            "at a 1000 km arm the tilt is definite: two carriers"
        );
    }

    /// The unit ball about `center`, read off a sphere's cover.
    fn unit_ball(center: [f64; 3]) -> crate::ExtentBall<f64> {
        let frame = geom::Frame::new(
            Point3::new(center[0], center[1], center[2]),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        crate::ExtentBall::of_cover(&geom::cover::Cover::sphere(&frame, 1.0).unwrap())
    }

    /// **Two cones' angular data are levered at the extent's reach from
    /// the farther apex.** Apexes at `(3, 0, 0)` and `(0, 5, 0)` and the
    /// unit ball about the origin: the reach is 4 from the first and 6
    /// from the second, so the arm is 6 in either order, and the
    /// displacement bound is the apexes' separation plus the sine
    /// of the half-angles' difference over it. Red against the first apex's
    /// reach alone (4) and against that reach widened by the separation (`4 +
    /// √34`).
    #[test]
    fn two_cones_are_levered_from_the_farther_apex() {
        let ball = unit_ball([0.0, 0.0, 0.0]);
        let axis = [0.0, 0.0, 1.0];
        let (one, other) = (
            cone([3.0, 0.0, 0.0], axis, 0.5, true),
            cone([0.0, 5.0, 0.0], axis, 0.51, true),
        );
        for (a, b) in [(&one, &other), (&other, &one)] {
            let arm = consumed_arm(a, b, ball).length();
            assert!((arm - 6.0).abs() < 1e-9, "{arm}");
            let (_, upper) = reading(a, b, ball).expect("two cones");
            let want = 34.0_f64.sqrt() + 0.01_f64.sin() * 6.0;
            assert!((upper - want).abs() < 1e-9, "{upper} against {want}");
        }
    }

    /// **Two cylinders' tilt is levered at the extent's reach from the
    /// farther end of their offset.** The second axis is `z`; the unit
    /// ball about `(0, −2, 0)` puts the pivot at the origin, 3 from the
    /// ball's far side. The first axis passes through `(1, 0, 0)`, the
    /// pivot's foot on it, `√5 + 1` from the ball's far side: the arm.
    /// Red against the pivot's reach alone (3) and against it widened by
    /// the offset (4).
    #[test]
    fn two_cylinders_tilt_is_levered_from_the_offsets_farther_end() {
        let ball = unit_ball([0.0, -2.0, 0.0]);
        let first = cyl(
            [1.0, 0.0, 0.0],
            [0.0, 0.1_f64.sin(), 0.1_f64.cos()],
            2.0,
            true,
        );
        let second = cyl([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 2.0, true);
        let (CarrierDesc::Cylinder { axis: a1, .. }, CarrierDesc::Cylinder { axis: a2, .. }) =
            (first, second)
        else {
            unreachable!("two cylinders")
        };
        let (_, upper) = reading(&first, &second, ball).expect("two cylinders");
        let want = 1.0 + line_tilt(a1.get(), a2.get()) * (5.0_f64.sqrt() + 1.0);
        assert!((upper - want).abs() < 1e-9, "{upper} against {want}");
    }

    /// The toroidal peg-in-bore row: one carrier, opposed material
    /// sides — the `Rest` verdict its margins decide, the torus arm's
    /// version of the sphere and cylinder rows above.
    #[test]
    fn torus_value_equal_is_one_carrier() {
        let a = torus(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06,
            true,
            geom_core::Tol::witness(),
        );
        let b = torus(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06,
            false,
            geom_core::Tol::witness(),
        );
        assert_eq!(
            carrier_eq(&a, &b, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::SameOpposite
        );
    }

    /// A torus's axis is a LINE: reversing the stored direction leaves
    /// the same point set, and the material side comes from `outward`
    /// alone.
    #[test]
    fn torus_axis_direction_sign_is_not_material() {
        let a = torus(
            [1.0, 2.0, 3.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06,
            true,
            geom_core::Tol::witness(),
        );
        let b = torus(
            [1.0, 2.0, 3.0],
            [0.0, 0.0, -1.0],
            5.0,
            0.06,
            false,
            geom_core::Tol::witness(),
        );
        assert_eq!(
            carrier_eq(&a, &b, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::SameOpposite
        );
    }

    /// **The centre is a POINT, not an axis anchor.** Sliding a torus
    /// ALONG its own axis moves the carrier — the datum a cylinder's
    /// perpendicular-projection offset would have thrown away, which
    /// is why the torus arm compares the whole centre separation.
    #[test]
    fn torus_slid_along_its_own_axis_is_a_different_carrier() {
        let a = torus(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06,
            true,
            geom_core::Tol::witness(),
        );
        let b = torus(
            [0.0, 0.0, 0.5],
            [0.0, 0.0, 1.0],
            5.0,
            0.06,
            false,
            geom_core::Tol::witness(),
        );
        assert_eq!(
            carrier_eq(&a, &b, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::Distinct
        );
    }

    /// The two radii are INDEPENDENT data, and each parts the carriers
    /// on its own: a bore of the right ring but the wrong tube is not
    /// the same carrier, and neither is the reverse.
    #[test]
    fn each_torus_radius_parts_the_carriers_on_its_own() {
        let a = torus(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06,
            true,
            geom_core::Tol::witness(),
        );
        for (b, which) in [
            (
                torus(
                    [0.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0],
                    5.5,
                    0.06,
                    false,
                    geom_core::Tol::witness(),
                ),
                "the major radius",
            ),
            (
                torus(
                    [0.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0],
                    5.0,
                    0.09,
                    false,
                    geom_core::Tol::witness(),
                ),
                "the minor radius",
            ),
        ] {
            assert_eq!(
                carrier_eq(&a, &b, &ConsumedExtent::arm(1.0), band()).unwrap(),
                CarrierRelation::Distinct,
                "{which}"
            );
        }
    }

    /// ε-row on the torus's own margins — owed to every new margin, and
    /// stated in BAND UNITS so it means the same thing at every ε the
    /// matrix runs. The minor radius carries it.
    #[test]
    fn torus_minor_radius_epsilon_row() {
        let b = band();
        let a = torus(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06,
            true,
            geom_core::Tol::witness(),
        );
        let in_band = torus(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06 + (b.zero() + b.escalate()) * 0.5,
            false,
            geom_core::Tol::witness(),
        );
        assert!(
            matches!(
                carrier_eq(&a, &in_band, &ConsumedExtent::arm(1.0), band()),
                Err(CarrierEqError::Undecided { .. })
            ),
            "in band: undecided"
        );
        let definite = torus(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06 + b.escalate() * 1000.0,
            false,
            geom_core::Tol::witness(),
        );
        assert_eq!(
            carrier_eq(&a, &definite, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::Distinct,
            "definite: two carriers"
        );
    }

    /// The torus's ANGULAR margin is levered at its own ring, whatever
    /// extent the caller names: a tilt about a diameter swings the far
    /// side of the ring by the tilt times `R`. A tilt of `0.3·Kε`, in
    /// band at a metre, stands `1.5·Kε` off at the 5 m ring: two
    /// carriers, read over a metre.
    #[test]
    fn torus_axis_tilt_is_levered_at_the_ring() {
        let b = band();
        let a = torus(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06,
            true,
            geom_core::Tol::witness(),
        );
        let tilt = b.escalate() * 0.3;
        let tilted = torus(
            [0.0, 0.0, 0.0],
            [tilt, 0.0, 1.0],
            5.0,
            0.06,
            false,
            geom_core::Tol::witness(),
        );
        assert_eq!(
            carrier_eq(&a, &tilted, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::Distinct,
            "the swing at the ring is definite"
        );
    }

    /// **Data each within ε whose bound sums past it are undecided at
    /// the corner sites too**: the corner door reads the pair's one
    /// coincidence, which stands on the sum, where a datum-by-datum
    /// reading called this pair one carrier.
    #[test]
    fn torus_data_in_zero_band_summing_past_it_is_undecided_at_every_reader() {
        let b = band();
        let e = b.zero();
        let ring = torus(
            [0.0; 3],
            [0.0, 0.0, 1.0],
            2.0,
            1.0,
            true,
            geom_core::Tol::witness(),
        );
        let other = torus(
            [0.0, 0.0, 0.9 * e],
            [0.0, 0.0, 1.0],
            2.0 + 0.9 * e,
            1.0,
            true,
            geom_core::Tol::witness(),
        );
        let ext = ConsumedExtent::new(crate::ExtentBall::fixture(Point3::new(1.0, 0.0, 0.0), 1e-3));
        assert!(matches!(
            carrier_eq(&ring, &other, &ext, b),
            Err(CarrierEqError::Undecided { .. })
        ));
    }

    /// Aligned coincidence is the carrier ladder's honest
    /// `SameOriented`, on the torus arm as on every other: two
    /// same-carrier walls facing the SAME way glue as a continuation.
    #[test]
    fn torus_aligned_is_same_oriented() {
        let a = torus(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06,
            true,
            geom_core::Tol::witness(),
        );
        let b = torus(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06,
            true,
            geom_core::Tol::witness(),
        );
        assert_eq!(
            carrier_eq(&a, &b, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::SameOriented
        );
    }

    /// A torus is not a cylinder at any pair of radii: the kind rung
    /// answers structurally, on no datum, in both directions.
    #[test]
    fn torus_against_cylinder_is_a_kind_mismatch() {
        let t = torus(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.0,
            0.06,
            true,
            geom_core::Tol::witness(),
        );
        let c = cyl([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 5.0, false);
        assert_eq!(
            carrier_eq_reading(&t, &c, &ConsumedExtent::arm(1.0), band()),
            Ok(CarrierVerdict::TwoKinds)
        );
        assert_eq!(
            carrier_eq_reading(&c, &t, &ConsumedExtent::arm(1.0), band()),
            Ok(CarrierVerdict::TwoKinds)
        );
    }

    /// Kinds do not compare: a plane is not a cylinder at any radius.
    #[test]
    fn kind_mismatch_is_distinct() {
        let p = CarrierDesc::Plane(PlaneDesc {
            origin: Point3::origin(),
            normal: Vec3::new(0.0, 0.0, 1.0),
        });
        let c = cyl([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0, true);
        assert_eq!(
            carrier_eq(&p, &c, &ConsumedExtent::arm(1.0), band()).unwrap(),
            CarrierRelation::Distinct
        );
    }

    /// **The plane pair's bound at stated poses**: tilts from the band
    /// to past a right angle, offsets up to most of the ball's radius,
    /// each origin stated three radii along its plane, in both operand
    /// orders. The bound is no less than the exact largest distance
    /// from either plane's disc in the ball to the other plane, exceeds
    /// it by no more than `sin·(R − ρ)`, and is one number in both
    /// orders (the sweep `plane_eq::order_fuzz` searches the same over
    /// random poses; these are the witnesses a mutant is named at). Red
    /// where the smaller mirror offset is read for the larger, at the
    /// first plane through the centre and the second half a radius off
    /// it, a radian apart.
    #[test]
    fn the_plane_bound_holds_from_either_plane_and_is_no_looser() {
        let ball = unit_ball([0.0; 3]);
        let offsets = [0.0, 0.5, -0.7];
        for theta in [1e-9, 1e-3, 0.3, 1.0, 2.5] {
            let (s, c) = f64::sin_cos(theta);
            for (d1, d2) in offsets.into_iter().flat_map(|a| offsets.map(|b| (a, b))) {
                let flat = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0), d1);
                let leant = (Vec3::new(s, 0.0, c), Vec3::new(c, 0.0, -s), d2);
                let desc = |(n, u, d): (Vec3<f64>, Vec3<f64>, f64)| PlaneDesc {
                    origin: Point3::origin() + n * d + u * 3.0,
                    normal: n,
                };
                let upper = |x, y| plane_pair_bound(&desc(x), &desc(y), ball);
                let got = upper(flat, leant);
                assert_eq!(
                    got.to_bits(),
                    upper(leant, flat).to_bits(),
                    "tilt {theta}, offsets ({d1}, {d2}): one bound in both orders"
                );
                let sin = flat.0.cross(leant.0).norm();
                let exact = [(flat, leant), (leant, flat)]
                    .map(|((n, _, d), other)| {
                        let foot = Point3::origin() + n * d;
                        let other = desc(other);
                        other.normal.dot(foot - other.origin).abs() + (1.0 - d * d).sqrt() * sin
                    })
                    .into_iter()
                    .fold(0.0, f64::max);
                let least_disc = (1.0 - d1.abs().max(d2.abs()).powi(2)).sqrt();
                let slack = sin * (1.0 - least_disc);
                assert!(
                    exact <= got + 1e-12 && got <= exact + slack + 1e-12,
                    "tilt {theta}, offsets ({d1}, {d2}): the bound {got} against the exact \
                     distance {exact} and a slack of {slack}"
                );
            }
        }
    }

    /// The plane arm is the plane ladder's: `carrier_eq` on two plane
    /// descriptions agrees with `oriented_plane_eq` called directly,
    /// verdict for verdict.
    #[test]
    fn plane_arm_delegates_unchanged() {
        let p1 = PlaneDesc {
            origin: Point3::origin(),
            normal: Vec3::new(0.0, 0.0, 1.0),
        };
        let p2 = PlaneDesc {
            origin: Point3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 0.0, -1.0),
        };
        let via_carrier = carrier_eq(
            &CarrierDesc::Plane(p1),
            &CarrierDesc::Plane(p2),
            &ConsumedExtent::arm(1.0),
            band(),
        )
        .unwrap();
        let direct =
            crate::plane_eq::oriented_plane_eq(&p1, &p2, &ConsumedExtent::arm(1.0), band())
                .unwrap();
        assert_eq!(via_carrier, direct);
        assert_eq!(direct, CarrierRelation::SameOpposite);
    }
}
