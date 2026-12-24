//! **The band of a blend with no closed form, fitted and certified**
//! (`crates/geom-brep/README.md` C8, O2, O3; `crates/sweep/README.md`,
//! "What a blend means").
//!
//! The band is described by [`geom::BlendDescription`]: two supports, a
//! side of each, one length, and which branch. This module fits a spline
//! to it and proves that the fit is within ε of it.
//!
//! - [`fit_blend_spec`] fits, over a stretch of the band that the caller
//!   names ([`SpineStretch`]).
//! - [`certify_blend`] derives the certificate from the description and
//!   the fit alone, so a certificate can be derived again at rest by the
//!   routine that first made it (O5). It is reached through
//!   [`crate::offset_fit::certify_offset_over`], the one certifier of an
//!   approximating surface.
//!
//! **Both take the blend's existence as given.** Whether the edge grows
//! into this band, and whether the band folds on the way, is asked of the
//! inputs before anything is fitted (C8). What is proved here is about
//! the band that the description names.

use geom::curves::fit::FitError;
use geom::{BlendDescription, SurfaceKind};
use geom_core::descent::{Descent, Stop};
use geom_core::spline::{Built, SplineError};
use geom_core::work::{Allowed, Cap, Counted, Counter};
use geom_core::{BandError, KERNEL_LIMIT_RECOURSE, NOT_YET_ENDING, Point3, Real, Tol, Vec3};
use std::sync::Arc;

use crate::offset_fit::{BestBound, bisect, mark};
use crate::ssi::residual::ImplicitForm;
use certificate::measure;
use spine::{Band, Guide};

mod certificate;
#[cfg(test)]
mod rows;
mod spine;
mod support;

/// **The stretch of a band to fit**, by its spine: the ball's centres,
/// or the edge of a chamfer. The points are proposals, and each is moved
/// onto the spine before it is read.
#[derive(Clone, Copy, Debug)]
pub struct SpineStretch<T: Real> {
    /// Where the band begins, at the least `u`.
    pub start: Point3<T>,
    /// Which way `u` runs from there.
    pub along: Vec3<T>,
    /// Where it ends.
    pub end: StretchEnd<T>,
}

/// Where a [`SpineStretch`] ends.
#[derive(Clone, Copy, Debug)]
pub enum StretchEnd<T: Real> {
    /// Where it began, once round a closed spine. The fit's first and
    /// last sections are the same control points, and its derivatives
    /// agree across them.
    Closes,
    /// At this point.
    At(Point3<T>),
}

/// A claim of the certificate that is no distance ([`certificate`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendLimb {
    /// The spine found again is beside the described one.
    Spine,
    /// Each boundary row is beside a foot.
    Feet,
    /// Each section runs from one foot to the other, on the sides
    /// described.
    Cover,
    /// The spine goes one way and at most once round.
    Turn,
    /// It is the branch through the description's witness.
    Branch,
}

impl BlendLimb {
    /// What would be so if the claim failed, as a clause about the
    /// surface.
    fn fault(self) -> &'static str {
        match self {
            Self::Spine => "its spine leaves the one that its supports determine",
            Self::Feet => "its boundary leaves the curve where the blend meets its support",
            Self::Cover => "its section does not run from one support to the other",
            Self::Turn => "it does not run once along the blend",
            Self::Branch => "it is another branch of the blend than the one described",
        }
    }
}

/// The recourse of a stored band that does not certify.
pub const BLEND_REFIT_RECOURSE: &str = "Recourse: make the blend again at this tolerance";

