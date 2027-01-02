//! **The one reading door for a projection run** (DESIGN
//! `[tolerance.recourse]` (iv); `geom::projection_policy`, "What a run
//! hands back").
//!
//! `geom`'s projectors hold no tolerance: a run stops on its own
//! progress and hands back its best iterate with two residuals, the
//! distance and the residual along the curve or surface ([`Along`]).
//! What the iterate is gets read here, at the caller's band and under
//! its decision name:
//!
//! - [`foot`]: a **foot** where every free parameter's along-residual
//!   decides zero, and every parameter at an end of its domain reads the
//!   distance not falling into the domain (zero or negative). Which
//!   stop ended the run does not enter: a repeat or the budget can end
//!   at a foot, and a zero step can pin an edge where the distance still
//!   falls along it.
//! - [`foot_on`]: a foot that also decides its distance zero, the
//!   reading a caller that cuts at the parameter needs: it puts the
//!   foot within the band of the point in space. A caller that cuts
//!   holds a [`FootOn`]; one that seeds from the parameter holds a
//!   [`Foot`].
//!
//! Anything else is the run's own refusal, handed back whole: its stop
//! and its best iterate, whose distance bounds the point's distance
//! from the curve or surface above and nothing tighter, read by (iv)
//! at the value it stopped at, never a definite miss. A run whose
//! iterate stands within the band of the point is a foot on that alone:
//! `|r_tan| ≤ |r|`, so its along-residual is within the band too, and
//! the door reads it so even where a vanishing speed leaves the quotient
//! undefined.

use geom::{
    Along, Projection2, Projection3, ProjectionRun2, ProjectionRun3, ProjectionStop,
    SurfaceProjection, SurfaceProjectionRun,
};
use geom_core::decision::Names;
use geom_core::{Band, Decide, Margin, Sign};

/// A run's best iterate as the door reads it: its distance and its
/// residual along each parameter.
pub trait Iterate {
    /// The consumer's scalar.
    type Scalar: Decide;
    /// The distance from the query point, formed locally.
    fn distance(&self) -> &Self::Scalar;
    /// The residual along each parameter.
    fn along(&self) -> &[Along<Self::Scalar>];
}

/// A projection run as the door reads it.
pub trait Run {
    /// Its best iterate's type.
    type Iterate: Iterate;
    /// What stopped it.
    fn stop(&self) -> ProjectionStop;
    /// Its best iterate, if it held one.
    fn best(&self) -> Option<&Self::Iterate>;
}

macro_rules! curve_iterate {
    ($Projection:ident, $Run:ident) => {
        impl<T: Decide> Iterate for $Projection<T> {
            type Scalar = T;
            fn distance(&self) -> &T {
                &self.distance
            }
            fn along(&self) -> &[Along<T>] {
                core::slice::from_ref(&self.along)
            }
        }
        impl<T: Decide> Run for $Run<T> {
            type Iterate = $Projection<T>;
            fn stop(&self) -> ProjectionStop {
                self.stop
            }
            fn best(&self) -> Option<&$Projection<T>> {
                self.best.as_ref()
            }
        }
    };
}
curve_iterate!(Projection2, ProjectionRun2);
curve_iterate!(Projection3, ProjectionRun3);

impl<T: Decide> Iterate for SurfaceProjection<T> {
    type Scalar = T;
    fn distance(&self) -> &T {
        &self.distance
    }
    fn along(&self) -> &[Along<T>] {
        &self.along
    }
}

impl<T: Decide> Run for SurfaceProjectionRun<T> {
    type Iterate = SurfaceProjection<T>;
    fn stop(&self) -> ProjectionStop {
        self.stop
    }
    fn best(&self) -> Option<&SurfaceProjection<T>> {
        self.best.as_ref()
    }
}

/// **A foot** (module docs): a run's best iterate whose along-residuals
/// read as a foot's at the caller's band.
#[derive(Clone, Copy, Debug)]
pub struct Foot<I>(I);

/// **A foot on the point** (module docs): a [`Foot`] whose distance
/// also decides zero at the caller's band.
#[derive(Clone, Copy, Debug)]
pub struct FootOn<I>(I);

impl<I> Foot<I> {
    /// The iterate read as a foot.
    pub fn iterate(&self) -> &I {
        &self.0
    }
    /// The iterate, by value.
    pub fn into_iterate(self) -> I {
        self.0
    }
}

impl<I> FootOn<I> {
    /// The iterate read as a foot on the point.
    pub fn iterate(&self) -> &I {
        &self.0
    }
    /// The iterate, by value.
    pub fn into_iterate(self) -> I {
        self.0
    }
}

/// How `value` reads at `band`, under `row`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// It decides, with this sign.
    Decides(Sign),
    /// It is a number inside the band, which the band leaves undecided.
    InBand,
    /// It is no number the band can read (a `NaN`, a poisoned margin).
    Unreadable,
}

/// `value` read at `band`, under `row`: the one decision this door takes.
fn reading<N: Names, T: Decide>(row: N, value: T, band: Band) -> Reading {
    match crate::dihedral::decide_reported(row, Margin::of(value), band) {
        Ok(decided) => Reading::Decides(decided.sign),
        Err(cause) => {
            if N::erase(cause).margin.is_invalid() {
                Reading::Unreadable
            } else {
                Reading::InBand
            }
        }
    }
}

/// Whether `value` decides with a sign in `signs` at `band`, under `row`.
fn reads<N: Names, T: Decide>(row: N, value: T, band: Band, signs: &[Sign]) -> bool {
    matches!(reading(row, value, band), Reading::Decides(sign) if signs.contains(&sign))
}

/// Whether `distance` decides within the band's zero, under `row`.
pub(crate) fn stopped_within<N: Names, T: Decide>(row: N, distance: T, band: Band) -> bool {
    reads(row, distance, band, &[Sign::Zero])
}

