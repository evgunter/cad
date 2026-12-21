#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Dir, LinkFace, Reading, rest};
use geom_brep::LeverBounds;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

/// **A ray along a cylinder's ruling is read on the carrier by a real
/// point, which only a line edge's departure has.** A cylinder of
/// radius 1 about `z` through `(−1, 0, 0)`, so its ruling through the
/// origin runs along `z`, its tangent plane there `x = 0` (outward
/// `+x`). A line edge along the ruling, its far vertex `(0, 0, 2)` on
/// the carrier, lies on it; a curved bound leaving along the same
/// ruling (its departure has no far vertex) is not read as one, and
/// falls to the reading one order down: the picture of directions
/// holds no point on a curve's tangent to read against the carrier.
#[test]
fn a_line_bound_along_a_ruling_lies_on_the_carrier_and_a_curved_one_is_not_read_there() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let rd = Reading::plain(band);
    let face = LinkFace {
        surface: geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(-1.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, tol),
        },
        sense: geom_brep::FaceSense::ALONG,
        clear: None,
        tangent: None,
    };
    let (p, m) = (Point3::origin(), Vec3::unit_x());
    let up = UnitVec3::squared(Vec3::unit_z());
    let line = Dir::row_line(p, Vec3::new(0.0, 0.0, 2.0));
    assert!(
        rest::on_carrier(&face, (p, m), line, rd),
        "a line edge along the ruling"
    );
    let curved = Dir::at(up, LeverBounds::Exact(fixture_lever(2.0)));
    assert!(
        !rest::on_carrier(&face, (p, m), curved, rd),
        "a curved bound tangent to the ruling"
    );
}