/// A typed refusal of the blend's fit and of its certificate.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
    feature = "test-support",
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(BlendFitErrorKind), derive(strum::EnumIter), doc(hidden))
)]
pub enum BlendFitError {
    /// The length is not a finite positive number.
    Length {
        /// The length as described, in metres.
        length: f64,
    },
    /// A support of a kind this fit does not serve.
    Support {
        /// Which support.
        support: usize,
        /// Its kind.
        kind: SurfaceKind,
    },
    /// The length does not fit the support's roundness: a ball inside a
    /// cylinder or a sphere no larger than it, or a setback so long that
    /// it has no first foot on one.
    NoRoom {
        /// Which support.
        support: usize,
        /// The support's radius, in metres.
        radius: f64,
        /// The blend's length, in metres.
        length: f64,
    },
    /// The spine could not be followed from the stretch's start to its
    /// end.
    SpineLost {
        /// The last point it was followed to, in metres.
        at: [f64; 3],
    },
    /// The interpolation refused samples that the fit itself chose.
    Fit(FitError),
    /// The fitted knots and points make no spline.
    Structure(Built<SplineError>),
    /// The stored fit has not the shape of a band's: the degree and the
    /// weights across it that a section of this form has, or the window
    /// that is its own chart.
    NotABand,
    /// The spine could not be found again from the stored fit.
    SpineUnfound {
        /// The parameter along the band.
        u: f64,
    },
    /// The proved bound is not within the tolerance. It is an upper
    /// bound, and so no measured miss.
    Bound {
        /// The bound, in metres. Not necessarily finite.
        bound: f64,
        /// The tolerance, in metres.
        tolerance: f64,
    },
    /// A claim that is no distance is not proved.
    Unproved {
        /// Which claim.
        limb: BlendLimb,
    },
    /// The next round of the fit would have carried more stations than
    /// its cap, or more in total than its budget.
    WallReached {
        /// The most stations a fit may have, or the most that all its
        /// rounds may have between them.
        limit: usize,
        /// The tolerance it had to reach, in metres.
        tolerance: f64,
        /// The smallest bound any round reached, if one was finite.
        best: Option<BestBound>,
    },
    /// Two rounds in a row did not lower the bound.
    RefinementStalled {
        /// The tolerance it had to reach, in metres.
        tolerance: f64,
        /// The smallest bound any round reached, if one was finite.
        best: Option<BestBound>,
    },
    /// The run's tolerance forms no band.
    Band(BandError),
}

impl From<FitError> for BlendFitError {
    fn from(e: FitError) -> Self {
        Self::Fit(e)
    }
}

impl core::fmt::Display for BlendFitError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let best = |f: &mut core::fmt::Formatter<'_>, best: &Option<BestBound>, tolerance: &f64| {
            match best {
                Some(BestBound { bound, .. }) => write!(
                    f,
                    ", and its best certified error was {bound} m against a tolerance of \
                     {tolerance} m. {KERNEL_LIMIT_RECOURSE}"
                ),
                None => write!(
                    f,
                    " with no bound on its error, against a tolerance of {tolerance} m. \
                     {KERNEL_LIMIT_RECOURSE}"
                ),
            }
        };
        match self {
            Self::Length { length } => write!(
                f,
                "a blend cannot have a length of {length} m. Recourse: use a finite, positive \
                 radius or setback"
            ),
            Self::Support { support: _, kind } => {
                write!(f, "a blend with no closed form cannot be fitted against ")?;
                match ImplicitForm::kind(*kind) {
                    Some(name) => write!(f, "a {name} face yet")?,
                    None => write!(f, "a spline or fitted face yet")?,
                }
                write!(f, ". {NOT_YET_ENDING}")
            }
            Self::NoRoom {
                support: _,
                radius,
                length,
            } => write!(
                f,
                "a blend of {length} m does not fit a face of radius {radius} m. Recourse: use a \
                 smaller blend"
            ),
            Self::SpineLost { at } => write!(
                f,
                "the blend could not be followed along its edge past ({}, {}, {}). \
                 {KERNEL_LIMIT_RECOURSE}",
                at[0], at[1], at[2]
            ),
            Self::Fit(_) => write!(
                f,
                "the blend's fit could not interpolate the samples it chose. \
                 {KERNEL_LIMIT_RECOURSE}"
            ),
            Self::Structure(e) => write!(
                f,
                "the blend's fit could not assemble a spline from the knots and points it \
                 computed: {e}. {KERNEL_LIMIT_RECOURSE}"
            ),
            Self::NotABand => write!(
                f,
                "a stored blend surface has not the shape of a blend's section. \
                 {BLEND_REFIT_RECOURSE}"
            ),
            Self::SpineUnfound { .. } => write!(
                f,
                "a stored blend surface rests on no spine of its supports. {BLEND_REFIT_RECOURSE}"
            ),
            Self::Bound { bound, tolerance } => write!(
                f,
                "a stored blend surface is not certified to the tolerance: its error is bounded \
                 by {bound} m against a tolerance of {tolerance} m. {BLEND_REFIT_RECOURSE}"
            ),
            Self::Unproved { limb } => write!(
                f,
                "a stored blend surface is not certified: it is not proved otherwise than that \
                 {}. {BLEND_REFIT_RECOURSE}",
                limb.fault()
            ),
            Self::WallReached {
                limit,
                tolerance,
                best: b,
            } => {
                write!(f, "the blend's fit reached its limit of {limit} stations")?;
                best(f, b, tolerance)
            }
            Self::RefinementStalled { tolerance, best: b } => {
                write!(f, "the blend's fit stopped improving")?;
                best(f, b, tolerance)
            }
            Self::Band(_) => write!(
                f,
                "the blend cannot be certified at the run's tolerance: it is too extreme for the \
                 ambiguity band above it to form. Recourse: run at a less extreme tolerance"
            ),
        }
    }
}

