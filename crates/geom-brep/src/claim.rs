//! **The three claims about a point's stand-off over a consumed extent**
//! (`crates/geom-core/README.md`, "Float rounding", the consumed-extent
//! bullet): [`AllZero`], [`AllNonzero`] and [`SomeNonzero`], each a type
//! that holds what proves it, made by two doors and nothing else.
//!
//! A point's *stand-off* is its signed distance from what the extent is
//! held against ([`Against`]): a surface carrier, or a line held with a
//! normal. The extent is a [`Reach`] that holds its region as a cover
//! ([`Reach::Region`]); a ball or a length a caller measured holds no
//! cover, and no door serves it. The stand-off's range over a cover, and
//! so a point's, is the cover's own reading ([`Cover::stand_off_range`]).
//!
//! - **The All door** ([`all`]) bounds every point's stand-off over the
//!   reach's cover and decides the far row and the floor together
//!   ([`decide_across_reported`]): [`AllZero`] where the far row is Zero,
//!   [`AllNonzero`] where the floor stands past the band, the in-band
//!   refusal otherwise. Its bound is its own: the cover's range of the
//!   stand-off ([`Bound::Range`]), and, where the caller says how a datum
//!   and a first-order tilt are read at a site ([`Tilt`]), that datum
//!   plus the tilt times the cover's far distance from the site the door
//!   picks ([`Bound::Tilt`]). No caller hands it a length, a lever, a
//!   cover or a margin.
//! - **The Some door** ([`some`]) reads one point known on the reach
//!   ([`KnownPoint`]) as its stand-off and makes a [`SomeNonzero`] where
//!   that is past the band; [`farthest`] reads every known point. Nothing
//!   else makes one but [`AllNonzero::at`], at a point known on the
//!   claim's own reach.
//!
//! An All claim stands over a part of its extent only through
//! [`AllZero::over`] / [`AllNonzero::over`], which check that the part's
//! cover lies where the claim's bound holds; a [`SomeNonzero`]
//! stands over any reach that lists its point ([`SomeNonzero::over`]).
//!
//! Every other deciding door returns a `Sign`, and a `Sign` is none of
//! these claims.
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
//! fn forged(point: KnownPoint<f64>) -> SomeNonzero<f64> {
//!     SomeNonzero { point, side: None, floor: 1.0 }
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

use geom::cover::{Cover, Site};
use geom::{Line, Surface};
use geom_core::k_stats::{decide, decide_across_reported, decide_reported};
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, NonzeroSign, Point3, Real, Sign};
use geom_core::{UnitVec3, mid_param};

use crate::extent::{KnownPoint, Reach, same_point};

/// **What the extent's points are held against**: the function a claim
/// is about is a point's signed distance from it.
#[derive(Clone, Debug)]
pub enum Against<T: Real> {
    /// A surface carrier ([`Cover::stand_off_range`]): signed on a plane
    /// (along its frame's axis), a sphere, a cylinder, a ring torus (each
    /// positive outside) and a cone (positive off the axis past its
    /// nappes); a bound from below, unsigned, on a spindle sheet and a
    /// spline ([`Surface::distance_floor`]), where the All door has no
    /// range.
    Surface(Surface<T>),
    /// **A line held with a normal**: a point's signed distance across
    /// `line` within the plane that holds `line` and `normal`, measured
    /// along `normal × dir`. A direction out of a corner of a face is held
    /// so against the face's normal: its stand-off is how far a point of
    /// the face stands to one side of the line, in the face.
    Line {
        /// The line, any direction not along `normal`.
        line: Line<T>,
        /// The normal the line is held with.
        normal: UnitVec3<T>,
    },
}

impl<T: Real> Against<T> {
    /// The range of the stand-off over `cover`; `None` where it has none.
    fn range_over(&self, cover: &Cover<T>) -> Option<(T, T)> {
        match self {
            Self::Surface(carrier) => cover.stand_off_range(carrier),
            Self::Line { line, normal } => {
                let across = normal.get().cross(line.dir.get()).normalize();
                let (lo, hi) = cover.range_along(across);
                let at = (line.origin - Point3::origin()).dot(across);
                Some((lo - at, hi - at))
            }
        }
    }

    /// A point's stand-off: its signed distance, or, where none is read,
    /// a bound from below on its distance (`signed` false).
    fn at(&self, p: Point3<T>) -> Option<(T, bool)> {
        if let Some((value, _)) = Cover::points(vec![p]).and_then(|c| self.range_over(&c)) {
            return Some((value, true));
        }
        match self {
            Self::Surface(carrier) => carrier.distance_floor(p).map(|d| (d, false)),
            Self::Line { .. } => None,
        }
    }
}

