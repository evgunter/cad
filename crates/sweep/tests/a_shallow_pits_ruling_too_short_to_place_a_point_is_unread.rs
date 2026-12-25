//! **A ruling with no point placed on it is unread, and is not passed as no
//! knife edge.** A shallow conical pit, five wide to one deep, cut off level
//! `11·ε` above its apex: what is left of its wall is a cone with rulings
//! 56 ε long. Cut through the apex by a plane that holds none of the pit's
//! edges, the ruling the cut makes has no point decided in the face, so the
//! split refuses it as unread (`KnifeEdgeUnread`; `[topo.split-face]`,
//! `crates/topo/README.md`).
//!
//! Red, on a later refusal, where a wedge with no known point passes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};

const SLOPE: f64 = 5.0;
const DEEP: f64 = 0.5;

#[test]
fn a_shallow_pits_ruling_too_short_to_place_a_point_is_unread() {
    let tol = Tol::witness();
    if tol.eps() < 1e-9 {
        test_utils::vacuity::stood_down("the shallow pit", "the pose is built at 1e-9 and 1e-6");
        return;
    }
    let block = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 2.0),
        (2.0, DEEP + 2.0 / SLOPE),
        (0.0, DEEP),
    ];
    let block = block.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let block = sweep::test_support::revolved_about_y(block, sweep::Revolution::Full, tol);
    let block = sweep::test_support::finished("the block", block, tol);
    let level = Point3::new(0.0, DEEP + 11.0 * tol.eps(), 0.0);
    let level = topo::test_support::split_plane(level, Vec3::unit_y(), tol);
    let cut = topo::split(&block, &level, tol).expect("the block cut off level");
    let pit = cut.below.body().expect("the part under the level");

    let (sin, cos) = 0.1_f64.sin_cos();
    let long = SLOPE.hypot(1.0);
    let ruling = Vec3::new(SLOPE * cos, 1.0, SLOPE * sin) * (1.0 / long);
    let square = Vec3::new(cos, -SLOPE, sin) * (1.0 / long);
    let about = Vec3::new(-sin, 0.0, cos);
    for s in [1.0, -1.0] {
        let (turn, tilt) = 0.5_f64.sin_cos();
        let normal = (square * tilt + about * turn - ruling * 0.3).normalize() * s;
        let plane = topo::test_support::split_plane(Point3::new(0.0, DEEP, 0.0), normal, tol);
        let got = topo::split(pit, &plane, tol).expect_err("the ruling is unread");
        let got = format!("{got:?}");
        assert!(got.contains("KnifeEdgeUnread"), "normal {s}: {got:.400}");
    }
}
