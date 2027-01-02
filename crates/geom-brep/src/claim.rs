//! **The claims about a point's stand-off over a consumed extent**
//! (`crates/geom-core/README.md`, "The consumed
//! extent"): [`AllZero`], [`AllOnSide`], [`AllOnSideOrZero`] and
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
//!   [`AllOnSide`] where the floor stands past the band, the in-band
//!   refusal otherwise. It is handed a reach, a carrier, its rows' names
//!   and the band, and no length, lever, cover, tilt or margin;
//! - **the All door over two carriers** ([`all_points_between`]): the
//!   same, for a reach on one carrier held against another, the range
//!   the cover's own met with the [`Tilt`] the door mints from the two
//!   carriers: what the datum reads at the site the extent derives,
//!   widened by the tilt times the cover's far distance from that site;
//! - **the one-sided door** ([`all_points_on_side_as`]): how far the
//!   cover's own range reaches off the side the caller names, decided
//!   Zero or on that side: [`AllOnSideOrZero`]. An edge's part against
//!   another edge is [`edge::edge_side`]'s;
//! - **the Some door** ([`some_point_as`]): one point known on the reach
//!   ([`KnownPoint`]) read as its stand-off, a [`SomeNonzero`] where that
//!   is past the band;
//! - [`AllOnSide::at`]: a [`SomeNonzero`] at a point the claim's own
//!   reach lists;
//! - [`AllZero::over`] / [`AllOnSide::over`]: the claim over another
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
//!     SomeNonzero { point, against, band, side: None, floor: 1.0, margin: unimplemented!() }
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
//! use geom_brep::claim::AllOnSide;
//! use geom_brep::Reach;
//! fn moved(c: AllOnSide<f64>, part: Arc<Reach<f64>>) -> AllOnSide<f64> {
//!     AllOnSide { reach: part, ..c }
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
use geom_core::k_stats::{decide_across_ends, decide_reported, prove, step, unlogged};
use geom_core::{
    Band, Decide, Indeterminate, Margin, MarginDiag, Names, NonzeroSign, Point3, Real, Sign,
};

use crate::extent::{KnownPoint, Reach, same_point};

geom_core::decisions! {
    /// What the claims over an extent decide of their own; a claim's own
    /// rows are its caller's.
    pub enum ClaimRead {
        /// How far the cover's own range of a stand-off and a tilt's bound
        /// on it miss: zero where they meet ([`all_points_between`]).
        BoundsMeet,
        /// The exact order of two numbers that a claim holds
        /// ([`at_least`]).
        Order,
    }
}

/// `x` stands at `y` or above, read exactly: [`Band::least`] reads `x − y`
/// Zero only to the last subnormal at `f64`, and at an enclosure answers
/// only where the enclosure is certain. Off the log (ledger row F111 in
/// `docs/predicate-dimension-audit.md`): an order that is not shown leaves
/// its caller without the bound that it was to give, and what the caller
/// then decides is on the record under its own name.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F111): an order of two bounds; where it is not shown no bound is taken, and the question the bound serves is decided on the log or refused"
)]
pub(crate) fn at_least<T: Decide>(x: T, y: T) -> bool {
    let order = Margin::sign_of(x - y);
    unlogged("F111", || prove(ClaimRead::Order, order)).is_ok_and(|sign| sign != Sign::Negative)
}

/// `[lo, hi]` holds `[a, b]`, ends included.
fn within<T: Decide>((lo, hi): (T, T), (a, b): (T, T)) -> bool {
    at_least(a, lo) && at_least(hi, b)
}

