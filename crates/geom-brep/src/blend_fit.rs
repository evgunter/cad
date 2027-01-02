//! **The band of a blend with no closed form, fitted and certified**
//! (`crates/geom-brep/README.md` C8, O2, O3; `crates/sweep/README.md`,
//! "What a blend means").
//!
//! The band is described by [`geom::BlendDescription`]: two supports, a
//! side of each, one length, and which branch. This module fits a spline
//! to it and proves that the fit is within ε of it.
//!
//! - [`fit_blend_spec`] fits, over a stretch of the band that the caller
//!   names ([`SpineStretch`]). It is reached through
//!   [`crate::OffsetFitLane::fit_blend_spec`]. Its refusals are about the
//!   request ([`BlendFitError`]).
//! - [`certify_blend`] derives the certificate from the description and
//!   the fit alone, so a certificate can be derived again at rest by the
//!   routine that first made it (O5). It is reached through
//!   [`crate::offset_fit::certify_offset_over`], the one certifier of an
//!   approximating surface. Its refusals are about the stored surface
//!   ([`BlendCertError`]).
//!
//! **Both take the blend's existence as given.** Whether the edge grows
//! into this band, and whether the band folds on the way, is asked of the
//! inputs before anything is fitted (C8). What is proved here is about
//! the band that the description names.

use geom::curves::fit::FitError;
use geom::{BlendDescription, SurfaceKind};
use geom_core::descent::{Descent, Stop};
use geom_core::spline::{Built, SplineError};
use geom_core::work::{Allowed, Cap, Counted, Counter, RanOut};
use geom_core::{
    BandError, KERNEL_LIMIT_LAST_RESORT, KERNEL_LIMIT_RECOURSE, NOT_YET_ENDING, Point3, Real, Tol,
    Vec3,
};
use std::sync::Arc;

use crate::offset_fit::{BestBound, bisect, mark};
use crate::ssi::residual::ImplicitForm;
use certificate::{Unread, measure};
use spine::{Band, Guide};

mod certificate;
#[cfg(test)]
pub(crate) mod kinds;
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

/// Which of a description's two supports, in words.
fn which(support: usize) -> &'static str {
    match support {
        0 => "first",
        _ => "second",
    }
}

/// Why a description names no band that this module reads: the refusals
/// that [`fit_blend_spec`] and [`certify_blend`] share.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BlendDescriptionError {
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
    /// A ball inside a cylinder, a sphere or a torus's tube no larger than
    /// it.
    NoRoom {
        /// Which support.
        support: usize,
        /// The support's radius, in metres: a torus's tube's.
        radius: f64,
        /// The blend's length, in metres.
        length: f64,
    },
}

impl core::fmt::Display for BlendDescriptionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Length { length } => write!(
                f,
                "a blend cannot have a length of {length} m. Recourse: use a finite, positive \
                 radius or setback"
            ),
            Self::Support { support, kind } => write!(
                f,
                "a blend with no closed form cannot be fitted yet against the {} of its two \
                 faces, a {} face. {NOT_YET_ENDING}",
                which(*support),
                ImplicitForm::kind(*kind).unwrap_or("spline or fitted"),
            ),
            Self::NoRoom {
                support,
                radius,
                length,
            } => write!(
                f,
                "a blend of {length} m does not fit the {} of its two faces, whose radius is \
                 {radius} m. Recourse: use a smaller blend",
                which(*support)
            ),
        }
    }
}