/// **Which bound decided an All claim**: the cover's own range of the
/// stand-off, the tilt bound, or both, where each narrowed the interval
/// the other left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    /// The cover's range of the stand-off against what it is held
    /// against, read without the tilt.
    Range,
    /// The datum read at the reach's site plus the tilt times the cover's
    /// far distance from that site.
    Tilt,
    /// Each bound cut the other's interval at one end.
    Both,
}

/// **Where a tilt's datum is read** ([`Tilt`]), as the carrier's form
/// fixes it; the reach picks the point.
#[derive(Clone, Copy, Debug)]
pub enum DatumAt<T: Real> {
    /// Free: the middle of the reach's cover (its ball's centre).
    Middle,
    /// Free along an axis: the middle of the reach's window along it
    /// ([`Reach::foot_on`]).
    Along(Line<T>),
    /// Fixed by the carrier's form (an apex, a centre).
    Fixed(Point3<T>),
}

/// **How the tilt bound's datum and tilt are read at a site**: `read`,
/// handed the site the door picks ([`DatumAt`]), returns the stand-off
/// the datum reads there and a tilt `t ≥ 0` such that every point `x` of
/// the cover stands within `t·|x − site|` of that datum. The door reads
/// the cover's far distance from the site and multiplies.
#[derive(Clone, Copy)]
pub struct Tilt<'a, T: Real> {
    /// Where the datum is read.
    pub at: DatumAt<T>,
    /// The datum and the tilt at a site.
    pub read: &'a dyn Fn(Point3<T>) -> (T, T),
}

impl<T: Real> core::fmt::Debug for Tilt<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Tilt")
            .field("at", &self.at)
            .finish_non_exhaustive()
    }
}

/// **Where an All claim's bound holds**: every point whose stand-off the
/// range bound reads within `range`, and within `far` of the tilt's
/// `site`, for the bounds that set the claim's interval.
#[derive(Clone, Debug)]
struct Proved<T: Real> {
    against: Against<T>,
    range: Option<(T, T)>,
    tilt: Option<(Point3<T>, T)>,
}

impl<T: Decide> Proved<T> {
    /// Whether `cover` lies where the bound holds.
    fn holds(&self, cover: &Cover<T>) -> bool {
        let range = self.range.is_none_or(|range| {
            self.against
                .range_over(cover)
                .is_some_and(|part| within(range, part))
        });
        let tilt = self.tilt.is_none_or(|(site, far)| {
            let (_, reach) = cover.distance_range(&Site::Point(site));
            not_below(far - reach)
        });
        range && tilt
    }
}

/// The row containment is read on: a part's reading against a claim's,
/// exactly.
const PART_WITHIN: &str = "claim_part_within";

/// `[lo, hi]` holds `[a, b]`.
fn within<T: Decide>((lo, hi): (T, T), (a, b): (T, T)) -> bool {
    not_below(a - lo) && not_below(hi - b)
}

/// `x` reads zero or more, exactly; not where it is unreadable.
fn not_below<T: Decide>(x: T) -> bool {
    decide(PART_WITHIN, Margin::of(x), Band::rounding()).is_ok_and(|sign| sign != Sign::Negative)
}

/// The least of `|x|` over `[lo, hi]`.
fn least_magnitude<T: Real>((lo, hi): (T, T)) -> T {
    lo.max(T::zero()) + (T::zero() - hi).max(T::zero())
}

/// **Every point's stand-off is Zero over the reach**: proved by a bound
/// from above over its cover, decided Zero. Holds its reach, the margin
/// that decided it, which bound did, and where that bound holds.
#[derive(Clone, Debug)]
pub struct AllZero<T: Real> {
    reach: Arc<Reach<T>>,
    margin: MarginDiag,
    bound: Bound,
    proved: Proved<T>,
}

/// **Every point's stand-off is past the band on one side over the
/// reach**: proved by a bound from below over its cover, decided past
/// it. Holds its reach, the margin that decided it, its side, the floor
/// (the bound from below on every point's distance), which bound decided
/// it, and where that bound holds.
#[derive(Clone, Debug)]
pub struct AllNonzero<T: Real> {
    reach: Arc<Reach<T>>,
    margin: MarginDiag,
    side: NonzeroSign,
    floor: T,
    bound: Bound,
    proved: Proved<T>,
}

/// **A point known on a reach stands past the band**: holds the point,
/// its side (none where the read is unsigned: a spindle sheet, a
/// spline), and a bound from below on its distance.
#[derive(Clone, Copy, Debug)]
pub struct SomeNonzero<T: Real> {
    point: KnownPoint<T>,
    side: Option<NonzeroSign>,
    floor: T,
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
    /// The bound straddles the band or lies in it: no claim about every
    /// point holds at this band. The band's own refusal of the far row or
    /// the floor.
    InBand(Indeterminate),
    /// The reach holds no cover: a ball, or a length a caller measured.
    NoRegion,
    /// No bound over this carrier: its stand-off has no range from a
    /// cover (a spindle sheet, a spline), and no tilt was handed.
    NoBound,
}

