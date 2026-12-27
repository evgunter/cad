//! **Arcs drawn on one circle in rounded points validate**: rounding a point
//! moves each arc's centre by some tens of ε, so the arcs of a slotted disc's
//! rim, or of a gear's, stand on nearly one circle and millimetres apart round
//! it. That they do not meet is read off where they stand, and not off how
//! their circles do.
#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/profile/src/seg.rs",
    "crates/profile/src/validate.rs",
    "crates/profile/tests/common/",
];

use crate::common::{profile, tol};
use geom_core::Point2;
use profile::ProfileError;
use profile::test_support::bulge_loop;

fn read(points: &[(f64, f64, f64)]) -> Result<(), ProfileError> {
    let at = |&(x, y, bulge): &(f64, f64, f64)| (Point2::new(x, y), bulge);
    profile(vec![bulge_loop(points.iter().map(at).collect())])
        .validate(tol())
        .map(|_| ())
}

/// Three slots in a disc of 28.3 mm, its points in metres to 0.1 µm, at an ε
/// of 10⁻⁹, and drawn as many ε large at any other: the outer arcs' centres
/// come out 50ε apart.
///
/// Red with the miss measured over a length that counts the other radius.
#[test]
fn a_slotted_disc_validates() {
    let b = 0.489_142_004_483_882_5;
    let slotted = [
        (283_253.0, 0.0, b),
        (-69_775.0, 274_524.0, 0.0),
        (-61_134.0, 240_527.0, 0.0),
        (-124_087.0, 214_926.0, 0.0),
        (-141_626.0, 245_304.0, b),
        (-202_857.0, -197_689.0, 0.0),
        (-177_735.0, -173_207.0, 0.0),
        (-124_087.0, -214_926.0, 0.0),
        (-141_626.0, -245_304.0, b),
        (272_633.0, -76_835.0, 0.0),
        (238_870.0, -67_320.0, 0.0),
        (248_175.0, 0.0, 0.0),
    ];
    let unit = 100.0 * tol().eps();
    let got = read(&slotted.map(|(x, y, b)| (unit * x, unit * y, b)));
    assert_eq!(got, Ok(()));
}