/// A typed refusal of the blend's fit: what is wrong with the request, or
/// where the fit stopped.
#[derive(Clone, Debug, PartialEq)]
pub enum BlendFitError {
    /// The description names no band this fit serves.
    Description(BlendDescriptionError),
    /// The ball rests past the apex of a cone, where the cone has no point
    /// square under it.
    PastTheApex {
        /// Which support the cone is.
        support: usize,
        /// The ball's radius, in metres.
        length: f64,
        /// A point of the spine where that is so, in metres.
        at: [f64; 3],
    },
    /// A setback not shown to end at one point of a support on each side of
    /// the edge. It may have one all the same: what is asked is enough and
    /// not needed.
    FeetNotShown {
        /// Which support.
        support: usize,
        /// The setback, in metres.
        length: f64,
        /// A point of the edge where that is so, in metres.
        at: [f64; 3],
    },
    /// The two ends of an open stretch are one point to the tolerance, so
    /// it is no stretch, or it is the whole of a closed one.
    EndsMeet {
        /// How far apart they are, in metres.
        gap: f64,
        /// The tolerance, in metres.
        tolerance: f64,
    },
    /// The description's witness does not stand beside the stretch, which
    /// is where the certificate has to find it.
    WitnessOff {
        /// How far it is from the stretch, in metres.
        away: f64,
    },
    /// The spine could not be followed from the stretch's start to its
    /// end.
    SpineLost {
        /// The last point it was followed to, in metres.
        at: [f64; 3],
    },
    /// Two rounds running, the certificate read nothing of the fit at one
    /// place, with the sections there closer together than the tolerance
    /// and nearly parallel. A band that folds over itself can do this.
    Unreadable {
        /// A point of the spine at that place, in metres.
        at: [f64; 3],
    },
    /// No round of the fit was proved to the tolerance, and the band folds
    /// over itself: of two neighbouring sections, the one further along the
    /// spine has a foot further back.
    Folds {
        /// A point of the spine where it does, in metres.
        at: [f64; 3],
        /// The tolerance, in metres.
        tolerance: f64,
    },
    /// The interpolation refused samples that the fit itself chose.
    Fit(FitError),
    /// The fitted knots and points make no spline.
    Structure(Built<SplineError>),
    /// The fit came within the tolerance, and no refinement of it proved
    /// a claim that is no distance.
    Unproved {
        /// Which claim.
        limb: BlendLimb,
    },
    /// The next round of the fit would have carried more stations than
    /// its cap, or more in total than its budget.
    WallReached {
        /// Which limit stopped the next round.
        out: RanOut,
        /// The tolerance it had to reach, in metres.
        tolerance: f64,
        /// The smallest bound any round reached, if one was finite.
        best: Option<BestBound>,
    },
    /// Two rounds in a row had a bound and did not lower it.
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

impl From<BlendDescriptionError> for BlendFitError {
    fn from(e: BlendDescriptionError) -> Self {
        Self::Description(e)
    }
}

impl core::fmt::Display for BlendFitError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let best = |f: &mut core::fmt::Formatter<'_>, best: &Option<BestBound>, tolerance: &f64| {
            match best {
                Some(BestBound { bound, .. }) => write!(
                    f,
                    ", and its best certified error was {bound} m against a tolerance of \
                     {tolerance} m. Recourse: loosen the tolerance to {bound} m or more, \
                     {KERNEL_LIMIT_LAST_RESORT}"
                ),
                // No tolerance is met by a fit that has no bound.
                None => write!(
                    f,
                    " with no bound on its error, against a tolerance of {tolerance} m. \
                     {NOT_YET_ENDING}"
                ),
            }
        };
        match self {
            Self::Description(e) => write!(f, "{e}"),
            Self::PastTheApex {
                support,
                length,
                at,
            } => write!(
                f,
                "a ball of radius {length} m rests past the tip of the {} of its two faces, a \
                 cone, near ({}, {}, {}). Recourse: use a smaller radius",
                which(*support),
                at[0],
                at[1],
                at[2]
            ),
            Self::FeetNotShown {
                support,
                length,
                at,
            } => write!(
                f,
                "a setback of {length} m is not shown to end at one point of the {} of its two \
                 faces near ({}, {}, {}). Recourse: use a smaller setback",
                which(*support),
                at[0],
                at[1],
                at[2]
            ),
            Self::EndsMeet { gap, tolerance } => write!(
                f,
                "the two ends of the blend are {gap} m apart, which is no distance at a \
                 tolerance of {tolerance} m. Recourse: blend the whole of a closed edge, or end \
                 the blend further from where it starts"
            ),
            Self::WitnessOff { away } => write!(
                f,
                "the point that says which branch of the blend is meant is {away} m from the \
                 part of the blend asked for. Recourse: give a point of that part, such as its \
                 start"
            ),
            Self::SpineLost { at } => write!(
                f,
                "the blend could not be followed along its edge past ({}, {}, {}). \
                 {KERNEL_LIMIT_RECOURSE}",
                at[0], at[1], at[2]
            ),
            Self::Unreadable { at } => write!(
                f,
                "the blend could not be checked near ({}, {}, {}), however closely it was fitted \
                 there, which can happen where a blend folds over itself. Recourse: use a smaller \
                 blend",
                at[0], at[1], at[2]
            ),
            Self::Folds { at, tolerance } => write!(
                f,
                "the blend folds over itself near ({}, {}, {}), and no fit of it was proved \
                 within {tolerance} m. Recourse: use a smaller blend",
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
            Self::Unproved { limb } => write!(
                f,
                "the blend's fit is within the tolerance, but it is not proved otherwise than \
                 that {}. {NOT_YET_ENDING}",
                limb.fault()
            ),
            Self::WallReached {
                out,
                tolerance,
                best: b,
            } => {
                write!(
                    f,
                    "the blend's fit reached its limit of {} {}",
                    out.allowed(),
                    out.cap().unit()
                )?;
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

/// A typed refusal of the certificate: what a stored band's description
/// and fit do not prove.
#[derive(Clone, Debug, PartialEq)]
pub enum BlendCertError {
    /// The description names no band this certificate reads.
    Description(BlendDescriptionError),
    /// The stored fit has not the shape of a band's: the degree and the
    /// weights across it that a section of this form has, or the window
    /// that is its own chart.
    NotABand,
    /// No spine of the supports was found beside the fit.
    SpineUnfound {
        /// The point between the fit's two edges where it was looked for,
        /// in metres.
        at: [f64; 3],
    },
    /// The proved bound is not within the tolerance. It is an upper
    /// bound, and so no measured miss.
    Bound {
        /// The bound, in metres: infinite where none is proved.
        bound: f64,
        /// The tolerance, in metres.
        tolerance: f64,
    },
    /// A claim that is no distance is not proved.
    Unproved {
        /// Which claim.
        limb: BlendLimb,
    },
}

impl From<BlendDescriptionError> for BlendCertError {
    fn from(e: BlendDescriptionError) -> Self {
        Self::Description(e)
    }
}

impl core::fmt::Display for BlendCertError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Description(e) => write!(f, "{e}"),
            Self::NotABand => write!(
                f,
                "a stored blend surface has not the shape of a blend's section. \
                 {BLEND_REFIT_RECOURSE}"
            ),
            Self::SpineUnfound { at } => write!(
                f,
                "a stored blend surface could not be checked: the check found no spine of its two \
                 faces beside ({}, {}, {}), which does not say whether the surface is right. \
                 {BLEND_REFIT_RECOURSE}",
                at[0], at[1], at[2]
            ),
            Self::Bound { bound, tolerance } if bound.is_finite() => write!(
                f,
                "a stored blend surface is not certified to the tolerance: its error is bounded \
                 by {bound} m against a tolerance of {tolerance} m. {BLEND_REFIT_RECOURSE}"
            ),
            Self::Bound {
                bound: _,
                tolerance,
            } => write!(
                f,
                "a stored blend surface is not certified to the tolerance: no bound on its error \
                 is proved, against a tolerance of {tolerance} m. {BLEND_REFIT_RECOURSE}"
            ),
            Self::Unproved { limb } => write!(
                f,
                "a stored blend surface is not certified: it is not proved otherwise than that \
                 {}. {BLEND_REFIT_RECOURSE}",
                limb.fault()
            ),
        }
    }
}