/// **A tilt between two carriers over a reach** (`crates/geom-core/README.md`,
/// "Float rounding", the consumed-extent bullet, the coarser of its two
/// bounds): what the datum reads at the site the extent derives, and the
/// rate the stand-off moves at away from it, so that every point of the
/// first carrier within the reach's cover stands off the second within
/// `datum ± (width + rate · far)`, `far` the cover's far distance from
/// the site. Minted only by [`Tilt::between`], from the two carriers and
/// the reach; no caller hands a datum, a site or a rate.
///
/// The far distance is read from the site alone, and that suffices. For
/// two cylinders, take a point `q` of the cover and `t = (q − site)·a₂`,
/// so that `p₂ = site + t·a₂` is `q`'s foot on the second axis `L₂`.
/// Through `p₂`, `q` stands off the first axis `L₁` by at most its
/// distance from the second plus `p₂`'s distance from the first,
/// `d(q, L₁) ≤ d(q, L₂) + d(p₂, L₁)`, and `d(p₂, L₁)` is at most
/// `|(site − foot) + t·(a₂ − σ·a₁)| ≤ width + rate·|t|` (the rate is the
/// chord `|a₁ − σ·a₂|`), with `|t| ≤ |q − site|`. The other way round,
/// through `p₁ = foot + s·a₁`, `s = (q − foot)·a₁`, `q`'s foot on the
/// first axis, `d(q, L₂) ≤ d(q, L₁) + d(p₁, L₂)`; and
/// `s = (q − site)·a₁` because the foot is the site's projection on the
/// first axis, so `|s| ≤ |q − site|` again. For two cones, `q` lies on
/// the first; its distance from the line through the second apex along
/// its own ruling is `|(apex₁ − apex₂) × r̂| ≤ width`, so the line from
/// the second apex to `q` turns off that ruling by an angle whose sine,
/// times `|q − apex₂|`, is at most the width; the ruling turns off the
/// second cone by at most the axes' tilt and the sine of the
/// half-angles' difference, and the sines add. Either way the stand-off is within
/// `width + rate·|q − site|`.
///
/// The site, per pair of kinds: two spheres' and two tori's at the second
/// carrier's centre, two cones' at the second's apex (each a point the
/// carrier's form fixes); two cylinders' at the middle of the reach's
/// window along the second's axis ([`Reach::foot_on`]). Two planes have
/// none: the cover's own range of a plane's stand-off is exact on a
/// polygon's hull, and is the bound.
#[derive(Clone, Copy, Debug)]
pub struct Tilt<T: Real> {
    /// The signed stand-off the datum reads: the radii's difference
    /// (spheres, cylinders), zero (cones, tori).
    datum: T,
    /// The length the datum reads at the site that widens it either way:
    /// the centres' separation, the second axis's distance from the
    /// first at the site, the apexes' separation, the tori's displacement.
    width: T,
    /// The rate the stand-off moves at per unit of distance from the
    /// site: the axes' tilt (and the sine of the half-angles' difference, for cones);
    /// zero where the datum holds at every point.
    rate: T,
    /// The site the far distance is read from (above, why it alone).
    site: Point3<T>,
}

impl<T: Decide> Tilt<T> {
    /// **The tilt door**: the datum `on` reads against `against` at the
    /// site `reach` derives for them, and its rate. `None` for two kinds,
    /// two planes (above), or a kind the ladder holds no data for.
    #[must_use]
    pub fn between(on: &Surface<T>, against: &Surface<T>, reach: &Reach<T>) -> Option<Self> {
        let line = |frame: &geom::Frame<T>| geom::Line {
            origin: frame.origin(),
            dir: frame.axis_unit(),
        };
        let zero = T::zero();
        // Each pair of kinds reads its carriers' forms alone; the one
        // pair whose site the reach fixes (two cylinders) hands back
        // its axes, and the reach is read at them below, through its
        // own door, outside any kind's arm.
        let tilt = match (on, against) {
            (
                Surface::Sphere {
                    frame: f1,
                    radius: r1,
                },
                Surface::Sphere {
                    frame: f2,
                    radius: r2,
                },
            ) => Ok(Self {
                datum: r1.get() - r2.get(),
                width: (f1.origin() - f2.origin()).norm(),
                rate: zero,
                site: f2.origin(),
            }),
            (
                Surface::Cylinder {
                    frame: f1,
                    radius: r1,
                },
                Surface::Cylinder {
                    frame: f2,
                    radius: r2,
                },
            ) => Err((
                r1.get() - r2.get(),
                crate::line_tilt(f1.axis_unit().get(), f2.axis_unit().get()),
                [line(f1), line(f2)],
            )),
            (Surface::Cone(c1), Surface::Cone(c2)) => Ok(Self {
                datum: zero,
                width: (c1.apex() - c2.apex()).norm(),
                rate: crate::line_tilt(c1.axis(), c2.axis())
                    + c1.slope().sine_from(c2.slope()).abs(),
                site: c2.apex(),
            }),
            (
                Surface::Torus {
                    frame: f1,
                    ring: r1,
                },
                Surface::Torus {
                    frame: f2,
                    ring: r2,
                },
            ) => {
                let data = |frame: &geom::Frame<T>, ring: &geom::RingTorus<T>| crate::TorusData {
                    center: frame.origin(),
                    axis: frame.axis_unit(),
                    ring: *ring,
                };
                Ok(Self {
                    datum: zero,
                    width: crate::TorusDisplacement::of(data(f1, r1), data(f2, r2)).upper,
                    rate: zero,
                    site: f2.origin(),
                })
            }
            _ => return None,
        };
        Some(tilt.unwrap_or_else(|(datum, rate, [first, second])| {
            let site = reach.foot_on(second);
            let foot = first.foot(site);
            Self {
                datum,
                width: (site - foot).norm(),
                rate,
                site,
            }
        }))
    }
}

