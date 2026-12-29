//! **A nappe's centre among its rulings** ([`super::WholeNappe::centre`]).

#![allow(clippy::expect_used)]

use geom_core::Vec3;

/// **A nappe's centre is drawn among its rulings, `l·cos α` deep**: a
/// nappe of half-angle 60° about `+z`, its rulings at `l = 2`, from below
/// and above `[2, 3]`: the centre runs along the axis at `2·cos 60° = 1`
/// and `1.5`. Red where the centre is the axis at `l` itself.
#[test]
fn a_nappes_centre_is_its_rulings_circle_centre() {
    use geom_core::test_support::fixture_lever;
    let axis = Vec3::new(0.0, 0.0, 1.0);
    let ruling = Vec3::new(3f64.sqrt() / 2.0, 0.0, 0.5);
    let l = geom_brep::LeverBounds::Between {
        below: fixture_lever(2.0),
        above: fixture_lever(3.0),
    };
    let c = super::nappe_centre(axis, ruling, l).expect("two rulings across the axis");
    assert!((c.unit().get() - axis).norm() < 1e-12, "along the axis");
    let arm = c.arm();
    assert!((arm.below().length() - 1.0).abs() < 1e-12, "{arm:?}");
    assert!((arm.above().length() - 1.5).abs() < 1e-12, "{arm:?}");
}
