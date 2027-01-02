//! **The interior-loop guard's first stage** (`section_cert`, "The two
//! faces asked first"): a spline face against a face on an implicit
//! surface, asked whether a closed loop of their section can lie inside
//! both, before the surfaces are asked anything. The proof and the reading
//! are `geom_brep`'s ([`geom_brep::FacesRead`]); this is the door that
//! hands it the implicit face's ends and reads the sides it answers with.
//! Two faces on implicit surfaces, neither a plane, are asked the same
//! ([`implicit`]).

use geom_brep::{FaceEnds, FacesRead, SplineImplicitPose, SsiLaneOf};
use geom_core::{Band, Decide};

use super::ops::FaceRow;
use crate::body::Body;

/// **Whether no component of the pair's section lies inside both faces**,
/// by the two faces' own reading. `false` says nothing of the pair: it is
/// any decline, a scalar with no march door, and every pair the stage does
/// not read. It reads a spline face against an implicit one, and two
/// implicit ones neither of which is a plane.
///
/// **A decline leaves nothing on the record**: the pair is then read as it
/// would be unasked, and a scalar with no march door does not ask. A clear
/// stays. So a pair that `f64` clears here and a box cannot would part the two
/// records. Of 331 pairs of round faces in 266 drawn Booleans the stage was asked
/// 38 times and cleared none.
pub(super) fn clears<T: Decide + crate::props::AtRestPolicy>(
    (a, fa): (&Body<T>, &FaceRow<'_, T>),
    (b, fb): (&Body<T>, &FaceRow<'_, T>),
    band: Band,
) -> bool {
    let why = "a decline says nothing of the pair, which its surfaces' own reading answers";
    let read = || {
        let Some(pose) = SplineImplicitPose::of(fa.surface(), fb.surface()) else {
            return implicit((a, fa), (b, fb), band);
        };
        let (body, partner) = if fa.surface().spline_chart().is_some() {
            (b, fb)
        } else {
            (a, fa)
        };
        partner
            .ends(body, band)
            .is_some_and(|ends| loop_free(&pose, &ends, band))
    };
    geom_core::k_stats::step(why, read, |&cleared| !cleared)
}

/// [`clears`] of two implicit faces, neither a plane's.
fn implicit<T: Decide + crate::props::AtRestPolicy>(
    (a, fa): (&Body<T>, &FaceRow<'_, T>),
    (b, fb): (&Body<T>, &FaceRow<'_, T>),
    band: Band,
) -> bool {
    let Some((lane, (ia, ib))) = T::ssi_lane().zip(fa.implicit(a, band).zip(fb.implicit(b, band)))
    else {
        return false;
    };
    let pair = [(fa.surface(), &ia), (fb.surface(), &ib)];
    matches!(lane.implicit_faces(pair, band), FacesRead::Clear(_))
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
    crate::pcurves::chart_sides_bound(reach, pose.wall(), band).all(core::convert::identity)
}

#[cfg(test)]
#[path = "faces_first_rows.rs"]
mod rows;
