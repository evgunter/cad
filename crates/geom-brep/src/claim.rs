//! **The claims about a point's stand-off over a consumed extent**
//! (`crates/geom-core/README.md`, "The consumed
//! extent"): [`AllZero`], [`AllNonzero`], [`AllOnSideOrZero`] and
//! [`SomeNonzero`], each a type that holds what proves it.
//!
//! A point's *stand-off* is its signed distance from the surface carrier
//! the extent is held against, as [`Cover::stand_off_range`] and
//! [`Surface::distance_floor`] read it. The extent is a [`Reach`] that
//! holds its region as a cover ([`Reach::region`]); a ball or a length a
//! caller measured holds no cover, and no door here serves it.
//!
//! What makes a claim, all of it:
//!
//! - **the All door** ([`all_points_as`]): the cover's own range of the
//!   stand-off, decided far row and floor together
//!   ([`decide_across_ends`]): [`AllZero`] where the far row is Zero,
//!   [`AllNonzero`] where the floor stands past the band, the in-band
//!   refusal otherwise. It is handed a reach, a carrier, its rows' names
//!   and the band, and no length, lever, cover, tilt or margin;
//! - **the Some door** ([`some_point_as`]): one point known on the reach
//!   ([`KnownPoint`]) read as its stand-off, a [`SomeNonzero`] where that
//!   is past the band;
//! - [`AllNonzero::at`]: a [`SomeNonzero`] at a point the claim's own
//!   reach lists;
//! - [`AllZero::over`] / [`AllNonzero::over`]: the claim over another
//!   reach whose own range of the stand-off lies in the claim's;
//! - **an edge against another edge out of the same point**
//!   ([`edge::edge_side`]), its stand-off read from the other edge itself.
//!
//! Each claim holds the carrier it was read against and the band it was
//! decided at, and reads them back ([`AllZero::against`],
//! [`AllZero::band`]). A [`SomeNonzero`] stands over any reach that lists
//! its point ([`SomeNonzero::over`]).
//!
//! **What cannot be written outside this module.** A claim of any kind
//! as a literal:
//!
//! ```compile_fail,E0451
//! use geom_brep::claim::AllZero;
//! fn forged(c: AllZero<f64>) -> AllZero<f64> {
//!     AllZero { ..c }
//! }
//! ```
//!
//! ```compile_fail,E0451
//! use geom_brep::claim::SomeNonzero;
//! use geom_brep::KnownPoint;
//! fn forged(point: KnownPoint<f64>, against: geom::Surface<f64>) -> SomeNonzero<f64> {
//!     let band = geom_core::Band::rounding();
//!     SomeNonzero { point, against, band, side: None, floor: 1.0 }
//! }
//! ```
//!
//! ```compile_fail,E0451
//! use geom_brep::claim::AllOnSideOrZero;
//! use geom_core::NonzeroSign;
//! fn turned(c: AllOnSideOrZero<f64, ()>) -> AllOnSideOrZero<f64, ()> {
//!     AllOnSideOrZero { side: NonzeroSign::Positive, ..c }
//! }
//! ```
//!
//! An All claim moved onto a part with no check, by a literal or by its
//! field:
//!
//! ```compile_fail,E0451
//! use std::sync::Arc;
//! use geom_brep::claim::AllNonzero;
//! use geom_brep::Reach;
//! fn moved(c: AllNonzero<f64>, part: Arc<Reach<f64>>) -> AllNonzero<f64> {
//!     AllNonzero { reach: part, ..c }
//! }
//! ```
//!
//! ```compile_fail,E0616
//! use std::sync::Arc;
//! use geom_brep::claim::AllZero;
//! use geom_brep::Reach;
//! fn moved(mut c: AllZero<f64>, part: Arc<Reach<f64>>) {
//!     c.reach = part;
//! }
//! ```
//!
//! A point known on a reach, made by its reader:
//!
//! ```compile_fail,E0423
//! use geom_brep::KnownPoint;
//! fn placed() -> KnownPoint<f64> {
//!     KnownPoint(geom_core::Point3::origin())
//! }
//! ```

use std::sync::Arc;

use geom::Surface;
use geom::cover::Cover;
use geom_core::k_stats::{decide_across_ends, decide_reported};
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, NonzeroSign, Real, Sign};

