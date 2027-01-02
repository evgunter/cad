//! **A body whose two images join past the domain of a closed channel**: a
//! gap in band there is in band, as it is inside. The joint alone is
//! `slow_side_joint_rows`'.

use geom_core::Tol;

use super::PcurveMintError;
use crate::test_support_closed_wall::{barrel, barrel_solid_stated_off};

/// Two certified images some 1.4 ε apart where they join, past the seam.
#[test]
fn a_body_whose_images_part_in_band_past_the_seam_is_not_called_torn() {
    let tol = Tol::witness();
    let off = 0.7 * tol.eps() / std::f64::consts::TAU;
    let got = barrel_solid_stated_off(&barrel(1.0, 0.0), (0.2, 0.7), (off, off), tol);
    assert!(
        matches!(got, Err(PcurveMintError::Escalated { .. })),
        "{:?}",
        got.map(|_| "a body")
    );
}
