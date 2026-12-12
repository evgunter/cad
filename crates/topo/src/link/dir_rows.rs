#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Dir, Reading, Sign, metric};
use geom_brep::LeverBounds;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, UnitVec3, Vec3};

fn band() -> Band {
    Band::new(1e-9, 1.5e-9).unwrap()
}

fn between(below: f64, above: f64) -> LeverBounds<f64> {
    LeverBounds::Between {
        below: fixture_lever(below),
        above: fixture_lever(above),
    }
}

fn unit(x: f64, y: f64, z: f64) -> UnitVec3<f64> {
    UnitVec3::squared(Vec3::new(x, y, z))
}

const NAMES: (&str, &str) = (super::LINK_PLANE, super::LINK_PLANE_STRADDLE);

/// **A direction's side of a plane is read at both bounds of its arm,
/// and only where they agree.** A tilt `t` off the plane at an arm
/// known within `[1, 2]`: definite at both bounds reads its sign;
/// within the band's zero at both reads Zero; within the zero at the
/// bound from below and past the escalation at the bound from above
/// is no verdict (the straddle), where a reading at either bound alone
/// would have answered.
#[test]
fn a_directions_side_is_agreed_at_both_bounds_of_its_arm() {
    let n = Vec3::new(0.0, 0.0, 1.0);
    let rd = Reading::plain(band());
    let side = |t: f64| Dir::at(unit(1.0, 0.0, t), between(1.0, 2.0)).side(NAMES, n, rd);
    assert_eq!(
        side(1e-6).ok(),
        Some(Sign::Positive),
        "definite at both bounds"
    );
    assert_eq!(
        side(-1e-6).ok(),
        Some(Sign::Negative),
        "definite at both bounds"
    );
    assert_eq!(side(1e-10).ok(), Some(Sign::Zero), "Zero at both bounds");
    let straddle = side(8e-10);
    assert!(
        matches!(straddle, Err(metric::Refusal::InBand(_))),
        "Zero at 1, past the escalation at 2: the straddle, not a verdict: {straddle:?}"
    );
}

/// **A turn between two rays is levered at the lesser of their arms**:
/// a ray of arm 1e3 and one of arm 1, `5e-10` apart, read Zero, the
/// stretch both run; read at the greater arm (the mutant `self.arm`
/// in place of `self.arm.min(x.arm)` in [`Dir::turn`]) it would be a
/// definite turn of half a micron.
#[test]
fn a_turn_is_levered_at_the_lesser_of_its_two_arms() {
    let m = Vec3::new(0.0, 0.0, 1.0);
    let rd = Reading::plain(band());
    let long = Dir::at(unit(1.0, 0.0, 0.0), LeverBounds::Exact(fixture_lever(1e3)));
    let short = Dir::at(
        unit(1.0, 5e-10, 0.0),
        LeverBounds::Exact(fixture_lever(1.0)),
    );
    assert_eq!(long.turn(NAMES, m, short, rd).ok(), Some(Sign::Zero));
    assert_eq!(short.turn(NAMES, m, long, rd).ok(), Some(Sign::Zero));
    // Drawn between them, the direction reads the wedge's far side
    // along it, `|v| / (1/1e3 + 1/1)`: about 2, past the short arm,
    // short of the long one.
    let drawn = Dir::drawn(long, 1.0, short, 1.0).expect("a positive sum");
    let v = (unit(1.0, 0.0, 0.0).get() + unit(1.0, 5e-10, 0.0).get()).norm();
    let far = v / (1.0 / 1e3 + 1.0);
    assert!(
        matches!(drawn.arm(), LeverBounds::Exact(l) if (l.length() - far).abs() < 1e-12),
        "a drawn direction reads its wedge's far side, {far}: {:?}",
        drawn.arm()
    );
}
