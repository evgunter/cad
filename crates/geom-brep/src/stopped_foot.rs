//! **A projection read at a band** (DESIGN `[tolerance.recourse]` (iv)):
//! a foot `geom`'s projectors settled on is a foot; a run that stopped
//! short hands back its nearest iterate, a point of the curve or surface
//! whose distance bounds the query point's distance above and nothing
//! tighter (`geom::NurbsSurface::stopped_at`). Read at the band, that
//! distance can show the point within the band's zero of the curve or
//! surface, and is then taken as the foot; any other reading is the
//! projection's own refusal, undecided and never a miss.

use geom::{
    NurbsCurve2, NurbsCurve3, NurbsSurface, Projection2, Projection3, ProjectionInconclusive,
    SurfaceProjection, SurfaceProjectionInconclusive,
};
use geom_core::{Band, CertifiedBounds, Decide, Margin, Point2, Point3, Sign};

/// Whether `distance` decides within the band's zero, under `row`.
pub(crate) fn stopped_within<T: Decide>(row: &'static str, distance: T, band: Band) -> bool {
    matches!(
        crate::dihedral::decide_reported(row, Margin::of(distance), band),
        Ok(decided) if decided.sign == Sign::Zero
    )
}

/// `run`, a projection of `p` onto `surface`, read at `band` (module
/// docs): its foot where it settled, or where it stopped short its
/// nearest iterate if that stands within the band's zero of `p`, decided
/// under `row`.
///
/// # Errors
///
/// `run`'s refusal where it stopped short and its nearest iterate is not
/// shown within the band.
pub fn surface_foot<T: Decide + CertifiedBounds>(
    surface: &NurbsSurface<T>,
    p: Point3<T>,
    run: Result<SurfaceProjection<T>, SurfaceProjectionInconclusive>,
    band: Band,
    row: &'static str,
) -> Result<SurfaceProjection<T>, SurfaceProjectionInconclusive> {
    run.or_else(|short| match surface.stopped_at(p, &short) {
        Some(foot) if stopped_within(row, foot.distance, band) => Ok(foot),
        _ => Err(short),
    })
}

/// [`surface_foot`] for a projection onto a curve in space.
///
/// # Errors
///
/// As [`surface_foot`].
pub fn curve_foot<T: Decide + CertifiedBounds>(
    curve: &NurbsCurve3<T>,
    p: Point3<T>,
    run: Result<Projection3<T>, ProjectionInconclusive>,
    band: Band,
    row: &'static str,
) -> Result<Projection3<T>, ProjectionInconclusive> {
    run.or_else(|short| match curve.stopped_at(p, &short) {
        Some(foot) if stopped_within(row, foot.distance, band) => Ok(foot),
        _ => Err(short),
    })
}

/// [`surface_foot`] for a projection onto a curve in a chart.
///
/// # Errors
///
/// As [`surface_foot`].
pub fn chart_curve_foot<T: Decide + CertifiedBounds>(
    curve: &NurbsCurve2<T>,
    p: Point2<T>,
    run: Result<Projection2<T>, ProjectionInconclusive>,
    band: Band,
    row: &'static str,
) -> Result<Projection2<T>, ProjectionInconclusive> {
    run.or_else(|short| match curve.stopped_at(p, &short) {
        Some(foot) if stopped_within(row, foot.distance, band) => Ok(foot),
        _ => Err(short),
    })
}
