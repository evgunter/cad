#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{CornerTurn, Dir, Picture, Reading, Sign, corner_fan};
use geom_brep::LeverBounds;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Point3, UnitVec3, Vec3};

fn band() -> Band {
    Band::new(1e-9, 1.5e-9).unwrap()
}

fn at(x: f64, y: f64, arm: f64) -> Dir<f64> {
    Dir::at(
        UnitVec3::squared(Vec3::new(x, y, 0.0)),
        LeverBounds::Exact(fixture_lever(arm)),
    )
}

/// **A corner whose two reaches differ by 1e3, a third direction read
/// against each**: the long bound reaches 1e3, the short one 1, and a
/// direction of reach 1e3 standing `1e-11` off the short one's line
/// and off the long one's. Each decision is levered at the lesser of
/// the two arms it compares: against the long bound at 1e3 (a turn of
/// `1e-8`, definite), against the short one at 1 (`1e-11`, Zero). A
/// lever of the whole cone (its least reach, 1) would read both Zero.
/// A corner past half a turn reads its turned directions at the lesser
/// of its bounds, 1, whichever bound is long (`Dir::lesser_of`). Red
/// under the mutants that lever a turn at its ray's extent alone or at
/// the read direction's alone, and that take `lesser_of`'s first extent.
#[test]
fn a_turn_is_read_at_the_lesser_arm_and_a_corners_turned_rays_at_its_lesser_bound() {
    let m = Vec3::new(0.0, 0.0, 1.0);
    let rd = Reading::plain(band());
    let p = Point3::origin();
    let long = at(1.0, 0.0, 1e3);
    let short = at(-1.0, 0.0, 1.0);
    let third = at(1.0, 1e-11, 1e3);
    assert_eq!(
        Picture::turn(long, p, m, third, rd.into()).ok(),
        Some(Sign::Positive),
        "against the long bound, at its arm 1e3"
    );
    let near_short = at(-1.0, 1e-11, 1e3);
    assert_eq!(
        Picture::turn(short, p, m, near_short, rd.into()).ok(),
        Some(Sign::Zero),
        "against the short bound, at its arm 1"
    );
    let Ok(CornerTurn::Fan(fan)) =
        corner_fan(p, m, (long, short), [Some(Vec3::zero()); 2], false, band())
    else {
        panic!("half a turn is a fan")
    };
    for (a, b) in &fan {
        for d in [a, b] {
            let is_bound = [long, short].iter().any(|b| d.unit().is_exactly(b.unit()));
            if !is_bound {
                assert!(
                    matches!(d.arm(), LeverBounds::Exact(l) if l.length() == 1.0),
                    "a turned direction takes the lesser arm: {:?}",
                    d.arm()
                );
            }
        }
    }
}