impl std::error::Error for BlendFitError {}

/// How many cells the first round has.
const SEED_CELLS: usize = 16;

/// The most stations one round may have. No call hands the fit an
/// allowance, so no factor reaches this or [`BLEND_FIT_WORK`].
pub const BLEND_FIT_STATION_CAP: Cap = Cap::new(
    &Counted {
        name: "blend_fit_station_cap",
        unit: "stations",
    },
    4096,
);

/// The most stations all the rounds of a fit may have between them.
pub const BLEND_FIT_WORK: Cap = Cap::new(
    &Counted {
        name: "blend_fit_work",
        unit: "stations over all its rounds",
    },
    4 * BLEND_FIT_STATION_CAP.size(),
);

/// **The fit door**: the spec of the described band over `stretch`,
/// fitted until its certificate is within the run's ε. Nothing it holds
/// is trusted: a slot's certifying door derives the certificate on the
/// spec it stores.
///
/// `u` runs over `[0, 1]` along the stretch, and `v` over `[0, 1]` from
/// support 0 to support 1. The description's witness has to stand on the
/// stretch.
///
/// Each round fits through the band's own sections at its stations and
/// bounds every cell between them. The cells over half the tolerance are
/// halved for the next round: a spline through more stations in one cell
/// moves in the cells beside it, so one just inside the tolerance would
/// leave it. A cubic's error falls sixteenfold with
/// each halving, so a tolerance a thousand times smaller costs about six
/// times the stations.
///
/// # Errors
///
/// [`BlendFitError`].
pub fn fit_blend_spec(
    description: Arc<BlendDescription<f64>>,
    stretch: SpineStretch<f64>,
    tol: Tol,
) -> Result<geom::SurfaceSpec<f64>, BlendFitError> {
    let tolerance = run_target(tol)?;
    let fit = fit_to(&description, &stretch, tolerance)?;
    let window = geom::ApproxWindow::of(&fit);
    Ok(geom::SurfaceSpec {
        description: geom::SurfaceDescription::Blend(description),
        fit,
        window,
    })
}

/// **The described blend whose witness is where its spine crosses the
/// plane** through `plane.0` square to `plane.1`, the crossing beside
/// `near`: the point at `length` from both supports and on the plane,
/// solved and not read off a fit. A stretch that starts there has its
/// first section in the plane, where the plane holds the supports' normals
/// at the crossing.
///
/// `near` is a proposal. Which crossing the solve ends on is the caller's
/// to check.
///
/// # Errors
///
/// [`BlendFitError`]: supports the fit does not serve, or no crossing
/// found from `near`.
pub fn blend_across(
    form: geom::BlendForm,
    supports: [geom::BlendSupport<f64>; 2],
    length: f64,
    near: Point3<f64>,
    plane: (Point3<f64>, Vec3<f64>),
) -> Result<BlendDescription<f64>, BlendFitError> {
    let mut description = BlendDescription {
        form,
        supports,
        length,
        witness: near,
    };
    description.witness = Band::of(&description)?
        .in_plane(near, plane.0, plane.1)
        .ok_or_else(|| BlendFitError::SpineLost {
            at: near.to_array(),
        })?;
    Ok(description)
}

