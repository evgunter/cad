//! **The interior-loop guard's first stage** (`section_cert`, "The two
//! faces asked first"): a spline face against a face on an implicit
//! surface, asked whether a closed loop of their section can lie inside
//! both, before the surfaces are asked anything. The proof and the reading
//! are `geom_brep`'s ([`geom_brep::FacesRead`]); this is the door that
//! hands it the implicit face's ends and reads the sides it answers with.

use geom::Surface;
use geom_brep::{FaceEnds, FacesRead, SplineImplicitPose, SsiLaneOf};
use geom_core::{Band, Decide};

use super::ops::FaceRow;
use crate::body::Body;
use crate::cover::{ChartWindow, RowAllowance};

/// **Whether no component of the pair's section lies inside both faces**,
/// by the two faces' own reading: `false` where it says nothing, a pair
/// that is not a spline face against an implicit one, a scalar with no
/// march door, and any decline.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the pair's own reading answers past a decline here, which is not a cause: its verdicts are kept"
)]
pub(super) fn clears<T: Decide + crate::props::AtRestPolicy>(
    (a, fa): (&Body<T>, &FaceRow<T>),
    (b, fb): (&Body<T>, &FaceRow<T>),
    band: Band,
) -> bool {
    let Some(pose) = SplineImplicitPose::of(fa.surface(), fb.surface()) else {
        return false;
    };
    let (body, partner) = if fa.surface().spline_chart().is_some() {
        (b, fb)
    } else {
        (a, fa)
    };
    let (cleared, log) = geom_core::k_stats::detached(|| {
        ends(body, partner, band).is_some_and(|ends| loop_free(&pose, &ends, band))
    });
    if cleared {
        geom_core::k_stats::splice(log);
    } else {
        geom_core::k_stats::splice_superseded(log);
    }
    cleared
}

/// Whether no closed loop of `pose`'s section lies inside the wall's face
/// and the implicit face that ends at `ends`: the two faces' reading clears,
/// and every side of the wall's chart a loop may cross bounds the wall's
/// face (W1′).
fn loop_free<T: Decide + crate::props::AtRestPolicy>(
    pose: &SplineImplicitPose<T>,
    ends: &FaceEnds<T>,
    band: Band,
) -> bool {
    let Some(FacesRead::Clear(reach)) = T::ssi_lane().map(|lane| lane.faces(pose, ends, band))
    else {
        return false;
    };
    super::section_cert::bounding(reach, pose.wall(), band).all(core::convert::identity)
}

/// Where `row`'s face ends along its surface's own coordinates: a torus's
/// by its edges' images, their hull as it stands with the rows' allowance
/// beside it, and a whole turn in both angles where the face does not read
/// as its loop's bounded side; any other's by its cover.
fn ends<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    row: &FaceRow<T>,
    band: Band,
) -> Option<FaceEnds<T>> {
    let Surface::Torus { .. } = row.surface() else {
        // A loose cover sets less of the wall aside, and declines.
        return FaceEnds::of_cover(row.surface(), row.cover().as_ref().ok()?);
    };
    let whole = (T::zero(), T::tau());
    // cover-reader: refuses — the torus face's ends for the faces-first stage: a loose window sets less of the wall aside and declines, to the pair's own reading
    let (turn, tube) = crate::cover::bounded_chart_window(body, row.face(), RowAllowance::none())
        .and_then(ChartWindow::both)
        .map_or((whole, whole), |(u, v)| ((u.lo, u.hi), (v.lo, v.hi)));
    Some(FaceEnds::Ring {
        turn,
        tube,
        allowance: band.zero_width().at(),
    })
}

#[cfg(test)]
#[path = "faces_first_rows.rs"]
mod rows;