use crate::extent::{KnownPoint, Reach, same_point};

/// `x` stands at `y` or above, read exactly: [`Band::least`] reads `x − y`
/// Zero only to the last subnormal at `f64`, and at an enclosure answers
/// only where the enclosure is certain.
pub(crate) fn at_least<T: Decide>(x: T, y: T) -> bool {
    let difference = x - y;
    // NO-DECISION: an exact order of two numbers the claim holds, read at no tolerance; the gate keeps no marker of its own for an exact order.
    let read = difference.sign_within(Band::least());
    read.is_ok_and(|d| d.sign != Sign::Negative)
}

/// `[lo, hi]` holds `[a, b]`, ends included.
fn within<T: Decide>((lo, hi): (T, T), (a, b): (T, T)) -> bool {
    at_least(a, lo) && at_least(hi, b)
}

/// **Every point's stand-off is Zero over the reach**: proved by the
/// cover's range of it, its far end decided Zero. Holds its reach, the
/// carrier and band it was read against, the range, and the margin the
/// far row was decided Zero at.
#[derive(Clone, Debug)]
pub struct AllZero<T: Real> {
    reach: Arc<Reach<T>>,
    against: Surface<T>,
    band: Band,
    range: (T, T),
    margin: MarginDiag,
}

/// **Every point's stand-off is past the band on one side over the
/// reach**: proved by the cover's range of it, its end nearest zero (the
/// floor) decided past the band. Holds its reach, the carrier and band it
/// was read against, the range, its side, the floor (a bound from below
/// on every point's distance), and the margin the floor was decided at.
#[derive(Clone, Debug)]
pub struct AllNonzero<T: Real> {
    reach: Arc<Reach<T>>,
    against: Surface<T>,
    band: Band,
    range: (T, T),
    side: NonzeroSign,
    floor: T,
    margin: MarginDiag,
}

/// **A point known on a reach stands past the band**: holds the point,
/// the carrier and band it was read against, its side (none where the
/// read is a bound from below, [`Surface::distance_floor`]), and a bound
/// from below on its distance. The carrier is a surface, or an edge over
/// its run ([`edge::EdgeSide`]).
#[derive(Clone, Debug)]
pub struct SomeNonzero<T: Real, C = Surface<T>> {
    point: KnownPoint<T>,
    against: C,
    band: Band,
    side: Option<NonzeroSign>,
    floor: T,
}

/// **Every point's stand-off is on one side or Zero over the reach**: none
/// stands off the other way by more than the band's zero. Holds its reach,
/// the carrier and band it was read against, and its side. It proves
/// neither a contact nor a definite sign. Made by [`edge::edge_side`].
#[derive(Clone, Debug)]
pub struct AllOnSideOrZero<T: Real, C> {
    reach: Arc<Reach<T>>,
    against: C,
    band: Band,
    side: NonzeroSign,
}

impl<T: Real, C> AllOnSideOrZero<T, C> {
    /// The reach the claim was proved over.
    #[must_use]
    pub fn reach(&self) -> &Arc<Reach<T>> {
        &self.reach
    }

    /// The carrier every point's stand-off was read against.
    #[must_use]
    pub fn against(&self) -> &C {
        &self.against
    }

    /// The band the claim was decided at.
    #[must_use]
    pub fn band(&self) -> Band {
        self.band
    }

    /// The side no point stands past the band's zero the other way of.
    #[must_use]
    pub fn side(&self) -> NonzeroSign {
        self.side
    }
}

/// **What the All door proved**.
#[derive(Clone, Debug)]
pub enum All<T: Real> {
    /// Every point's stand-off is Zero.
    Zero(AllZero<T>),
    /// Every point's stand-off is past the band on one side.
    Nonzero(AllNonzero<T>),
}

/// **Why the All door made no claim**.
#[derive(Clone, Debug)]
pub enum AllRefused {
    /// The range straddles the band or lies in it: no claim about every
    /// point holds at this band. The band's own refusal of the far row or
    /// the floor.
    InBand(Indeterminate),
    /// The reach holds no cover: a ball, or a length a caller measured.
    NoRegion,
    /// The carrier's stand-off has no range from a cover
    /// ([`Cover::stand_off_range`]: a spindle sheet, a spline).
    NoBound,
}