impl std::error::Error for BlendCertError {}

/// How many cells the first round has.
// work-bound: unspendable — always all of them; it picks the first round's sections
const SEED_CELLS: usize = 16;

/// The most stations one round may have. No call hands the fit an
/// allowance, so no factor reaches this or [`BLEND_FIT_WORK`].
// work-bound: cap — refuses as `BlendFitError::WallReached`
pub const BLEND_FIT_STATION_CAP: Cap = Cap::new(
    &Counted {
        name: "blend_fit_station_cap",
        unit: "stations",
    },
    4096,
);

/// The most stations all the rounds of a fit may have between them.
// work-bound: cap — refuses as `BlendFitError::WallReached`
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
/// stretch, as its start does.
///
/// Each round fits through the band's own sections at its stations and
/// bounds every cell between them. The cells over half the tolerance are
/// halved for the next round: a spline through more stations in one cell
/// moves in the cells beside it, so one just inside the tolerance would
/// leave it. A cubic's error falls sixteenfold with
/// each halving, so a tolerance a thousand times smaller costs about six
/// times the stations. A round too coarse to be read (a spline that dips
/// to no weight between its sections, or a stretch of it with no spine
/// beside it) is halved there, and one within the tolerance that leaves a
/// claim unproved is halved everywhere: none of these is an answer while
/// a finer round is to be had. A place that two rounds running cannot
/// read, with its stations close and nearly parallel in both, ends the
/// fit.
///
/// # Errors
///
/// [`BlendFitError`].
pub(crate) fn fit_blend_spec(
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
pub(crate) fn fit_to(
    description: &BlendDescription<f64>,
    stretch: &SpineStretch<f64>,
    tolerance: f64,
) -> Result<geom::NurbsSurface<f64>, BlendFitError> {
    // The spine is followed for this fit, so both are one question.
    let _question = geom_core::work::Search::open();
    let band = Band::of(description)?;
    let guide = Guide::follow(&band, stretch, tolerance)?;
    #[allow(clippy::cast_precision_loss)]
    let mut params: Vec<f64> = (0..=SEED_CELLS)
        .map(|k| k as f64 / SEED_CELLS as f64)
        .collect();
    if let Some(away) = guide.misses_the_witness(&band) {
        return Err(BlendFitError::WitnessOff { away });
    }
    let mut work = Counter::new(Allowed::fixed(BLEND_FIT_WORK));
    let mut descent = None;
    // The cells that the last round could not read, and whose two sections
    // are close and nearly parallel.
    let mut close_before: Vec<(f64, f64)> = Vec::new();
    let search = geom_core::work::Search::open();
    loop {
        search.round();
        // No cell is ever read about a place without its feet, which can lie
        // between the stations of the rounds before.
        for u in &params {
            // question-mark: not-a-search — a place of the spine without its feet has none
            // in any later round, whose stations hold this one's.
            band.has_feet(guide.at(*u).0)?;
        }
        // question-mark: not-a-search — a station of the guide with no section has none
        // in any later round, whose stations hold this one's.
        let round = Round::of(&band, guide.fit(&band, &params)?);
        work.spend(params.len());
        let (achieved, unproved, unread, coarse) = match round {
            Round::Unread(cells) => (f64::INFINITY, None, cells.clone(), cells),
            Round::Read(fit, report) => {
                let achieved = report.certificate.hull_sup;
                let within = achieved <= tolerance;
                match report.unproved {
                    None if within => return Ok(*fit),
                    Some(limb) if within => (achieved, Some(limb), Vec::new(), vec![WHOLE]),
                    _ => (
                        achieved,
                        None,
                        report.over(f64::MAX),
                        report.over(0.5 * tolerance),
                    ),
                }
            }
        };
        let across = match band.form {
            geom::BlendForm::Ball => 3,
            geom::BlendForm::Chamfer => 2,
        };
        // A round is unread for want of stations as well, which the next one
        // cures. So a place is given up only where two rounds running fail,
        // both with sections so close that they say what the band does there:
        // within the tolerance of each other, and nearly parallel. On a part
        // of a few tolerances the first alone holds of any two sections.
        let close: Vec<(f64, f64)> = params
            .windows(2)
            .zip(mark(&params, unread.iter().copied()))
            .filter(|&(w, unread)| {
                let [(p, t), (q, s)] = [guide.at(w[0]), guide.at(w[1])];
                unread
                    && (q - p).norm() <= tolerance
                    && t.cross(s).norm() <= RESOLVED_TURN * t.dot(s)
            })
            .map(|(w, _)| (w[0], w[1]))
            .collect();
        let again = |&&(a, b): &&(f64, f64)| close_before.iter().any(|&(c, d)| c <= a && b <= d);
        if let Some(&(u, _)) = close.iter().find(again) {
            let at = guide.at(u).0.to_array();
            return Err(BlendFitError::Unreadable { at });
        }
        close_before = close;
        // A round with no bound says nothing of whether refining pays.
        let rounds = match descent.take() {
            Some(rounds) if !unread.is_empty() => rounds,
            before => Descent::after(before, achieved, (params.len(), across)),
        };
        let best = Some(rounds.lowest())
            .filter(|(bound, _)| bound.is_finite())
            .map(|(bound, &grid)| BestBound { bound, grid });
        let next = bisect(&params, &mark(&params, coarse.into_iter()));
        let wall = if next.len() > BLEND_FIT_STATION_CAP.size() {
            Some(Allowed::fixed(BLEND_FIT_STATION_CAP).ran_out(params.len()))
        } else if !work.admits(next.len()) {
            Some(work.ran_out())
        } else {
            None
        };
        let stop = rounds.stop(next.len() == params.len(), wall);
        // A fold is what a smaller blend cures. A looser tolerance may fit a
        // shallow one, and what it fits still folds.
        if let Some(at) = stop.as_ref().and_then(|_| guide.folds(&band, &params)) {
            return Err(BlendFitError::Folds { at, tolerance });
        }
        match (stop, unproved) {
            (None, _) => {}
            (Some(_), Some(limb)) => return Err(BlendFitError::Unproved { limb }),
            (Some(Stop::Stall), None) => {
                return Err(BlendFitError::RefinementStalled { tolerance, best });
            }
            (Some(Stop::Wall(out)), None) => {
                return Err(BlendFitError::WallReached {
                    out,
                    tolerance,
                    best,
                });
            }
        }
        descent = Some(rounds);
        params = next;
    }
}

/// The turn of the spine across a cell, as a tangent, under which the cell
/// is read as finely as the band allows. A cubic over a turn `τ` has the
/// band's bend to about `τ²/12`, here a thousandth, so a cell that still
/// cannot be read lies that near to a band that cannot be.
const RESOLVED_TURN: f64 = 0.125;

/// The whole of a fit's `u`.
const WHOLE: (f64, f64) = (0.0, 1.0);

/// What a round of the fit came to.
enum Round {
    Read(Box<geom::NurbsSurface<f64>>, certificate::Report),
    /// The certificate cannot read it for want of stations, in these
    /// ranges of `u`.
    Unread(Vec<(f64, f64)>),
}

impl Round {
    fn of(band: &Band, fit: Result<geom::NurbsSurface<f64>, spine::Coarse>) -> Self {
        let fit = match fit {
            Ok(fit) => fit,
            Err(coarse) => return Self::Unread(coarse.0),
        };
        match measure(band, &fit) {
            Ok(report) => Self::Read(Box::new(fit), report),
            Err(Unread::NoSpine { u, .. }) => Self::Unread(vec![(u.next_down(), u.next_up())]),
            Err(Unread::Shape) => Self::Unread(vec![WHOLE]),
        }
    }
}

/// **The certifier** of a fitted band against its description, to
/// `tolerance` metres. The argument is [`certificate`]'s.
///
/// # Errors
///
/// [`BlendCertError`]: a bound past the tolerance, or a claim that is not
/// proved.
pub(crate) fn certify_blend(
    description: &BlendDescription<f64>,
    fit: &geom::NurbsSurface<f64>,
    window: geom::ApproxWindow,
    tolerance: f64,
) -> Result<geom::BlendCertificate, BlendCertError> {
    if window != geom::ApproxWindow::of(fit) {
        return Err(BlendCertError::NotABand);
    }
    let report = measure(&Band::of(description)?, fit).map_err(|e| match e {
        Unread::Shape => BlendCertError::NotABand,
        Unread::NoSpine { at, .. } => BlendCertError::SpineUnfound { at },
    })?;
    if let Some(limb) = report.unproved {
        return Err(BlendCertError::Unproved { limb });
    }
    let bound = report.certificate.hull_sup;
    if bound <= tolerance {
        Ok(report.certificate)
    } else {
        Err(BlendCertError::Bound { bound, tolerance })
    }
}
