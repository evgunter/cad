//! **A draft asks whether a hole stays inside its face on the face's own
//! plane**, which every corner is on to ε, and not on a plane through one of
//! the corners: two corners that stand off the face on opposite sides are as
//! far from each other's planes as the two together.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::draft_scene::{at_rest, facing, from_level, rect, slab, tol};
use geom_core::{Point3, UnitVec3, Vec3};
use topo::construction::Construct as _;

/// The body that a draft of `wall` by `angle` about the floor leaves is at rest
/// and of volume `want`, to a few ε of a part this size.
fn drafts_to(body: &topo::AtRestBody<f64>, walls: &[topo::FaceKey], angle: f64, want: f64) {
    let drafted = topo::draft_faces(body, walls, from_level(0.0, angle), tol())
        .unwrap_or_else(|e| panic!("{walls:?}: {e:?}"));
    topo::validate_geometric(&drafted.body, tol()).unwrap();
    let resolution = topo::test_support::pinned_resolution(tol());
    let got = topo::mass_properties(&drafted.body, tol(), resolution)
        .unwrap()
        .enclosure
        .volume;
    assert!(
        (got - want).abs() < 20.0 * tol().eps() + 1e-12,
        "{walls:?}: {got} for {want}"
    );
}

/// **A box with a square hole, its top's plane tilted off its corners**, up to
/// 0.9 ε either way: all four walls draft. Red where the hole's corner is read
/// off the plane through a corner of the outline, past a tilt of half an ε.
#[test]
fn a_box_whose_top_stands_off_its_corners_drafts_round_its_hole() {
    for off in [0.4, 0.55, 0.9] {
        let hole = [(0.4, 0.4), (0.4, 0.6), (0.6, 0.6), (0.6, 0.4)];
        let mut body: topo::Body<f64> = slab(&[&rect((0.0, 1.0), (0.0, 1.0)), &hole], (0.0, 0.5));
        let top = facing(&body, [0.0, 0.0, 1.0], [0.5, 0.5, 0.5]);
        let sense = body.get_face(top).unwrap().sense;
        let Ok(geom::Surface::Plane { frame }) = body.face_surface(top) else {
            panic!("the top is flat");
        };
        let tilt = UnitVec3::along(frame.axis() + Vec3::unit_x() * (2.0 * off * tol().eps()));
        let tilted = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.5, 0.5, 0.5), tilt.get(), frame.u_ref()),
        };
        let charts = vec![topo::construction::Rechart::new(tilted, top, sense)];
        let specs = body.carried_redescriptions(&charts).unwrap();
        let specs = topo::construction::Redescription::keeping_curves(specs);
        body.set_face_surfaces_describing(charts, &specs, tol())
            .unwrap();
        let body = at_rest(body);
        let walls = [
            ([1.0, 0.0, 0.0], [1.0, 0.5, 0.25]),
            ([-1.0, 0.0, 0.0], [0.0, 0.5, 0.25]),
            ([0.0, 1.0, 0.0], [0.5, 1.0, 0.25]),
            ([0.0, -1.0, 0.0], [0.5, 0.0, 0.25]),
        ]
        .map(|(n, at)| facing(&body, n, at));
        // Its section is a square of side `1 - 2·z·tan`, less the hole.
        let tan = 0.1_f64.tan();
        let side = 1.0 - tan;
        let outline = (1.0 - side.powi(3)) / (6.0 * tan);
        drafts_to(&body, &walls, 0.1, outline - 0.04 * 0.5);
    }
}

/// **Three plates side by side, one with a hole, their heights under an ε
/// apart, drafted on each free wall in turn.** The union reads the three tops
/// as one face, which stands off the outer two's corners on opposite sides. Red
/// where the hole's corner is read off the plane through another corner.
#[test]
fn plates_glued_at_heights_under_eps_apart_draft_on_every_wall() {
    let eps = tol().eps();
    for (up, down) in [(0.55, 0.5), (0.6, 0.6), (0.3, 0.8), (0.9, 0.9)] {
        let hole = [(0.3, 0.3), (0.3, 0.7), (0.7, 0.7), (0.7, 0.3)];
        let plate = |x: f64| rect((x, x + 1.0), (0.0, 1.0));
        let holed = at_rest::<f64>(slab(&[&plate(0.0), &hole], (0.0, 1.0 + up * eps)));
        let middle = at_rest::<f64>(slab(&[&plate(1.0)], (0.0, 1.0)));
        let third = at_rest::<f64>(slab(&[&plate(2.0)], (0.0, 1.0 - down * eps)));
        let glue = |a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>| {
            let out = topo::union(a, b, tol()).unwrap();
            out.body().unwrap().body.clone()
        };
        // The middle plate first: its top is the one that the others join.
        let all = glue(&glue(&middle, &holed), &third);
        for (n, at, wide) in [
            ([1.0, 0.0, 0.0], [3.0, 0.5, 0.5], 1.0),
            ([-1.0, 0.0, 0.0], [0.0, 0.5, 0.5], 1.0),
            ([0.0, 1.0, 0.0], [1.5, 1.0, 0.5], 3.0),
            ([0.0, -1.0, 0.0], [1.5, 0.0, 0.5], 3.0),
        ] {
            let wall = facing(&all, n, at);
            let want = 3.0 - 0.16 - wide * 0.05_f64.tan() / 2.0;
            drafts_to(&all, &[wall], 0.05, want);
        }
    }
}