/// **Why the Some door made no claim**.
#[derive(Clone, Debug)]
pub enum SomeRefused {
    /// The point is not known on the reach.
    NotKnown,
    /// No distance from this carrier is read at the point.
    NoDistance,
    /// The point's signed stand-off is Zero: a point that refutes
    /// [`AllNonzero`].
    Zero(MarginDiag),
    /// A bound from below on the point's distance decided Zero: it shows
    /// nothing either way.
    NothingShown(MarginDiag),
    /// The read lies in the band.
    InBand(Indeterminate),
}

/// **The All door**: the range of every point's stand-off from `against`
/// over `reach`'s cover ([`Cover::stand_off_range`]), its far row and its
/// floor decided together off the range's two ends under `names`
/// (`[far, floor]`, [`decide_across_ends`]) at `band`. The claim holds the
/// range it decided, and an `AllNonzero` the floor and the floor's margin
/// that door returned.
///
/// # Errors
///
/// [`AllRefused`]: a reach with no cover, a carrier with no range, or a
/// range in the band.
pub fn all_points_as<T: Decide>(
    reach: &Arc<Reach<T>>,
    against: &Surface<T>,
    names: [&'static str; 2],
    band: Band,
) -> Result<All<T>, AllRefused> {
    let cover = reach.region().ok_or(AllRefused::NoRegion)?.held();
    let range = cover.stand_off_range(against).ok_or(AllRefused::NoBound)?;
    let decided = decide_across_ends(names, range, band).map_err(AllRefused::InBand)?;
    let (reach, against) = (Arc::clone(reach), against.clone());
    let (side, (near, margin)) = match (decided.sign, decided.floor) {
        (Sign::Positive, Some(floor)) => (NonzeroSign::Positive, floor),
        (Sign::Negative, Some(floor)) => (NonzeroSign::Negative, floor),
        _ => {
            return Ok(All::Zero(AllZero {
                reach,
                against,
                band,
                range,
                margin: decided.margin,
            }));
        }
    };
    Ok(All::Nonzero(AllNonzero {
        reach,
        against,
        band,
        range,
        side,
        floor: near.abs(),
        margin,
    }))
}

/// Whether `part`'s own range of the stand-off from `against` lies in
/// `range`: a re-proof by the part's range, sound for any reach that
/// holds a cover, and no test that the part lies in the claim's extent.
fn ranged_within<T: Decide>(against: &Surface<T>, range: (T, T), part: &Reach<T>) -> bool {
    part.region()
        .and_then(|region| region.held().stand_off_range(against))
        .is_some_and(|part| within(range, part))
}

impl<T: Real> AllZero<T> {
    /// The reach the claim was proved over.
    #[must_use]
    pub fn reach(&self) -> &Arc<Reach<T>> {
        &self.reach
    }

    /// The carrier every point's stand-off was read against.
    #[must_use]
    pub fn against(&self) -> &Surface<T> {
        &self.against
    }

    /// The band the claim was decided at.
    #[must_use]
    pub fn band(&self) -> Band {
        self.band
    }

    /// The margin the far row was decided Zero at.
    #[must_use]
    pub fn margin(&self) -> MarginDiag {
        self.margin
    }
}

impl<T: Decide> AllZero<T> {
    /// **The claim over `part`**, where `part`'s own range of the
    /// stand-off lies in the claim's, ends included, compared exactly:
    /// every point of `part` then stands where every point of the claim's
    /// extent does. `None` otherwise, or where `part` holds no cover. A
    /// re-proof by the part's range, not a test that it is a part of the
    /// extent.
    #[must_use]
    pub fn over(&self, part: &Arc<Reach<T>>) -> Option<Self> {
        ranged_within(&self.against, self.range, part).then(|| Self {
            reach: Arc::clone(part),
            ..self.clone()
        })
    }
}

impl<T: Real> AllNonzero<T> {
    /// The reach the claim was proved over.
    #[must_use]
    pub fn reach(&self) -> &Arc<Reach<T>> {
        &self.reach
    }

    /// The carrier every point's stand-off was read against.
    #[must_use]
    pub fn against(&self) -> &Surface<T> {
        &self.against
    }

    /// The band the claim was decided at.
    #[must_use]
    pub fn band(&self) -> Band {
        self.band
    }

    /// The margin the floor stood past the band at.
    #[must_use]
    pub fn margin(&self) -> MarginDiag {
        self.margin
    }

    /// The side every point stands on.
    #[must_use]
    pub fn side(&self) -> NonzeroSign {
        self.side
    }

    /// A bound from below on every point's distance.
    #[must_use]
    pub fn floor(&self) -> T {
        self.floor
    }

    /// **The claim at a point known on its reach**: a [`SomeNonzero`]
    /// holding the point, the carrier, the band, the side and the floor;
    /// `None` for a point the claim's reach does not list.
    #[must_use]
    pub fn at(&self, point: KnownPoint<T>) -> Option<SomeNonzero<T>> {
        listed(&self.reach, point).then(|| SomeNonzero {
            point,
            against: self.against.clone(),
            band: self.band,
            side: Some(self.side),
            floor: self.floor,
        })
    }
}

impl<T: Decide> AllNonzero<T> {
    /// **The claim over `part`**, as [`AllZero::over`].
    #[must_use]
    pub fn over(&self, part: &Arc<Reach<T>>) -> Option<Self> {
        ranged_within(&self.against, self.range, part).then(|| Self {
            reach: Arc::clone(part),
            ..self.clone()
        })
    }
}

impl<T: Real, C> SomeNonzero<T, C> {
    /// The point known to stand past the band.
    #[must_use]
    pub fn point(&self) -> KnownPoint<T> {
        self.point
    }

    /// The carrier the point's stand-off was read against.
    #[must_use]
    pub fn against(&self) -> &C {
        &self.against
    }

    /// The band the claim was decided at.
    #[must_use]
    pub fn band(&self) -> Band {
        self.band
    }

    /// Its side; none where its read was a distance's bound from below.
    #[must_use]
    pub fn side(&self) -> Option<NonzeroSign> {
        self.side
    }

    /// A bound from below on the point's distance.
    #[must_use]
    pub fn floor(&self) -> T {
        self.floor
    }

    /// **Whether the claim stands over `reach`**: it lists the point.
    #[must_use]
    pub fn over(&self, reach: &Reach<T>) -> bool {
        listed(reach, self.point)
    }
}

/// `reach` lists `point`.
fn listed<T: Real>(reach: &Reach<T>, point: KnownPoint<T>) -> bool {
    reach
        .known()
        .iter()
        .any(|k| same_point(k.point(), point.point()))
}

/// **The Some door**: `point`'s stand-off from `against`, decided as
/// `name` at `band`; a [`SomeNonzero`] where it is past the band. The
/// stand-off is signed where the carrier's range reads one at a point
/// (the range over the point's own cover, [`Cover::stand_off_range`],
/// exact there), and otherwise a bound from below on the point's
/// distance ([`Surface::distance_floor`]).
///
/// # Errors
///
/// [`SomeRefused`]: a point `reach` does not list, a carrier with no
/// distance at the point, or a read decided Zero or in the band.
pub fn some_point_as<T: Decide>(
    reach: &Reach<T>,
    point: KnownPoint<T>,
    against: &Surface<T>,
    name: &'static str,
    band: Band,
) -> Result<SomeNonzero<T>, SomeRefused> {
    if !listed(reach, point) {
        return Err(SomeRefused::NotKnown);
    }
    let p = point.point();
    let signed = Cover::points(vec![p]).and_then(|c| c.stand_off_range(against));
    let (value, signed) = match signed {
        Some((value, _)) => (value, true),
        None => (
            against.distance_floor(p).ok_or(SomeRefused::NoDistance)?,
            false,
        ),
    };
    let decided = decide_reported(name, Margin::of(value), band).map_err(SomeRefused::InBand)?;
    let side = match (decided.sign, signed) {
        (Sign::Zero, true) => return Err(SomeRefused::Zero(decided.margin)),
        (Sign::Zero, false) => return Err(SomeRefused::NothingShown(decided.margin)),
        (Sign::Positive, _) => NonzeroSign::Positive,
        (Sign::Negative, _) => NonzeroSign::Negative,
    };
    Ok(SomeNonzero {
        point,
        against: against.clone(),
        band,
        side: signed.then_some(side),
        floor: value.abs(),
    })
}

pub mod edge;

#[cfg(test)]
mod rows;
