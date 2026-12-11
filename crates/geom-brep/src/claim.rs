//! **The three claims about a point's stand-off over a consumed extent**
//! (`crates/geom-core/README.md`, "Float rounding", the consumed-extent
//! bullet): [`AllZero`], [`AllNonzero`] and [`SomeNonzero`], each a type
//! that holds what proves it, made by two doors and nothing else.
//!
//! A point's *stand-off* is its signed distance from what the extent is
//! held against ([`Against`]): a surface carrier, or a line held with a
//! normal. The extent is a [`Reach`] that holds its region (a
//! [`Reach::Region`] or a [`Reach::Ball`]); a reach that holds only a
//! length a caller measured holds no region, and no door serves it.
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
//! cover lies where the claim's bound was proved; a [`SomeNonzero`]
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

use geom::cover::{Around, Core, Cover, Site};
use geom::{Line, Surface};
use geom_core::k_stats::{decide_across_reported, decide_reported};
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, NonzeroSign, Point3, Real, Sign};
use geom_core::{UnitVec3, Vec3};

use crate::extent::{KnownPoint, Reach, same_point};

/// **What the extent's points are held against**: the function a claim
/// is about is a point's signed distance from it.
#[derive(Clone, Copy, Debug)]
pub enum Against<'a, T: Real> {
    /// A surface carrier. Signed on a plane (along its frame's axis), a
    /// sphere, a cylinder, a ring torus (each positive outside) and a
    /// cone (positive off the axis past its nappes, either nappe);
    /// unsigned on a spindle sheet and on a spline, whose point reads
    /// are bounds from below and whose covers give the All door no range.
    Surface(&'a Surface<T>),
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

/// **A read of a region that a bound over it is built from**: the range
/// of `x·dir`, or of the distance from a point, a line or a circle.
#[derive(Clone, Copy, Debug)]
enum Read<T: Real> {
    Along(Vec3<T>),
    FromPoint(Point3<T>),
    FromLine(Line<T>),
    AboutCircle(Core<T>),
}

/// The set an All claim's bound was proved on: every point whose reads
/// lie in these ranges.
type Proof<T> = Vec<(Read<T>, (T, T))>;

/// **A reach as the region it holds**: a cover, or a ball; `None` for a
/// reach that holds only a measured length.
#[derive(Clone, Copy)]
enum Held<'a, T: Real> {
    Cover(&'a Cover<T>),
    Ball(Point3<T>, T),
}

impl<'a, T: Real> Held<'a, T> {
    fn of(reach: &'a Reach<T>) -> Option<Self> {
        match reach {
            Reach::Region(region) => Some(Self::Cover(region.cover())),
            Reach::Ball(ball) => Some(Self::Ball(ball.center(), ball.radius())),
            Reach::Measured { .. } | Reach::Face { .. } => None,
        }
    }

    /// The range of `read` over the region, never inside the true one.
    fn read(self, read: Read<T>) -> (T, T) {
        let about = |d: T, r: T| ((d - r).max(T::zero()), d + r);
        match (self, read) {
            (Self::Cover(c), Read::Along(dir)) => c.range_along(dir),
            (Self::Cover(c), Read::FromPoint(p)) => c.distance_range(&Site::Point(p)),
            (Self::Cover(c), Read::FromLine(l)) => c.distance_range(&Site::Line(l)),
            (Self::Cover(c), Read::AboutCircle(core)) => c.range_about(&Around::Circle(core)),
            (Self::Ball(o, r), Read::Along(dir)) => {
                let at = (o - Point3::origin()).dot(dir);
                let half = r * dir.norm();
                (at - half, at + half)
            }
            (Self::Ball(o, r), Read::FromPoint(p)) => about((o - p).norm(), r),
            (Self::Ball(o, r), Read::FromLine(l)) => about(l.distance(o), r),
            (Self::Ball(o, r), Read::AboutCircle(core)) => {
                let (t, rho) = core.axis.height_and_distance(o);
                about(((rho - core.radius.abs()).powi(2) + t.powi(2)).sqrt(), r)
            }
        }
    }

    /// The middle of the region: its ball's centre.
    fn middle(self) -> Point3<T> {
        match self {
            Self::Cover(c) => c.ball().0,
            Self::Ball(o, _) => o,
        }
    }
}

/// `[lo, hi]` holds `[a, b]`, read exactly; not where either end is
/// unreadable.
fn holds<T: Decide>((lo, hi): (T, T), (a, b): (T, T)) -> bool {
    not_below(a - lo) && not_below(hi - b)
}

/// `x` reads zero or more, exactly.
fn not_below<T: Decide>(x: T) -> bool {
    x.sign_within(Band::rounding())
        .is_ok_and(|d| d.sign != Sign::Negative)
}

/// The least and greatest of `|x|` over `[lo, hi]`.
fn magnitude_range<T: Real>((lo, hi): (T, T)) -> (T, T) {
    let least = lo.max(T::zero()) + (T::zero() - hi).max(T::zero());
    (least, lo.abs().max(hi.abs()))
}

/// **The cover's own range of the stand-off against `against`**, with
/// the reads it was built from; `None` where the carrier's stand-off has
/// no range from these reads (a spindle sheet, a spline).
fn range_of<T: Real>(held: Held<'_, T>, against: Against<'_, T>) -> Option<((T, T), Proof<T>)> {
    let shift = |(lo, hi): (T, T), by: T| (lo - by, hi - by);
    let along = |dir: Vec3<T>, at: Point3<T>| {
        let read = Read::Along(dir);
        let range = held.read(read);
        (
            shift(range, (at - Point3::origin()).dot(dir)),
            vec![(read, range)],
        )
    };
    let from = |read: Read<T>, radius: T| {
        let range = held.read(read);
        (shift(range, radius), vec![(read, range)])
    };
    Some(match against {
        Against::Line { line, normal } => {
            let across = normal.get().cross(line.dir.get());
            let across = across * (T::one() / across.norm());
            along(across, line.origin)
        }
        Against::Surface(surface) => match *surface {
            Surface::Plane { frame } => along(frame.axis_unit().get(), frame.origin()),
            Surface::Sphere { frame, radius } => {
                from(Read::FromPoint(frame.origin()), radius.get())
            }
            Surface::Cylinder { frame, radius } => from(
                Read::FromLine(Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                }),
                radius.get(),
            ),
            Surface::Torus { frame, ring } => from(
                Read::AboutCircle(Core {
                    axis: Line {
                        origin: frame.origin(),
                        dir: frame.axis_unit(),
                    },
                    radius: ring.major_radius(),
                }),
                ring.minor_radius(),
            ),
            Surface::Cone { frame, half_angle } => {
                let axis = Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                };
                let (rho_read, h_read) = (Read::FromLine(axis), Read::Along(axis.dir.get()));
                let (rho, h) = (held.read(rho_read), held.read(h_read));
                let height = shift(h, (axis.origin - Point3::origin()).dot(axis.dir.get()));
                let (h_least, h_most) = magnitude_range(height);
                let (sin, cos) = half_angle.get().sin_cos();
                (
                    (rho.0 * cos - h_most * sin, rho.1 * cos - h_least * sin),
                    vec![(rho_read, rho), (h_read, h)],
                )
            }
            Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => return None,
        },
    })
}

