//! **A projection read at a band** (DESIGN `[tolerance.recourse]` (iv)):
//! a foot `geom`'s projectors settled on is a foot; a run that stopped
//! short hands back its best iterate, a point of the curve or surface
//! whose distance bounds the query point's distance above and nothing
//! tighter (`geom::NurbsSurface::stopped_at`). Read at the band, that
//! distance can show the point within the band's zero of the curve or
//! surface, and is then taken as the foot; any other reading is the
//! projection's own refusal, undecided and never a miss.

use geom_core::{Band, Decide, Margin, Sign};

/// Whether `distance` decides within the band's zero, under `row`.
pub(crate) fn stopped_within<T: Decide>(row: &'static str, distance: T, band: Band) -> bool {
    matches!(
        crate::dihedral::decide_reported(row, Margin::of(distance), band),
        Ok(decided) if decided.sign == Sign::Zero
    )
}

/// `run`, a projection, read at `band` (module docs): its foot where it
/// settled, or where it stopped short the foot `stopped_at` evaluates
/// from its refusal (the run's best iterate, `stopped_at` of the curve
/// or surface run on) if that foot's `distance` decides within the
/// band's zero, under `row`.
///
/// # Errors
///
/// `run`'s refusal where it stopped short and its best iterate is not
/// shown within the band.
pub fn read_stopped<F, E, T: Decide>(
    run: Result<F, E>,
    stopped_at: impl FnOnce(&E) -> Option<F>,
    distance: impl FnOnce(&F) -> T,
    band: Band,
    row: &'static str,
) -> Result<F, E> {
    run.or_else(|short| match stopped_at(&short) {
        Some(foot) if stopped_within(row, distance(&foot), band) => Ok(foot),
        _ => Err(short),
    })
}
