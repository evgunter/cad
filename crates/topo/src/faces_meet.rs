//! **The extent a pair of faces' touch is read over**: the two faces'
//! covers, what both share, and the ball of it. One spelling, at the glue
//! door, at rest, and for the line an edge's record is confirmed on, so
//! the record of an edge and the record of its two faces are read over
//! one extent.

use geom_core::Band;

use crate::body::Body;
use crate::entity::FaceKey;

/// **Two faces' covers and what they share** ([`faces_meet`]).
pub(crate) struct FacesMeet<'b, T: geom_core::Real> {
    /// The two faces, in the pair's order.
    pub(crate) faces: [(&'b Body<T>, FaceKey); 2],
    /// Each face's cover, in the pair's order.
    pub(crate) covers: [geom::cover::Cover<T>; 2],
    /// What both covers share ([`geom::cover::Cover::meet`]).
    pub(crate) meet: geom::cover::Cover<T>,
}

/// Two faces' covers and their meet ([`FacesMeet`]).
///
/// # Errors
///
/// The side whose face has no cover.
pub(crate) fn faces_meet<'b, T: geom_brep::ScalarLanes>(
    (a, fa): (&'b Body<T>, FaceKey),
    (b, fb): (&'b Body<T>, FaceKey),
    band: Band,
) -> Result<FacesMeet<'b, T>, geom_brep::PairSide> {
    // cover-reader: two-sided — each face's cover, and what both meet, is the region a face pair's touch is read over, at the glue door and at rest: the meet's ball levers the carrier rows and the table's orientation, and the two covers' shared run off the locus (geom_brep::shared_run) the table's second order; a bigger cover reads a tilt or a bend in band as definite and refuses a true tangency or reads a cusp the faces do not hold, a smaller one reads a definite tilt or bend in band, or a run Zero, and glues a touch the faces leave
    let ca = crate::cover::face_cover(a, fa, band).map_err(|_| geom_brep::PairSide::First)?;
    // cover-reader: two-sided — each face's cover, and what both meet, is the region a face pair's touch is read over, at the glue door and at rest: the meet's ball levers the carrier rows and the table's orientation, and the two covers' shared run off the locus (geom_brep::shared_run) the table's second order; a bigger cover reads a tilt or a bend in band as definite and refuses a true tangency or reads a cusp the faces do not hold, a smaller one reads a definite tilt or bend in band, or a run Zero, and glues a touch the faces leave
    let cb = crate::cover::face_cover(b, fb, band).map_err(|_| geom_brep::PairSide::Second)?;
    let meet = ca.clone().meet(cb.clone());
    Ok(FacesMeet {
        faces: [(a, fa), (b, fb)],
        covers: [ca, cb],
        meet,
    })
}

/// The ball of a meet, across which a pair's carriers are read: about its box centre, so a scalar
/// that cannot order two equal radii reads one centre, not the swing of
/// two; out to the nearer of the meet's far point and the box's corner,
/// so two long faces crossing in a small square lever over the square.
///
/// # Errors
///
/// A meet whose ball does not read.
pub(crate) fn meet_ball<T: geom_brep::ScalarLanes>(
    meet: &geom::cover::Cover<T>,
) -> Result<geom_brep::ExtentBall<T>, geom_brep::PairSide> {
    geom_brep::ExtentBall::of_cover_boxed(meet)
        .readable()
        .ok_or(geom_brep::PairSide::Second)
}