/// **Why the Some door made no claim**.
#[derive(Clone, Debug)]
pub enum SomeRefused {
    /// The point is not known on the reach.
    NotKnown,
    /// No distance from this carrier is read here.
    NoDistance,
    /// The read decided Zero: on a signed read the point's stand-off is
    /// Zero (a point that refutes [`AllNonzero`]); on a bound from below,
    /// only that the bound shows nothing.
    Zero(MarginDiag),
    /// The read lies in the band.
    InBand(Indeterminate),
}

/// **The All door**: bounds every point's stand-off from `against` over
/// `reach`'s cover, and decides the far row and the floor together
/// under `names` (`[far, floor]`, [`decide_across_reported`]).
///
/// The bound is the cover's own range of the stand-off
/// ([`Cover::stand_off_range`]), and, where `tilt` is handed, the tilt
/// bound beside it: the datum `tilt` reads at the site the reach picks,
/// plus the tilt times the cover's far distance from that site. Where
/// both are read the interval is their intersection, each holding over
/// every point of the cover.
///
/// # Errors
///
/// [`AllRefused`]: a reach with no cover, no bound over the carrier, or
/// a bound in the band.
pub fn all<T: Decide>(
    reach: &Arc<Reach<T>>,
    against: &Against<T>,
    tilt: Option<Tilt<'_, T>>,
    names: [&'static str; 2],
    band: Band,
) -> Result<All<T>, AllRefused> {
    let cover = reach.region().ok_or(AllRefused::NoRegion)?.held();
    let range = against.range_over(cover);
    let (interval, bound, proved) =
        bounded(reach, cover, against, range, tilt).ok_or(AllRefused::NoBound)?;
    decided(reach, interval, bound, proved, names, band)
}

/// The interval the bounds leave over `cover`, `range` the cover's own
/// range of the stand-off, which set its ends, and where it holds.
fn bounded<T: Decide>(
    reach: &Reach<T>,
    cover: &Cover<T>,
    against: &Against<T>,
    range: Option<(T, T)>,
    tilt: Option<Tilt<'_, T>>,
) -> Option<((T, T), Bound, Proved<T>)> {
    let tilted = tilt.map(|tilt| {
        let site = match tilt.at {
            DatumAt::Middle => cover.ball().0,
            DatumAt::Along(axis) => reach.foot_on(axis),
            DatumAt::Fixed(p) => p,
        };
        let (datum, rate) = (tilt.read)(site);
        let (_, far) = cover.distance_range(&Site::Point(site));
        let half = rate.abs() * far;
        ((datum - half, datum + half), (site, far))
    });
    let proved = |range, tilt| Proved {
        against: against.clone(),
        range,
        tilt,
    };
    match (range, tilted) {
        (None, None) => None,
        (Some(r), None) => Some((r, Bound::Range, proved(Some(r), None))),
        (None, Some((t, at))) => Some((t, Bound::Tilt, proved(None, Some(at)))),
        (Some(r), Some((t, at))) => {
            let interval = (r.0.max(t.0), r.1.min(t.1));
            Some(if within(t, r) {
                (interval, Bound::Range, proved(Some(r), None))
            } else if within(r, t) {
                (interval, Bound::Tilt, proved(None, Some(at)))
            } else {
                (interval, Bound::Both, proved(Some(r), Some(at)))
            })
        }
    }
}

/// The claim `interval` proves over `reach`, decided at `band`.
fn decided<T: Decide>(
    reach: &Arc<Reach<T>>,
    (lo, hi): (T, T),
    bound: Bound,
    proved: Proved<T>,
    names: [&'static str; 2],
    band: Band,
) -> Result<All<T>, AllRefused> {
    let (datum, swing) = (mid_param(lo, hi), mid_param(lo, hi) - lo);
    let (sign, margin) =
        decide_across_reported(names, datum, swing, band).map_err(AllRefused::InBand)?;
    let reach = Arc::clone(reach);
    Ok(match sign {
        Sign::Zero => All::Zero(AllZero {
            reach,
            margin,
            bound,
            proved,
        }),
        Sign::Positive | Sign::Negative => All::Nonzero(AllNonzero {
            reach,
            margin,
            side: if sign == Sign::Positive {
                NonzeroSign::Positive
            } else {
                NonzeroSign::Negative
            },
            floor: least_magnitude((lo, hi)),
            bound,
            proved,
        }),
    })
}

impl<T: Real> AllZero<T> {
    /// The reach the claim was proved over.
    #[must_use]
    pub fn reach(&self) -> &Arc<Reach<T>> {
        &self.reach
    }

    /// The margin the far row was decided Zero at.
    #[must_use]
    pub fn margin(&self) -> MarginDiag {
        self.margin
    }

    /// Which bound decided it.
    #[must_use]
    pub fn bound(&self) -> Bound {
        self.bound
    }
}

impl<T: Decide> AllZero<T> {
    /// **The claim over `part`**, where `part`'s cover lies where the
    /// claim's bound holds: its stand-off's range within the range
    /// bound's, its far distance from the tilt's site within the tilt
    /// bound's. `None` otherwise, or where `part` holds no cover.
    #[must_use]
    pub fn over(&self, part: &Arc<Reach<T>>) -> Option<Self> {
        part.region()
            .is_some_and(|region| self.proved.holds(region.held()))
            .then(|| Self {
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

    /// Which bound decided it.
    #[must_use]
    pub fn bound(&self) -> Bound {
        self.bound
    }

    /// **The claim at a point known on its reach**: a [`SomeNonzero`]
    /// holding the point, the side, and the floor; `None` for a point the
    /// claim's reach does not list.
    #[must_use]
    pub fn at(&self, point: KnownPoint<T>) -> Option<SomeNonzero<T>> {
        listed(&self.reach, point).then_some(SomeNonzero {
            point,
            side: Some(self.side),
            floor: self.floor,
        })
    }
}

impl<T: Decide> AllNonzero<T> {
    /// **The claim over `part`**, as [`AllZero::over`].
    #[must_use]
    pub fn over(&self, part: &Arc<Reach<T>>) -> Option<Self> {
        part.region()
            .is_some_and(|region| self.proved.holds(region.held()))
            .then(|| Self {
                reach: Arc::clone(part),
                ..self.clone()
            })
    }
}

impl<T: Real> SomeNonzero<T> {
    /// The point known to stand past the band.
    #[must_use]
    pub fn point(&self) -> KnownPoint<T> {
        self.point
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

/// **The Some door**: `point`'s stand-off from `against`, read at the
/// point, decided under `name`; a [`SomeNonzero`] where it is past the
/// band.
///
/// # Errors
///
/// [`SomeRefused`]: a point `reach` does not list, a carrier with no
/// distance here, or a read decided Zero or in the band.
pub fn some<T: Decide>(
    reach: &Reach<T>,
    point: KnownPoint<T>,
    against: &Against<T>,
    name: &'static str,
    band: Band,
) -> Result<SomeNonzero<T>, SomeRefused> {
    if !listed(reach, point) {
        return Err(SomeRefused::NotKnown);
    }
    let (value, signed) = against.at(point.point()).ok_or(SomeRefused::NoDistance)?;
    let decided = decide_reported(name, Margin::of(value), band).map_err(SomeRefused::InBand)?;
    let side = match decided.sign {
        Sign::Zero => return Err(SomeRefused::Zero(decided.margin)),
        Sign::Positive => NonzeroSign::Positive,
        Sign::Negative => NonzeroSign::Negative,
    };
    Ok(SomeNonzero {
        point,
        side: signed.then_some(side),
        floor: value.abs(),
    })
}

/// **The farthest past the band on each side** among the points known on
/// a reach ([`farthest`]); `unsigned` the farthest whose read was a bound
/// from below.
#[derive(Clone, Copy, Debug)]
pub struct Farthest<T: Real> {
    /// The farthest on the negative side.
    pub negative: Option<SomeNonzero<T>>,
    /// The farthest on the positive side.
    pub positive: Option<SomeNonzero<T>>,
    /// The farthest with no side read.
    pub unsigned: Option<SomeNonzero<T>>,
}

/// The row the farthest of two claims on one side is picked on.
const FARTHEST: &str = "claim_farthest_on_a_side";

/// **Every point known on `reach` read through the Some door**
/// ([`some`]), keeping the farthest past the band on each side.
#[must_use]
pub fn farthest<T: Decide>(
    reach: &Reach<T>,
    against: &Against<T>,
    name: &'static str,
    band: Band,
) -> Farthest<T> {
    let mut out: Farthest<T> = Farthest {
        negative: None,
        positive: None,
        unsigned: None,
    };
    for &point in reach.known() {
        let Ok(claim) = some(reach, point, against, name, band) else {
            continue;
        };
        let slot = match claim.side {
            Some(NonzeroSign::Negative) => &mut out.negative,
            Some(NonzeroSign::Positive) => &mut out.positive,
            None => &mut out.unsigned,
        };
        let farther = |kept: SomeNonzero<T>| {
            decide(
                FARTHEST,
                Margin::of(claim.floor - kept.floor),
                Band::rounding(),
            )
            .is_ok_and(|sign| sign == Sign::Positive)
        };
        if slot.is_none_or(farther) {
            *slot = Some(claim);
        }
    }
    out
}

#[cfg(test)]
mod rows;
