#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{ArcEnd, Cone, Dir, Reading, Sector, Sign};
use geom_brep::LeverBounds;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Point3, UnitVec3, Vec3};

fn dir(v: Vec3<f64>, arm: f64) -> Dir<f64> {
    Dir::at(UnitVec3::squared(v), LeverBounds::Exact(fixture_lever(arm)))
}

/// **A query's arm is the stretch it is read over, and a parity arc's
/// meet is placed at it** (`rest::at_apex` reads a nappe's centre as
/// its axis direction at the nappe's arm `l`, where the point picture
/// read the point at depth `l·cos α`; every plane side `material_round`
/// then takes is decided alike at both depths, since `off_planes` has
/// decided the circle's centre off each plane first, so only a parity
/// arc's meet placement can differ). The wall is the plane `x = z`
/// (outward `(1, 0, −1)/√2`) over the wedge from `r₀` a quarter turn
/// on, `r₀` standing `δ = 2.5e-9` past the direction `(1, 1, 1)/√3`,
/// its rays' arms 100. The arc from the query `+z` to the reference
/// `(1, 1, 0)/√2`, carried to the query's arm `l` as the caller carries
/// it, crosses the wall's plane at `(1, 1, 1)/√3`, `δ` outside the
/// wall; the meet is drawn as the base drew it, the point of the chord
/// between the two far points, `0.717·l` out. At the arm 1 it stands
/// `1.8e-9` off the bound, past the escalation: placed outside, the arc
/// does not cross the wall, which is the truth. At the arm
/// `cos 60° = 0.5` it stands `0.9e-9` off, within the zero: unplaced,
/// and the reference refuses.
/// So the depth moves this reading from in band to decided; a sign
/// decided at the shallower arm is decided alike at the deeper (the
/// reading is the arm times one unit quantity), so it never flips one.
#[test]
fn a_meet_in_band_at_the_shallower_arm_places_at_the_nappes() {
    let band = Band::new(1e-9, 1.5e-9).unwrap();
    let rd = Reading::plain(band);
    // The plane `x = z`, turning counterclockwise about its outward
    // normal from `e₂ = +y` toward `e₁ = (1, 0, 1)/√2`.
    let (e1, e2) = (
        Vec3::new(1.0, 0.0, 1.0) / 2_f64.sqrt(),
        Vec3::new(0.0, 1.0, 0.0),
    );
    let at = |theta: f64| e2 * theta.cos() + e1 * theta.sin();
    let meet = 2_f64.sqrt().atan2(1.0);
    let delta = 2.5e-9;
    let wall = Sector {
        outward: Vec3::new(1.0, 0.0, -1.0) / 2_f64.sqrt(),
        apex: Point3::origin(),
        wedges: vec![(
            dir(at(meet + delta), 100.0),
            dir(at(meet + delta + core::f64::consts::FRAC_PI_2), 100.0),
        )],
        closed: false,
    };
    let cone = Cone::of(Point3::origin(), vec![wall.clone()]).unwrap();
    let cross = |arm: f64| {
        cone.crossing(
            &wall,
            Some(Sign::Negative),
            dir(Vec3::new(0.0, 0.0, 1.0), arm),
            ArcEnd::at(dir(Vec3::new(1.0, 1.0, 0.0), arm)),
            None,
            rd.into(),
        )
    };
    assert_eq!(
        cross(1.0).ok(),
        Some(0),
        "at the nappe's arm the meet places outside the wall: no crossing"
    );
    assert!(
        cross(0.5).is_err(),
        "at the depth l·cos α the meet is within the zero of the wall's bound: unplaced"
    );
}