/// How a distance that is not zero to the band stands to it
/// ([`stopped_off`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Off {
    /// Past the band: a miss.
    Past,
    /// Inside it: no miss, and none ruled out.
    InBand,
}

/// How `distance` stands off zero at `band`, under `row`: `None` where it
/// decides zero, and where the band cannot read it.
pub(crate) fn stopped_off<N: Names, T: Decide>(row: N, distance: T, band: Band) -> Option<Off> {
    match reading(row, distance, band) {
        Reading::Decides(Sign::Positive) => Some(Off::Past),
        Reading::InBand => Some(Off::InBand),
        Reading::Decides(_) | Reading::Unreadable => None,
    }
}

/// Whether `iterate` reads as a foot (module docs): its distance
/// decides zero, which bounds every residual along it (`|r_tan| ≤ |r|`,
/// whatever a vanishing speed makes of the quotient), or else every
/// along-residual reads as a foot's.
fn stationary<N: Names, I: Iterate>(iterate: &I, band: Band, row: N) -> bool {
    stopped_within(row, *iterate.distance(), band)
        || iterate.along().iter().all(|along| match along {
            Along::Free(r) => reads(row, *r, band, &[Sign::Zero]),
            Along::Edge(_) if geom::projection_mutant("edge-unsigned") => true,
            Along::Edge(fall) => reads(row, *fall, band, &[Sign::Zero, Sign::Negative]),
        })
}

/// `run` read at `band` under `row`: its best iterate as a [`Foot`]
/// (module docs).
///
/// # Errors
///
/// `run` itself, its own refusal, where it held no iterate or its best
/// iterate does not read as a foot.
pub fn foot<N: Names, R: Run>(run: R, band: Band, row: N) -> Result<Foot<R::Iterate>, R>
where
    R::Iterate: Clone,
{
    let repeat = run.stop() == ProjectionStop::Repeat && geom::projection_mutant("repeat-settles");
    match run.best() {
        Some(best) if repeat || stationary(best, band, row) => Ok(Foot(best.clone())),
        _ => Err(run),
    }
}

/// Whether `iterate`, pressed against a side of its domain, reads as a
/// foot there ([`foot_pressed`]): some parameter is at an end of its
/// domain, every free parameter's along-residual decides zero, and every
/// end's fall decides zero or negative (out of the domain) or is a number
/// inside the band. A fall that decides positive (into the domain), or
/// that the band cannot read at all (a `NaN`), refuses.
fn pressed<N: Names, I: Iterate>(iterate: &I, band: Band, row: N) -> bool {
    let along = iterate.along();
    along.iter().any(|along| matches!(along, Along::Edge(_)))
        && along.iter().all(|along| match along {
            Along::Free(r) => reads(row, *r, band, &[Sign::Zero]),
            Along::Edge(fall) => matches!(
                reading(row, *fall, band),
                Reading::Decides(Sign::Zero | Sign::Negative) | Reading::InBand
            ),
        })
}

/// A projection's `run` read at `band` under `row` as a [`Foot`]
/// ([`foot`]) that stands for how far the surface is: one off the point
/// only where the surface was read for a nearer
/// ([`SurfaceProjectionRun::nearest`]). A far foot of a run that wasn't
/// says nothing of the surface, and is no foot here.
///
/// # Errors
///
/// As [`foot`].
pub fn nearest_foot<N: Names, T: Decide>(
    run: SurfaceProjectionRun<T>,
    band: Band,
    row: N,
) -> Result<Foot<SurfaceProjection<T>>, SurfaceProjectionRun<T>> {
    match run.best {
        Some(best) if !run.nearest && !stopped_within(row, best.distance, band) => Err(run),
        _ => foot(run, band, row),
    }
}

/// `run` read at `band` under `row` as a [`Foot`], an end's fall the band
/// leaves undecided read as pressed against that end: [`foot`], and
/// besides it a best iterate at an end of its domain whose free
/// residuals decide zero and whose falls each decide zero or negative or
/// lie inside the band; a fall the band cannot read refuses. The
/// reading an inversion of a point the caller holds within the band of
/// the surface takes (`carrier_image`'s path and cells, the chart foot):
/// a foot on a side whose distance falls out of the domain by less than
/// the band's escalation is still that side's foot, where [`foot`]
/// leaves it unread.
///
/// # Errors
///
/// As [`foot`].
pub fn foot_pressed<N: Names, R: Run>(run: R, band: Band, row: N) -> Result<Foot<R::Iterate>, R>
where
    R::Iterate: Clone,
{
    match run.best() {
        Some(best) if pressed(best, band, row) => Ok(Foot(best.clone())),
        _ => foot(run, band, row),
    }
}

/// `run` read at `band` under `row`: its best iterate as a [`FootOn`]
/// the point (module docs).
///
/// # Errors
///
/// `run` itself where it held no iterate, or its best iterate does not
/// read as a foot, or its distance does not decide zero.
pub fn foot_on<N: Names, R: Run>(run: R, band: Band, row: N) -> Result<FootOn<R::Iterate>, R>
where
    R::Iterate: Clone,
{
    match run.best() {
        Some(best)
            if stationary(best, band, row) && stopped_within(row, *best.distance(), band) =>
        {
            Ok(FootOn(best.clone()))
        }
        _ => Err(run),
    }
}

/// `run`'s best iterate's distance as the `f64` a refusal reports
/// (diagnostic: NaN where the run held no iterate, or where the scalar
/// is wider than a point).
pub fn best_distance<R: Run>(run: &R) -> f64 {
    run.best().map_or(f64::NAN, |best| {
        geom_core::spline::SpanLocate::value_channel(*best.distance())
    })
}