/// The target the run's certificates are held to.
fn run_target(tol: Tol) -> Result<f64, BlendFitError> {
    match crate::offset_fit::run_classification(tol) {
        Ok(at) => Ok(at.tolerance),
        Err(crate::OffsetFitError::Band(e)) => Err(BlendFitError::Band(e)),
        Err(e) => unreachable!("a run's band refuses as a band: {e:?}"),
    }
}

/// The refinement loop, to `tolerance` metres.
fn fit_to(
    description: &BlendDescription<f64>,
    stretch: &SpineStretch<f64>,
    tolerance: f64,
) -> Result<geom::NurbsSurface<f64>, BlendFitError> {
    let band = Band::of(description)?;
    let guide = Guide::follow(&band, stretch)?;
    #[allow(clippy::cast_precision_loss)]
    let mut params: Vec<f64> = (0..=SEED_CELLS)
        .map(|k| k as f64 / SEED_CELLS as f64)
        .collect();
    let mut work = Counter::new(Allowed::fixed(BLEND_FIT_WORK));
    let mut descent = None;
    loop {
        // question-mark: not-a-search — a round reads its own sections, and no round's
        // refusal is about another's.
        let fit = guide.fit(&band, &params)?;
        work.spend(params.len());
        // question-mark: not-a-search — a fit that is no band is no reading of the bound.
        let report = measure(&band, &fit)?;
        let achieved = report.certificate.hull_sup;
        if achieved <= tolerance {
            return match report.unproved {
                None => Ok(fit),
                Some(limb) => Err(BlendFitError::Unproved { limb }),
            };
        }
        let grid = (
            params.len(),
            fit.knot_values_v().structure().control_count(),
        );
        let rounds = Descent::after(descent.take(), achieved, grid);
        let best = Some(rounds.lowest())
            .filter(|(bound, _)| bound.is_finite())
            .map(|(bound, &grid)| BestBound { bound, grid });
        let failing = report
            .cells
            .iter()
            .zip(&report.bounds)
            .filter(|(_, bound)| bound.is_nan() || **bound > 0.5 * tolerance)
            .map(|(cell, _)| *cell);
        let next = bisect(&params, &mark(&params, failing));
        let wall = if next.len() > BLEND_FIT_STATION_CAP.size() {
            Some(BLEND_FIT_STATION_CAP.size())
        } else if !work.admits(next.len()) {
            Some(BLEND_FIT_WORK.size())
        } else {
            None
        };
        match rounds.stop(next.len() == params.len(), wall) {
            None => {}
            Some(Stop::Stall) => return Err(BlendFitError::RefinementStalled { tolerance, best }),
            Some(Stop::Wall(limit)) => {
                return Err(BlendFitError::WallReached {
                    limit,
                    tolerance,
                    best,
                });
            }
        }
        descent = Some(rounds);
        params = next;
    }
}

/// **The certifier** of a fitted band against its description, to
/// `tolerance` metres. The argument is [`certificate`]'s.
///
/// # Errors
///
/// [`BlendFitError`]: a bound past the tolerance, or a claim that is not
/// proved.
pub(crate) fn certify_blend(
    description: &BlendDescription<f64>,
    fit: &geom::NurbsSurface<f64>,
    window: geom::ApproxWindow,
    tolerance: f64,
) -> Result<geom::BlendCertificate, BlendFitError> {
    if window != geom::ApproxWindow::of(fit) {
        return Err(BlendFitError::NotABand);
    }
    let report = measure(&Band::of(description)?, fit)?;
    if let Some(limb) = report.unproved {
        return Err(BlendFitError::Unproved { limb });
    }
    let bound = report.certificate.hull_sup;
    if bound <= tolerance {
        Ok(report.certificate)
    } else {
        Err(BlendFitError::Bound { bound, tolerance })
    }
}
