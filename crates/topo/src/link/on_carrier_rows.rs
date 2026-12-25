#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{
    Bound, CurvedUnread, Dir, FaceSector, LineEnds, Link, LinkFace, Reading, TangentFan,
    TouchUnread, TouchVerdict, rest,
};
use crate::EdgeKey;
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

/// How [`edge_across_a_rim`]'s prism edge ends.
#[derive(Clone, Copy, Debug)]
struct Ends {
    /// Its vertices above the rim, beside the post's wall, and below it.
    above: Point3<f64>,
    below: Point3<f64>,
    /// The faces' rays run to these vertices; else they hold no point.
    held: bool,
}

/// **A prism's edge lying on a post's ruling, over its rim**: the post of
/// radius 1 about `z` through `(−1, 0)`, over `z ≥ 0`, held at the origin
/// inside its bottom rim; the prism beyond it in `x > 0`, a right wedge
/// whose edge runs along `z` past the rim, the origin inside it. The solid
/// touches itself along the ruling over the rim.
fn edge_across_a_rim(ends: Ends) -> TouchVerdict {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut keys = slotmap::SlotMap::<EdgeKey, ()>::with_key();
    let (rim, edge) = (keys.insert(()), keys.insert(()));
    let p = Point3::origin();
    let bound = |edge, line, bend| Bound {
        edge,
        line,
        circle: !line,
        bend,
    };
    let half = |surface, m: Vec3<f64>, along, edge, ends| {
        let fan = TangentFan::Edge {
            along: UnitVec3::squared(along),
            error: None,
            way: None,
            reach: LeverBounds::Exact(fixture_lever(2.0)),
            edge,
            ends,
        };
        let along_sense = geom_brep::FaceSense::ALONG;
        FaceSector::tangent(surface, along_sense, m, p, fan, band).expect("a half plane")
    };
    let plane = |m: Vec3<f64>, u| geom::Surface::Plane {
        frame: geom::Frame::new(p, m, u),
    };
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let wall = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(-1.0, 0.0, 0.0), z, x),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    };
    let arc = bound(rim, false, -x);
    let line = bound(edge, true, Vec3::zero());
    let to = |ahead, behind| ends.held.then_some(LineEnds { ahead, behind });
    let (up, down) = (to(ends.above, ends.below), to(ends.below, ends.above));
    let (one, two) = ((y - x).normalize(), (-y - x).normalize());
    let pieces = vec![
        half(wall, x, y, arc, None),
        half(plane(-z, x), -z, -y, arc, None),
        half(plane(one, z), one, z, line, up),
        half(plane(two, z), two, -z, line, down),
    ];
    rest::one_material_tangent(&Link::of_tangent(p, pieces).expect("a link"), band)
}

/// **A line edge that holds the touch inside it runs to its own vertex
/// each way** ([`LineEnds`]). Over the rim it lies on the post's ruling
/// where its vertex above is on the wall, and the touch rests; its vertex
/// below is beside no wall, and is not read. With its vertex above a tenth
/// off the wall, or with no vertex known, the ray over the rim is no
/// ruling and the touch is not read. The two rows with one vertex off the
/// line are no straight edge's: they say which vertex is read. Red where
/// the two ends are taken for each other, or a ray is read as a ruling
/// without its vertex.
#[test]
fn a_line_edge_held_inside_runs_to_its_own_vertex_each_way() {
    let on = |z| Point3::new(0.0, 0.0, z);
    let off = |z| Point3::new(0.1, 0.0, z);
    for (above, below) in [(on(2.0), on(-1.0)), (on(2.0), off(-1.0))] {
        let got = edge_across_a_rim(Ends {
            above,
            below,
            held: true,
        });
        assert!(
            matches!(got, TouchVerdict::Rest(_)),
            "{above:?}, {below:?}: {got:?}"
        );
    }
    let unread = TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable));
    for (above, below, held) in [(off(2.0), on(-1.0), true), (on(2.0), on(-1.0), false)] {
        let got = edge_across_a_rim(Ends { above, below, held });
        assert_eq!(got, unread, "{above:?}, {below:?}, held {held}");
    }
}