impl<T: Real> Tilt<T> {
    /// The signed stand-off the datum reads at the site.
    #[must_use]
    pub fn datum(&self) -> T {
        self.datum
    }

    /// The site the datum is read at.
    #[must_use]
    pub fn site(&self) -> Point3<T> {
        self.site
    }

    /// The rate the stand-off moves at per unit of distance from the site.
    #[must_use]
    pub fn rate(&self) -> T {
        self.rate
    }

    /// **The range the tilt bounds the stand-off to over `cover`**:
    /// `datum ± (width + rate · far)`, `far` the cover's far distance from
    /// the site.
    fn range_over(&self, cover: &Cover<T>) -> (T, T) {
        let far = cover.distance_range(&geom::cover::Site::Point(self.site)).1;
        let half = self.width + self.rate * far;
        (self.datum - half, self.datum + half)
    }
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
pub struct AllOnSide<T: Real> {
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
/// read is a bound from below, [`Surface::distance_floor`]), a bound
/// from below on its distance, and the margin it stood past the band at.
/// The carrier is a surface, or an edge over its run ([`edge::EdgeSide`]).
#[derive(Clone, Debug)]
pub struct SomeNonzero<T: Real, C = Surface<T>> {
    point: KnownPoint<T>,
    against: C,
    band: Band,
    side: Option<NonzeroSign>,
    floor: T,
    margin: MarginDiag,
}

/// **Every point's stand-off is on one side or Zero over the reach**: none
/// stands off the other way by more than the band's zero. Holds its reach,
/// the carrier and band it was read against, and its side. It proves
/// neither a contact nor a definite sign. Made by
/// [`all_points_on_side_as`] against a surface, and by
/// [`edge::edge_side`] against an edge.
#[derive(Clone, Debug)]
pub struct AllOnSideOrZero<T: Real, C = Surface<T>> {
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
    Nonzero(AllOnSide<T>),
}

/// **Why the All door made no claim**.
#[derive(Clone, Debug)]
pub enum AllRefused {
    /// The range straddles the band or lies in it: no claim about every
    /// point holds at this band. The band's own refusal of the far row or
    /// the floor.
    InBand(Indeterminate),
    /// The cover's own range and the tilt's bound miss by a gap the band
    /// does not decide: neither range is read, so this says nothing of how
    /// far any point stands off. Holds the gap's refusal.
    MissInBand(Indeterminate),
    /// The reach holds no cover: a ball, or a length a caller measured.
    NoRegion,
    /// The carrier's stand-off has no range from a cover
    /// ([`Cover::stand_off_range`]: a spindle sheet, a spline), and no
    /// tilt bounds it.
    NoBound,
    /// The cover's own range and the tilt's bound do not meet: each is a
    /// bound on every point's stand-off, so one of them is wrong, and
    /// neither is decided. Holds the gap between them, decided past the
    /// band.
    Disjoint(MarginDiag),
}

/// **Why the one-sided door made no claim**.
#[derive(Clone, Debug)]
pub enum OnSideRefused {
    /// How far the range reaches off the side lies in the band.
    InBand(Indeterminate),
    /// The range reaches past the band off the side. It is a bound, so it
    /// shows no point there: only a [`SomeNonzero`] does.
    NotProved(MarginDiag),
    /// The reach holds no cover.
    NoRegion,
    /// The carrier's stand-off has no range from a cover.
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
    /// [`AllOnSide`].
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
/// range it decided, and an `AllOnSide` the floor and the floor's margin
/// that door returned.
///
/// # Errors
///
/// [`AllRefused`]: a reach with no cover, a carrier with no range, or a
/// range in the band.
pub fn all_points_as<N: Names, T: Decide>(
    reach: &Arc<Reach<T>>,
    against: &Surface<T>,
    names: [N; 2],
    band: Band,
) -> Result<All<T>, AllRefused> {
    let cover = reach.region().ok_or(AllRefused::NoRegion)?.held();
    let range = cover.stand_off_range(against).ok_or(AllRefused::NoBound)?;
    decided_over(reach, against, range, names, band)
}

/// **The All door where a known point may answer in its place**: as
/// [`all_points_as`], and a range in the band leaves nothing on the record
/// where a point known on `reach` stands past the band ([`known_off_as`],
/// under `known`). That `reach` is not Zero rests on the point then, which
/// the caller reads for itself.
///
/// # Errors
///
/// As [`all_points_as`].
pub fn all_points_unless_known_as<N: Names, T: Decide>(
    reach: &Arc<Reach<T>>,
    against: &Surface<T>,
    (names, known): ([N; 2], N),
    band: Band,
) -> Result<All<T>, AllRefused> {
    step(
        "a point known on the reach that stands past the band",
        || all_points_as(reach, against, names, band),
        |read| {
            matches!(read, Err(AllRefused::InBand(_)))
                && known_off_as(reach, against, known, band).next().is_some()
        },
    )
}

/// **The one-sided door**: whether every point of `reach` stands off
/// `against` on `side` or Zero, by the end of its cover's range
/// ([`Cover::stand_off_range`]) farthest off that side, decided as `name`
/// at `band`: the claim where that end is Zero or on the side.
///
/// # Errors
///
/// [`OnSideRefused`]: a reach with no cover, a carrier with no range, or
/// a range that reaches off the side by more than the band's zero.
pub fn all_points_on_side_as<N: Names, T: Decide>(
    reach: &Arc<Reach<T>>,
    against: &Surface<T>,
    side: NonzeroSign,
    name: N,
    band: Band,
) -> Result<AllOnSideOrZero<T>, OnSideRefused> {
    let cover = reach.region().ok_or(OnSideRefused::NoRegion)?.held();
    let (lo, hi) = cover
        .stand_off_range(against)
        .ok_or(OnSideRefused::NoBound)?;
    let least = match side {
        NonzeroSign::Positive => lo,
        NonzeroSign::Negative => -hi,
    };
    let decided = decide_reported(name, Margin::of(readable(least)), band)
        .map_err(|e| OnSideRefused::InBand(N::erase(e)))?;
    match decided.sign {
        Sign::Zero | Sign::Positive => Ok(AllOnSideOrZero {
            reach: Arc::clone(reach),
            against: against.clone(),
            band,
            side,
        }),
        Sign::Negative => Err(OnSideRefused::NotProved(decided.margin)),
    }
}

/// **The All door over two carriers**: [`all_points_as`] for a reach on
/// `on`, held against `against`, its range the cover's own met with the
/// tilt's ([`Tilt::between`]); either alone where the other reads none.
/// Two that meet are decided over their common part, and two that miss by
/// a gap the band decides Zero over that gap. Two that miss past the
/// band are refused ([`AllRefused::Disjoint`]), and by a gap in it
/// undecided ([`AllRefused::MissInBand`]).
///
/// # Errors
///
/// [`AllRefused`]: a reach with no cover, neither bound, two bounds that
/// miss past the band or in it, or a range in the band.
pub fn all_points_between<N: Names, T: Decide>(
    reach: &Arc<Reach<T>>,
    on: &Surface<T>,
    against: &Surface<T>,
    names: [N; 2],
    band: Band,
) -> Result<All<T>, AllRefused> {
    let cover = reach.region().ok_or(AllRefused::NoRegion)?.held();
    let own = cover.stand_off_range(against);
    let tilted = Tilt::between(on, against, reach).map(|tilt| tilt.range_over(cover));
    let range = match (own, tilted) {
        (Some(own), Some(tilted)) => met(own, tilted, band)?,
        (Some(range), None) | (None, Some(range)) => range,
        (None, None) => return Err(AllRefused::NoBound),
    };
    decided_over(reach, against, range, names, band)
}

/// **Two bounds on one range, met**: what lies between their two inner
/// ends, the greater of the lower ends and the lesser of the upper. Where
/// the bounds meet that is their common part. Where they miss by a Zero,
/// each being a bound, the miss is rounding and the truth lies between the
/// two ends. How far they miss, zero where they meet, is decided every
/// time ([`ClaimRead::BoundsMeet`]), and no order of two ends is asked, so
/// every scalar takes one route.
fn met<T: Decide>(
    (lo1, hi1): (T, T),
    (lo2, hi2): (T, T),
    band: Band,
) -> Result<(T, T), AllRefused> {
    let (lo, hi) = (lo1.max(lo2), hi1.min(hi2));
    let miss = Margin::of((lo - hi).max(T::zero()));
    let decided = decide_reported(ClaimRead::BoundsMeet, miss, band)
        .map_err(|e| AllRefused::MissInBand(e.erased()))?;
    match decided.sign {
        Sign::Zero => Ok((lo.min(hi), lo.max(hi))),
        Sign::Positive | Sign::Negative => Err(AllRefused::Disjoint(decided.margin)),
    }
}

/// The All door's decision over `range`, a bound on every point's
/// stand-off from `against` over `reach`.
fn decided_over<N: Names, T: Decide>(
    reach: &Arc<Reach<T>>,
    against: &Surface<T>,
    range: (T, T),
    names: [N; 2],
    band: Band,
) -> Result<All<T>, AllRefused> {
    let decided = decide_across_ends(names, (readable(range.0), readable(range.1)), band)
        .map_err(|e| AllRefused::InBand(N::erase(e)))?;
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
    Ok(All::Nonzero(AllOnSide {
        reach,
        against,
        band,
        range,
        side,
        floor: near.abs(),
        margin,
    }))
}

/// **A stand-off as a claim door reads it**: itself where it is
/// finite, else its residual `x − x`, which is poison
/// ([`geom_core::ladder::decided`]'s rule), so a datum at ±∞ is refused
/// as a limit rather than read as a maximally definite answer.
fn readable<T: Real>(x: T) -> T {
    if geom_core::is_finite_length(x) {
        x
    } else {
        let residual = x;
        x - residual
    }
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

impl<T: Real> AllOnSide<T> {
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
            margin: self.margin,
        })
    }
}

impl<T: Decide> AllOnSide<T> {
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