/// **A point's stand-off from `against`**: its signed distance, or, for
/// a spindle sheet or a spline, a bound from below on its distance
/// (`signed` false).
fn stand_off<T: Real>(against: Against<'_, T>, p: Point3<T>) -> Option<(T, bool)> {
    Some(match against {
        Against::Line { line, normal } => {
            let across = normal.get().cross(line.dir.get());
            ((p - line.origin).dot(across) / across.norm(), true)
        }
        Against::Surface(surface) => match *surface {
            Surface::Plane { .. }
            | Surface::Sphere { .. }
            | Surface::Cylinder { .. }
            | Surface::Torus { .. } => (
                crate::curve_face::carrier_distance::distance(surface, p)?.0,
                true,
            ),
            Surface::Cone { frame, half_angle } => {
                let axis = Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                };
                let (h, rho) = axis.height_and_distance(p);
                let (sin, cos) = half_angle.get().sin_cos();
                (rho * cos - h.abs() * sin, true)
            }
            Surface::Spindle { frame, sheet } => {
                let axis = Line {
                    origin: frame.origin(),
                    dir: frame.axis_unit(),
                };
                let (h, rho) = axis.height_and_distance(p);
                let (major, minor) = (sheet.major_radius(), sheet.minor_radius());
                (geom::sheet_distance(major, minor, rho, h), false)
            }
            Surface::Nurbs(_) | Surface::Approx(_) => {
                let cover = surface.cover().ok()?;
                (cover.distance_range(&Site::Point(p)).0, false)
            }
        },
    })
}

/// **Every point's stand-off is Zero over the reach**: proved by a bound
/// from above over its cover, decided Zero. Holds its reach, the margin
/// that decided it, and the set its bound was proved on.
#[derive(Clone, Debug)]
pub struct AllZero<T: Real> {
    reach: Arc<Reach<T>>,
    margin: MarginDiag,
    bound: Bound,
    proof: Proof<T>,
}

