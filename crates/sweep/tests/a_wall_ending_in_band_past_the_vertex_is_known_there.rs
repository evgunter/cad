//! **A wall that ends within ε of the cut's vertex has a known point
//! there.** A cove of radius 1 and 1e-3 rad along a bar, with a block set
//! on the bar's end so that a vertex stands on the cove's rim 5e-7 rad from
//! the wall's end. The cut turns 1e-3 rad about the ruling there: on the
//! short side of the vertex the wall ends 0.5·ε off the plane, and on the
//! other it bows back across it. So points are known on the wall there and
//! none stands on the side its material would thin out on, and the refusal
//! says that, not that no point is known (`[topo.split-face]`,
//! `crates/topo/README.md`).
//!
//! Asked at 1e-9 alone, where the vertex stands clear of the wall's end
//! and that end does not stand clear of the plane.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, extrude};

const SPAN: f64 = 1e-3;
const PAST: f64 = 5e-7;
const TURN: f64 = 1e-3;

fn prism(outline: &[((f64, f64), f64)], depth: f64, tol: Tol) -> topo::AtRestBody<f64> {
    let outline = outline.iter().map(|&((x, y), b)| (Point2::new(x, y), b));
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(outline.collect())]);
    let along = Extrusion::Distance {
        depth,
        side: ExtrudeSide::Along,
        slide: None,
    };
    let body = extrude(&profile.validate(tol).unwrap(), along, tol).unwrap();
    sweep::test_support::finished("a prism", body.body, tol)
}

#[test]
fn a_wall_ending_in_band_past_the_vertex_is_known_there() {
    let tol = Tol::witness();
    if tol.eps() != 1e-9 {
        test_utils::vacuity::stood_down("the cove's end", "the pose is built at 1e-9 alone");
        return;
    }
    let (px, py) = ((SPAN / 2.0).cos(), (SPAN / 2.0).sin());
    let thick = 0.6;
    let bar = prism(
        &[
            ((px, -thick), 0.0),
            ((px + thick, -thick), 0.0),
            ((px + thick, thick), 0.0),
            ((px, thick), 0.0),
            ((px, py), -(SPAN / 4.0).tan()),
            ((px, -py), 0.0),
        ],
        1.0,
        tol,
    );
    let at = PAST - SPAN / 2.0;
    let p = Point3::new(at.cos(), at.sin(), 1.0);
    let (x, y) = ((p.x - 0.1, p.x + 0.3), (p.y, p.y + 0.3));
    let corners = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    let block = prism(&corners.map(|c| (c, 0.0)), 0.2, tol);
    let up = Affine3::translation(Vec3::unit_z());
    let up = geom_core::test_support::rigid(&up, tol);
    let block = topo::transform_rigid(&block, &up).expect("the block set on the bar");
    let block = sweep::test_support::finished("the block", block, tol);
    let topo::BooleanResult::Body(body) = topo::union(&bar, &block, tol).unwrap() else {
        panic!("the bar and the block meet");
    };
    let turned = at + TURN;
    for s in [1.0, -1.0] {
        let normal = Vec3::new(turned.cos(), turned.sin(), 0.0) * s;
        let plane = topo::test_support::split_plane(p, normal, tol);
        let got = topo::split(&body.body, &plane, tol).expect_err("the vertex is in band");
        let got = format!("{got:?}");
        assert!(
            got.contains("KnifeEdgeSideUnread"),
            "normal {s}: {got:.400}"
        );
    }
}
