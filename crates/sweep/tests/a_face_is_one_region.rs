//! **A union leaves no planar face of two regions, whatever order its members
//! come in.** Members that meet a face's boundary at one point from two sides
//! cut the face apart there: a post between a wall and its plate's edge, a rod
//! bridged onto a plate, two walls that close a ring at a corner. Each scene
//! is united in every order, and each order gives the counts and the volume
//! of the others, and a mesh.
//!
//! The mesher is the reader that no other row replaces: a face of two regions
//! in one passes every tier of the validator where its touch is recorded.
#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use profile::Profile;
use sweep::test_support::{brick, finished, sketch_at};
use topo::test_support as fixtures;
use topo::{AtRestBody, Body, BooleanBody, BooleanOp, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// The prism of `profile`, drawn in the plane of `y` and `z`, along `x`.
fn prism(profile: &[(f64, f64)], x: (f64, f64)) -> AtRestBody<f64> {
    let mut body = Body::<f64>::new();
    let at = |y, z, x| Point3::new(x, y, z);
    let geometry = fixtures::FaceGeometry::Certified;
    fixtures::prism_ops(&mut body, profile, x, at, geometry, tol());
    fixtures::describe_as_intersections(&mut body, tol());
    finished("a prism", body, tol())
}

/// The rectangle over `z` and `x`, as [`prism`] takes a profile.
fn rect(z: (f64, f64), x: (f64, f64)) -> Vec<(f64, f64)> {
    vec![(z.0, x.0), (z.1, x.0), (z.1, x.1), (z.0, x.1)]
}

/// The round rod about `(x, y)` along `z`, from `from` by `height`.
fn rod((x, y): (f64, f64), radius: f64, (from, height): (f64, f64)) -> AtRestBody<f64> {
    let circle =
        [(x + radius, 1.0), (x - radius, 1.0)].map(|(x, bulge)| (Point2::new(x, y), bulge));
    let circle = profile::test_support::bulge_loop(circle.to_vec());
    let disc = Profile::new(sketch_at(from), vec![circle])
        .validate(tol())
        .unwrap();
    let along = sweep::Extrusion::straight(height, sweep::ExtrudeSide::Along);
    let body: Body<f64> = sweep::extrude(&disc, along, tol())
        .unwrap()
        .body
        .into_body();
    finished("a rod", body, tol())
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn unite(label: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> BooleanBody<f64> {
    match topo::boolean_op_with(BooleanOp::Union, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(body)) => body,
        Ok(_) => panic!("{label}: a union of solids is a body"),
        Err(why) => panic!("{label}: {why}"),
    }
}

/// `[vertices, edges, faces]`, and the volume.
type Counts = ([usize; 3], f64);

/// Unites `members` in each order, and holds each result to `counts`.
#[track_caller]
fn every_order(scene: &str, members: [AtRestBody<f64>; 3], (counts, volume): Counts) {
    for [i, j, k] in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let label = format!("{scene}, {i} {j} {k}");
        let two = unite(&label, &members[i], &members[j]);
        let all = unite(&label, &two.body, &members[k]);
        let body = &all.body;
        assert_eq!(
            [
                body.vertices().count(),
                body.edges().count(),
                body.faces().count()
            ],
            counts,
            "{label}: vertices, edges and faces"
        );
        let got = fixtures::pinned_volume(&label, body, tol()).volume;
        assert!((got - volume).abs() < 1e-9, "{label}: volume {got}");
        assert_eq!(
            topo::validate_pseudomanifold(body, all.contacts(), tol()),
            Ok(()),
            "{label}"
        );
        if let Err(why) = mesh::tessellate(body, 1e-2, tol()) {
            panic!("{label}: no mesh: {why:?}");
        }
    }
}

/// The square on its corner whose corners are at `(1, 5)`, `(2, 4)`,
/// `(3, 5)` and `(2, far)`: at `x = 4` it touches the wall.
fn post(far: f64, up: (f64, f64)) -> AtRestBody<f64> {
    prism(&[(1.0, 5.0), (2.0, 4.0), (3.0, 5.0), (2.0, far)], up)
}

/// **A post between a wall and an edge of the slab under both** cuts the
/// slab's top in two there: at the slab's edge, and on the slab's top where
/// the slab stands beside the wall.
#[test]
fn a_post_between_a_wall_and_an_edge_parts_the_top_under_it() {
    let block = || prism(&rect((0.0, 4.0), (0.0, 4.0)), (0.0, 3.0));
    let plate = |x| prism(&rect((0.0, 4.0), (0.0, 6.0)), x);
    let post = || post(6.0, (0.0, 3.0));
    let whole = ([20, 32, 14], 78.0);
    every_order("under", [block(), plate((-1.0, 0.0)), post()], whole);
    every_order("beside", [block(), plate((3.0, 4.0)), post()], whole);
}

/// [`a_post_between_a_wall_and_an_edge_parts_the_top_under_it`], of a post
/// higher than the wall, and with the slab short of the wall's end. Where the
/// wall's side is drawn with a corner at the touch, the two passes meet at
/// two vertices.
#[test]
fn a_post_of_another_height_or_reach_parts_the_top_alike() {
    let block = || prism(&rect((0.0, 4.0), (0.0, 4.0)), (0.0, 3.0));
    let under = || prism(&rect((0.0, 4.0), (0.0, 6.0)), (-1.0, 0.0));
    let reach = || post(6.0, (0.0, 3.0));
    let tall = post(6.0, (0.0, 5.0));
    every_order("tall", [block(), under(), tall], ([20, 32, 14], 82.0));
    let short = prism(&rect((0.0, 3.5), (0.0, 5.5)), (-1.0, 0.0));
    every_order("short", [block(), short, reach()], ([25, 40, 17], 73.25));
    every_order(
        "at a corner of the wall",
        [
            prism(
                &[(0.0, 0.0), (4.0, 0.0), (4.0, 4.4), (2.0, 4.0), (0.0, 4.4)],
                (0.0, 3.0),
            ),
            under(),
            prism(
                &[(1.4, 5.0), (2.0, 4.0), (2.6, 5.0), (2.0, 6.0)],
                (0.0, 3.0),
            ),
        ],
        ([21, 34, 15], 78.0),
    );
}

/// **A post within the tolerance of the wall and not on it** refuses in the
/// two orders that leave the slab's top to divide, and says what was not read.
/// The one touch is divided before the other is found unread, so the gate is
/// not asked about the body in between: it would call it damaged.
#[test]
fn a_post_nearly_on_the_wall_refuses_by_what_was_not_read() {
    // Up to half the tolerance the touch is read and the top is divided.
    let near = 0.75 * tol().eps();
    let members = [
        prism(&rect((0.0, 4.0), (0.0, 4.0)), (0.0, 3.0)),
        prism(
            &[(1.0, 5.0), (2.0, 4.0 + near), (3.0, 5.0), (2.0, 6.0)],
            (0.0, 3.0),
        ),
    ];
    let plate = prism(&rect((0.0, 4.0), (0.0, 6.0)), (-1.0, 0.0));
    for [i, j] in [[0, 1], [1, 0]] {
        let two = unite("the wall and the post", &members[i], &members[j]);
        let sweep = topo::SweepStrategy::Realized;
        let got = topo::boolean_op_with(BooleanOp::Union, &two.body, &plate, sweep, tol());
        assert!(
            matches!(
                got,
                Err(topo::BooleanError::FaceCutApart {
                    gap: topo::CutApartGap::Unread(_),
                    ..
                })
            ),
            "{i} {j}: {got:?}"
        );
    }
}

/// **A post that touches the wall alone** leaves the slab's top one region,
/// whose outline runs round the post: no hole of it touches the outline.
#[test]
fn a_post_touching_the_wall_alone_leaves_the_top_whole() {
    let block = prism(&rect((0.0, 4.0), (0.0, 4.0)), (0.0, 3.0));
    let plate = prism(&rect((0.0, 4.0), (0.0, 6.0)), (-1.0, 0.0));
    let short = post(5.5, (0.0, 3.0));
    every_order("wall alone", [block, plate, short], ([20, 31, 13], 76.5));
}

/// **Two walls that close a ring at a corner** leave the slab inside it a
/// face of its own, where they join along a face at the ring's far side.
#[test]
fn walls_closing_a_ring_at_a_corner_leave_a_face_inside() {
    let wall = |outline: &[(f64, f64)]| prism(outline, (0.0, 1.0));
    let joined = [
        prism(&rect((0.0, 8.0), (0.0, 8.0)), (-1.0, 0.0)),
        wall(&[
            (1.0, 4.0),
            (1.0, 1.0),
            (7.0, 1.0),
            (7.0, 4.0),
            (6.0, 4.0),
            (6.0, 2.0),
            (2.0, 2.0),
        ]),
        wall(&[
            (1.0, 4.0),
            (2.0, 6.0),
            (6.0, 6.0),
            (6.0, 4.0),
            (7.0, 4.0),
            (7.0, 7.0),
            (1.0, 7.0),
        ]),
    ];
    every_order("joined", joined, ([27, 42, 18], 82.0));
}

/// **Two walls that close a ring at two corners** leave a face inside it too.
#[test]
fn walls_closing_a_ring_at_two_corners_leave_a_face_inside() {
    let wall = |outline: &[(f64, f64)]| prism(outline, (0.0, 1.0));
    let twice = [
        prism(&rect((0.0, 8.0), (0.0, 8.0)), (-1.0, 0.0)),
        wall(&[
            (1.0, 4.0),
            (1.0, 1.0),
            (7.0, 1.0),
            (7.0, 4.0),
            (6.0, 2.0),
            (2.0, 2.0),
        ]),
        wall(&[
            (1.0, 4.0),
            (2.0, 6.0),
            (6.0, 6.0),
            (7.0, 4.0),
            (7.0, 7.0),
            (1.0, 7.0),
        ]),
    ];
    every_order("twice", twice, ([30, 48, 21], 80.0));
}

/// **A rod bridged onto a plate** leaves the bridge's underside two horns
/// that meet inside two edges, the plate's line and the rod's half circle.
#[test]
fn a_bridged_rod_parts_the_bridges_underside() {
    let members = [
        block((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0)),
        rod((0.0, 2.5), 0.5, (0.25, 0.5)),
        block((-1.0, 1.0), (1.0, 2.5), (0.6, 1.6)),
    ];
    let volume = 18.2 + 0.85 * core::f64::consts::PI / 8.0;
    every_order("the rod", members, ([27, 42, 17], volume));
}

/// **A wedge in the corner of two others** (its scene came from
/// `work/boxfinish`): three walls whose tops lie at two heights.
#[test]
fn a_wedge_in_the_corner_of_two_others_parts_the_top_under_it() {
    let members = [
        prism(&rect((1.0, 1.5), (0.75, 1.0)), (1.0, 1.25)),
        prism(&[(0.75, 0.5), (1.25, 0.5), (1.25, 0.75)], (1.0, 1.25)),
        prism(&[(0.25, 0.0), (1.5, 0.0), (1.5, 1.0)], (0.75, 1.0)),
    ];
    every_order("the wedge", members, ([22, 36, 16], 0.203125));
}

/// **A face that touches itself with the void between stays one**, and its
/// touch a record: the end of two rods that touch along a line, bridged along
/// their whole length. A census handed no record finds the tangent point of
/// the two rims on each end. The rods stand along y, so that it lies inside
/// the rims' arcs.
#[test]
fn a_face_touching_itself_across_the_void_stays_one() {
    let z = (0.0, 2.0);
    let two = unite(
        "the rods",
        &rod((0.0, -1.0), 1.0, z),
        &rod((0.0, 1.0), 1.0, z),
    );
    let all = unite("the bridge", &two.body, &block((0.5, 1.5), (-1.0, 1.0), z));
    let ends = (all.body.faces())
        .filter(|&(_, f)| {
            let around = all.body.loop_vertices(f.outer).unwrap();
            let height = |v| {
                let point = all.body.get_vertex(v).unwrap().point;
                all.body.get_point(point).unwrap().z
            };
            around
                .windows(2)
                .all(|w| (height(w[0]) - height(w[1])).abs() < 1e-9)
        })
        .count();
    assert_eq!(ends, 2, "one face an end");
    assert_eq!(all.contacts().edge_edge().count(), 2, "a record an end");
    for (a, b) in all.contacts().edge_edge() {
        let at = fixtures::edges_meet_at_a_point(&all.body, a, b, tol()).unwrap();
        assert!(at.x.hypot(at.y) < 1e-9, "at the rods' line: {at:?}");
    }
    assert_eq!(
        topo::validate_pseudomanifold(&all.body, all.contacts(), tol()),
        Ok(())
    );
    let none = topo::ContactRecords::default();
    let found = topo::validate_pseudomanifold(&all.body, &none, tol()).unwrap_err();
    let rims = found.iter().filter(|e| {
        matches!(
            e,
            topo::ValidationError::UnrecordedContact {
                contact: topo::CensusContact::EdgeEdgeCross { .. },
                ..
            }
        )
    });
    assert_eq!(rims.count(), 2, "{found:?}");
}