    /// The margin the point's stand-off stood past the band at.
    #[must_use]
    pub fn margin(&self) -> MarginDiag {
        self.margin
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
pub fn some_point_as<N: Names, T: Decide>(
    reach: &Reach<T>,
    point: KnownPoint<T>,
    against: &Surface<T>,
    name: N,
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
    let decided = decide_reported(name, Margin::of(readable(value)), band)
        .map_err(|e| SomeRefused::InBand(N::erase(e)))?;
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
        margin: decided.margin,
    })
}

/// **The points known on `reach` that stand past the band from `against`**,
/// each a claim of the Some door ([`some_point_as`]), in the order that the
/// reach lists them. A point that makes no claim, Zero or in band, leaves
/// nothing on the record: an answer that two differ rests on the one that
/// does. A caller that refuses for want of one reads what it refuses on.
pub fn known_off_as<'a, N: Names + 'a, T: Decide>(
    reach: &'a Reach<T>,
    against: &'a Surface<T>,
    name: N,
    band: Band,
) -> impl Iterator<Item = SomeNonzero<T>> + 'a {
    reach.known().iter().filter_map(move |&point| {
        step(
            "a known point that stands past the band, or what the caller reads without one",
            || some_point_as(reach, point, against, name, band).ok(),
            Option::is_none,
        )
    })
}

pub mod edge;

#[cfg(test)]
mod rows;
