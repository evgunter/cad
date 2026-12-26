//! **A touch of a confirmed tangent pair's cells, read in band**: a
//! cylinder wall tangent to a brick's face along a ruling, recorded, and
//! a brick corner standing a chosen radial gap off the wall's own ruling
//! edge beside the tangency. The corner is the touch, and its offset from
//! the wall is that gap, not a construction's rounding.

#![allow(clippy::expect_used)]

// Gated to the census, the held point's check and the band they read at.
test_utils::gated_to![
    "crates/topo/src/census.rs",
    "crates/topo/src/held.rs",
    "crates/topo/src/contain.rs",
    "crates/geom-brep/src/implicit.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/tolerance.rs",
];

use super::*;
use crate::test_support_fixtures::{
    CylFrame, FaceGeometry, cyl_wall_sheet, identity_map, prism_ops, set_sheet_sense,
};

/// The wall of radius `r` and the brick whose corner stands `gap` off the
/// wall, radially, with the wall's face and the brick's on the tangent
/// plane.
fn a_corner_beside_a_tangent_wall(r: f64, gap: f64) -> (Body<f64>, FaceKey, FaceKey) {
    let tol = Tol::witness();
    // The corner `(r, along)` is `r + gap` from the wall's axis, and the
    // wall ends on the ruling at the corner's own azimuth.
    let along = ((r + gap).powi(2) - r * r).sqrt();
    let mut body = Body::<f64>::new();
    let wall = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(r),
        (-0.5, (along / r).atan()),
        (-r, 2.0 * r),
        tol,
    );
    set_sheet_sense(&mut body, wall, geom_brep::FaceSense::ALONG, tol);
    let block = prism_ops(
        &mut body,
        &[
            (r, -0.3 * r),
            (2.0 * r, -0.3 * r),
            (2.0 * r, along),
            (r, along),
        ],
        (0.0, r),
        identity_map,
        FaceGeometry::Certified,
        tol,
    );
    // The profile's last segment, on the tangent plane `x = r`.
    (body, wall, block.sides[3].face)
}

/// The census's findings over [`a_corner_beside_a_tangent_wall`], the
/// pair recorded.
fn corner_off_a_tangent_wall(r: f64, gap: f64) -> Vec<ValidationError> {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let (body, wall, side) = a_corner_beside_a_tangent_wall(r, gap);
    let record =
        crate::test_support::records(&body, [(crate::Cell::Face(wall), crate::Cell::Face(side))]);
    census_and_certify(&body, &record, band, tol, None)
}

fn escalates(errors: &[ValidationError]) -> bool {
    errors
        .iter()
        .any(|e| matches!(e, ValidationError::CensusEscalated { .. }))
}

/// A corner in the middle of the band off the wall escalates. Red where
/// the census holds the touch on the faces' carriers by construction.
#[test]
fn a_corner_in_mid_band_off_a_tangent_wall_escalates() {
    let tol = Tol::witness();
    for r in [1.0, 0.01] {
        let errors = corner_off_a_tangent_wall(r, 0.5 * (1.0 + tol.k()) * tol.eps());
        assert!(escalates(&errors), "r = {r}: {errors:?}");
    }
}

/// **Corners whose gap is a hair inside the escalate edge `k·ε` escalate,
/// at every radius.** The wall's implicit residual, `(ρ² − r²) / 2r`,
/// exceeds the radial gap `g` by `g² / 2r`, so the gap reads in band and
/// the residual definitely off. Red where the census holds such a touch in
/// band of the wall. Where the excess is below rounding (every radius at
/// ε = 1e-12) the row stands down.
#[test]
fn a_corner_at_the_escalate_edge_off_a_tangent_wall_escalates() {
    let tol = Tol::witness();
    let edge = tol.k() * tol.eps();
    let mut read = 0;
    for r in [1.0, 0.1, 0.01, 0.001] {
        if edge * edge / (2.0 * r) < 1e-15 {
            continue;
        }
        read += 1;
        let errors = corner_off_a_tangent_wall(r, edge * (1.0 - edge / (4.0 * r)));
        assert!(escalates(&errors), "r = {r}: {errors:?}");
    }
    if read == 0 {
        test_utils::vacuity::stood_down(
            "a corner at the escalate edge",
            "the residual's excess over the gap is below rounding",
        );
    }
}

/// **A point definitely off the wall is outside the tangent pair's
/// closure**, on either side of the wall and in either face order, with
/// nothing refused; the tangent line's own point is inside it. Asked of
/// the reading itself: a census touch lies in band of a cell bounding
/// each face, which the boundary pass reads before the carrier. Red (a
/// panic) where the reading holds its point on the faces' carriers.
#[test]
fn a_point_definitely_off_a_tangent_wall_is_outside_the_closure() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let (r, clear) = (0.1, 3.0 * tol.k() * tol.eps());
    let (body, wall, side) = a_corner_beside_a_tangent_wall(r, 0.01 * r);
    let geo = snapshot(&body);
    let cells = (EntityId::Face(wall), EntityId::Face(side));
    for (off, want) in [(0.0, true), (clear, false), (-clear, false)] {
        for pair in [(wall, side), (side, wall)] {
            let q = Point3::new(r + off, 0.0, 0.5 * r);
            let mut errors = PairFindings::stand_in();
            let got =
                in_overlap_closure(&body, &geo, pair, cells, Spot::Corner(q), band, &mut errors);
            assert_eq!(got, Some(want), "off {off:e}, {pair:?}: {errors:?}");
            assert!(errors.is_empty(), "off {off:e}, {pair:?}: {errors:?}");
        }
    }
}
