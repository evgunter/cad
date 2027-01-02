//! **A draft, a shell and a split ask whether a hole stays inside its face on
//! the face's own plane**, which every corner is on to ε, and not on a plane
//! through one of the corners: two corners that stand off the face on opposite
//! sides are as far from each other's planes as the two together.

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

/// `body` with the plane of its top turned about `at`, a point of it, to rise
/// `rise` ε per unit of x; its corners stay where they are.
fn top_turned(mut body: topo::Body<f64>, at: [f64; 3], rise: f64) -> topo::Body<f64> {
    let top = facing(&body, [0.0, 0.0, 1.0], at);
    let sense = body.get_face(top).unwrap().sense;
    let Ok(geom::Surface::Plane { frame }) = body.face_surface(top) else {
        panic!("the top is flat");
    };
    let tilt = UnitVec3::along(frame.axis() + Vec3::unit_x() * (rise * tol().eps()));
    let [x, y, z] = at;
    let tilted = geom::Surface::Plane {
        frame: geom::Frame::new(Point3::new(x, y, z), tilt.get(), frame.u_ref()),
    };
    let charts = vec![topo::construction::Rechart::new(tilted, top, sense)];
    let specs = body.carried_redescriptions(&charts).unwrap();
    let specs = topo::construction::Redescription::keeping_curves(specs);
    body.set_face_surfaces_describing(charts, &specs, tol())
        .unwrap();
    body
}

/// **A box with a square hole, its top's plane tilted off its corners**, up to
/// 0.9 ε either way: all four walls draft. Red where the hole's corner is read
/// off the plane through a corner of the outline, past a tilt of half an ε: the
/// least tilt passes there as well, and is the control.
#[test]
fn a_box_whose_top_stands_off_its_corners_drafts_round_its_hole() {
    for off in [0.4, 0.55, 0.9] {
        let hole = [(0.4, 0.4), (0.4, 0.6), (0.6, 0.6), (0.6, 0.4)];
        let body = slab(&[&rect((0.0, 1.0), (0.0, 1.0)), &hole], (0.0, 0.5));
        let body = at_rest(top_turned(body, [0.5, 0.5, 0.5], 2.0 * off));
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

const HOLE: [(f64, f64); 4] = [(0.3, 0.3), (0.3, 0.7), (0.7, 0.7), (0.7, 0.3)];

/// Three plates side by side, one with a hole, their heights `up` ε over the
/// middle one's and `down` ε under it, glued: where the last joins, the top
/// is one face.
fn plates(up: f64, down: f64) -> Result<topo::AtRestBody<f64>, topo::BooleanError> {
    let eps = tol().eps();
    let plate = |x: f64| rect((x, x + 1.0), (0.0, 1.0));
    let holed = at_rest::<f64>(slab(&[&plate(0.0), &HOLE], (0.0, 1.0 + up * eps)));
    let middle = at_rest::<f64>(slab(&[&plate(1.0)], (0.0, 1.0)));
    let third = at_rest::<f64>(slab(&[&plate(2.0)], (0.0, 1.0 - down * eps)));
    let glue = |a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>| {
        topo::union(a, b, tol()).map(|out| out.body().unwrap().body.clone())
    };
    // The middle plate first: its top is the one that the others join.
    glue(&glue(&middle, &holed).unwrap(), &third)
}

/// Long plates with a hole at one end, whose tops stand off their corners on
/// opposite sides at the two ends: three glued with their heights an ε apart
/// at most, and one whose top's plane is turned to stand up to 0.9 ε off each
/// end, so that its corners are up to 1.8 ε apart across it.
fn long_plates() -> impl Iterator<Item = topo::AtRestBody<f64>> {
    let glued = [(0.55, 0.4), (0.3, 0.6)].map(|(up, down)| plates(up, down).unwrap());
    let turned = [0.55, 0.6, 0.9].map(|off: f64| {
        let body = slab(&[&rect((0.0, 3.0), (0.0, 1.0)), &HOLE], (0.0, 1.0));
        at_rest(top_turned(body, [1.5, 0.5, 1.0], 2.0 * off / 3.0))
    });
    glued.into_iter().chain(turned)
}

/// **A plate does not join a top that any corner of stands past an ε off its
/// own**: two plates' tops are one face, and the third's top is under an ε off
/// that face's plane and more than one off a corner of it. Each face has to lie
/// on the other's plane at every point, so the union refuses in the band.
#[test]
fn a_third_plate_over_an_eps_off_a_corner_of_the_top_it_meets_refuses() {
    for (up, down) in [(0.55, 0.5), (0.6, 0.6), (0.3, 0.8), (0.9, 0.9)] {
        let refused = plates(up, down).map(|_| ()).unwrap_err();
        let topo::BooleanError::Escalated(asked) = &refused else {
            panic!("{up}, {down}: {refused:?}");
        };
        let asks = topo::VertexFaceRead::Plane.erased();
        assert_eq!(asked.predicate, asks, "{up}, {down}");
    }
}

/// **Long plates whose tops stand off their corners on opposite sides, drafted
/// on each free wall in turn.** Red where the hole's corner is read off the
/// plane through another corner.
#[test]
fn a_long_plate_whose_top_stands_off_its_corners_drafts_on_every_wall() {
    for all in long_plates() {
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

/// **The same plates, hollowed through their top and split beside the
/// hole.** The shell places the hole's offset in its outline and the split's
/// join homes the hole's ring, each on the merged top. Red where either is
/// read off the plane through another corner.
#[test]
fn a_long_plate_whose_top_stands_off_its_corners_shells_and_splits_round_its_hole() {
    let eps = tol().eps();
    let volume = |body: &topo::AtRestBody<f64>| {
        let resolution = topo::test_support::pinned_resolution(tol());
        topo::mass_properties(body, tol(), resolution)
            .unwrap()
            .enclosure
            .volume
    };
    let is =
        |got: f64, want: f64| assert!((got - want).abs() < 20.0 * eps + 1e-12, "{got} for {want}");
    for all in long_plates() {
        let top = facing(&all, [0.0, 0.0, 1.0], [0.5, 0.1, 1.0]);
        let cup =
            crate::common::shell_flat(&all, 0.05, &[top], tol(), geom_core::WorkAllowance::ONE)
                .unwrap();
        // The plates less the hole, less the cavity round the hole's wall.
        is(volume(&cup.body), (3.0 - 0.16) - 0.95 * (2.9 * 0.9 - 0.25));

        let y = Point3::new(0.0, 0.1, 0.0);
        let at = topo::test_support::split_plane(y, geom_core::Vec3::unit_y(), tol());
        let halves = topo::splitting::split(&all, &at, tol()).unwrap();
        is(volume(halves.below.body().unwrap()), 0.3);
        is(volume(halves.above.body().unwrap()), 2.7 - 0.16);
    }
}