/// **Every point's stand-off is past the band on one side over the
/// reach**: proved by a bound from below over its cover, decided past
/// it. Holds its reach, the margin that decided it, its side, the floor
/// (the bound from below on every point's distance), and the set its
/// bound was proved on.
#[derive(Clone, Debug)]
pub struct AllNonzero<T: Real> {
    reach: Arc<Reach<T>>,
    margin: MarginDiag,
    side: NonzeroSign,
    floor: T,
    bound: Bound,
    proof: Proof<T>,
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
    /// point holds at this band. Read in band, as the band's own
    /// refusal of the far row or the floor.
    InBand(Indeterminate),
    /// The reach holds a length a caller measured, not a region.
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
/// The bound is the cover's own range of the stand-off, and, where
/// `tilt` is handed, the tilt bound beside it: the datum `tilt` reads at
/// the site the reach picks, plus the tilt times the cover's far
/// distance from that site. Where both are read the interval is their
/// intersection, each holding over every point of the cover.
///
/// # Errors
///
/// [`AllRefused`]: a reach with no region, no bound over the carrier, or
/// a bound in the band.
pub fn all<T: Decide>(
    reach: &Arc<Reach<T>>,
    against: Against<'_, T>,
    tilt: Option<Tilt<'_, T>>,
    names: [&'static str; 2],
    band: Band,
) -> Result<All<T>, AllRefused> {
    let held = Held::of(reach).ok_or(AllRefused::NoRegion)?;
    let (interval, bound, proof) =
        bounded(reach, held, range_of(held, against), tilt).ok_or(AllRefused::NoBound)?;
    decided(reach, interval, bound, proof, names, band)
}

/// The interval the two bounds leave, which set its ends, and the reads
/// it holds over.
fn bounded<T: Decide>(
    reach: &Reach<T>,
    held: Held<'_, T>,
    range: Option<((T, T), Proof<T>)>,
    tilt: Option<Tilt<'_, T>>,
) -> Option<((T, T), Bound, Proof<T>)> {
    let tilted = tilt.map(|tilt| {
        let site = match tilt.at {
            DatumAt::Middle => held.middle(),
            DatumAt::Along(axis) => reach.foot_on(axis),
            DatumAt::Fixed(p) => p,
        };
        let (datum, rate) = (tilt.read)(site);
        let read = Read::FromPoint(site);
        let reach_from = held.read(read);
        let half = rate.abs() * reach_from.1;
        ((datum - half, datum + half), vec![(read, reach_from)])
    });
    match (range, tilted) {
        (None, None) => None,
        (Some((r, proof)), None) => Some((r, Bound::Range, proof)),
        (None, Some((t, proof))) => Some((t, Bound::Tilt, proof)),
        (Some((r, mut proof)), Some((t, tp))) => {
            proof.extend(tp);
            let lo = r.0.max(t.0);
            let hi = r.1.min(t.1);
            let bound = match (holds(t, r), holds(r, t)) {
                (true, _) => Bound::Range,
                (false, true) => Bound::Tilt,
                (false, false) => Bound::Both,
            };
            Some(((lo, hi), bound, proof))
        }
    }
}

/// The claim `interval` proves over `reach`, decided at `band`.
fn decided<T: Decide>(
    reach: &Arc<Reach<T>>,
    (lo, hi): (T, T),
    bound: Bound,
    proof: Proof<T>,
    names: [&'static str; 2],
    band: Band,
) -> Result<All<T>, AllRefused> {
    let half = T::from_f64(0.5);
    let (datum, swing) = ((lo + hi) * half, (hi - lo) * half);
    let (sign, margin) =
        decide_across_reported(names, datum, swing, band).map_err(AllRefused::InBand)?;
    let reach = Arc::clone(reach);
    Ok(match sign {
        Sign::Zero => All::Zero(AllZero {
            reach,
            margin,
            bound,
            proof,
        }),
        Sign::Positive | Sign::Negative => All::Nonzero(AllNonzero {
            reach,
            margin,
            side: if sign == Sign::Positive {
                NonzeroSign::Positive
            } else {
                NonzeroSign::Negative
            },
            floor: magnitude_range((lo, hi)).0,
            bound,
            proof,
        }),
    })
}

/// Whether `part`'s region lies where `proof` was proved: each of its
/// reads within the claim's.
fn proved_over<T: Decide>(proof: &Proof<T>, part: &Reach<T>) -> bool {
    Held::of(part).is_some_and(|held| {
        proof
            .iter()
            .all(|&(read, range)| holds(range, held.read(read)))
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
    /// claim's bound was proved; `None` otherwise, or where `part` holds
    /// no region.
    #[must_use]
    pub fn over(&self, part: &Arc<Reach<T>>) -> Option<Self> {
        proved_over(&self.proof, part).then(|| Self {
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
        proved_over(&self.proof, part).then(|| Self {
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
    against: Against<'_, T>,
    name: &'static str,
    band: Band,
) -> Result<SomeNonzero<T>, SomeRefused> {
    if !listed(reach, point) {
        return Err(SomeRefused::NotKnown);
    }
    let (value, signed) = stand_off(against, point.point()).ok_or(SomeRefused::NoDistance)?;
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

/// **Every point known on `reach` read through the Some door**
/// ([`some`]), keeping the farthest past the band on each side.
#[must_use]
pub fn farthest<T: Decide>(
    reach: &Reach<T>,
    against: Against<'_, T>,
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
        if slot.is_none_or(|kept| !not_below(kept.floor - claim.floor)) {
            *slot = Some(claim);
        }
    }
    out
}

#[cfg(test)]
mod rows;
