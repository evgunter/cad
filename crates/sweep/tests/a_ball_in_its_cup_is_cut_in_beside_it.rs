//! **A sphere face takes a cut-in while another face of its own sphere meets
//! it** (`topo::boolean::ops::interior_cuts`). A ball rests in a cup of its own
//! radius, and a plate above meets it in a circle inside its face. The ball is
//! cut along a meridian across that circle, and the boundary of the cup's face
//! runs over the same sphere.
//!
//! Each row unites to a volume in closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, Tol, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{ball_poled, extruded, finished, sketch_at};
use topo::{AtRestBody, NaryMember, NaryOp, SweepStrategy};

use crate::mate2_common::{boolean_body, volume};

/// Poles of the ball and of the cup's sphere, one of them along no axis.
const POLES: [(f64, f64, f64); 4] = [
    (1.0, 0.0, 0.0),
    (0.0, 1.0, 0.0),
    (0.0, 0.0, 1.0),
    (0.3, 0.8, 0.5),
];

fn tol() -> Tol {
    Tol::witness()
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let sides = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    let sides = ProfileLoop::polygon(sides.map(|(x, y)| Point2::new(x, y)));
    finished(
        "a block",
        extruded(sketch_at(z.0), vec![sides], z.1 - z.0, tol()),
        tol(),
    )
}

/// The unit ball about the origin, its pole along `pole`.
fn ball((x, y, z): (f64, f64, f64)) -> AtRestBody<f64> {
    let body = ball_poled(1.0, Vec3::new(0.0, 0.0, 0.0), Vec3::new(x, y, z), tol());
    finished("the ball", body, tol())
}

/// A block up to the height `top`, less the ball whose pole is along `pole`.
fn cup(pole: (f64, f64, f64), top: f64) -> AtRestBody<f64> {
    let block = block((-2.0, 2.0), (-2.0, 2.0), (-2.0, top));
    boolean_body(topo::subtract(&block, &ball(pole), tol()).expect("the cup")).body
}

/// The volume of the unit ball above the height `z`.
fn above(z: f64) -> f64 {
    PI * (1.0 - z).powi(2) * (2.0 + z) / 3.0
}

fn assert_volume(label: &str, body: &AtRestBody<f64>, want: f64) {
    let v = volume(body);
    assert!((v - want).abs() <= 1e-9 * want, "{label}: {v}, want {want}");
}

/// `members` united in one operation, in the order given.
fn united(label: &str, members: [&AtRestBody<f64>; 3]) -> AtRestBody<f64> {
    let members = members.map(|body| NaryMember::<f64> { body, rank: 0 });
    let run = topo::nary_boolean(NaryOp::Union, &members, SweepStrategy::Realized, tol());
    run.result()
        .unwrap_or_else(|| panic!("{label}: builds, got {:?}", run.end))
        .body
        .clone()
}

/// **The ball, its cup and a plate that overlaps the ball unite in all six
/// orders**, the ball and the cup on one chart. Where the plate comes before
/// the ball, one step meets the cup's sphere and cuts the ball in, and the
/// piece that the cut makes is on the cup's sphere as the whole face is.
#[test]
fn a_ball_its_cup_and_a_plate_unite_in_every_order() {
    const ORDERS: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for top in [-0.3, 0.4] {
        let want = 16.0 * (top + 2.0) + above(top) + 0.7 * 3.24 - above(0.8);
        for pole in POLES {
            let plate = block((-0.9, 0.9), (-0.9, 0.9), (0.8, 1.5));
            let members = [cup(pole, top), ball(pole), plate];
            for order in ORDERS {
                let label = format!("cup to {top}, pole {pole:?}, {order:?}");
                let built = united(&label, order.map(|m| &members[m]));
                assert_volume(&label, &built, want);
            }
        }
    }
}

/// **A clamp round a ball, one body**: a cup below, a plate above that the
/// ball reaches into, and a post that joins them. The pair unites in both
/// orders, wherever the two spheres' poles stand.
#[test]
fn a_clamp_and_the_ball_in_it_unite() {
    let post = block((-2.0, -1.1), (-0.9, 0.9), (-0.3, 1.5));
    let plate = block((-1.1, 0.9), (-0.9, 0.9), (0.8, 1.5));
    let want = 16.0 * 1.7 + above(-0.3) + 0.9 * 1.8 * 1.8 + 2.0 * 1.8 * 0.7 - above(0.8);
    for seat in POLES {
        let held = boolean_body(topo::union(&cup(seat, -0.3), &post, tol()).expect("the post"));
        let clamp = boolean_body(topo::union(&held.body, &plate, tol()).expect("the plate")).body;
        for pole in POLES {
            let ball = ball(pole);
            for (order, [x, y]) in [
                ("the clamp first", [&clamp, &ball]),
                ("the ball first", [&ball, &clamp]),
            ] {
                let label = format!("seat {seat:?}, ball {pole:?}, {order}");
                let united = topo::union(x, y, tol())
                    .unwrap_or_else(|e| panic!("{label}: builds, got {e:?}"));
                assert_volume(&label, &boolean_body(united).body, want);
            }
        }
    }
}

/// **A step of a fold cuts in either of its operands.** The clamp's two parts
/// are one member, and a block apart from both makes three, so the step that
/// joins the ball and the clamp is handed their pair. The ball is the body so
/// far in one order and the next member in the other.
#[test]
fn a_fold_cuts_in_the_body_so_far_and_the_next_member() {
    let plate = block((-0.9, 0.9), (-0.9, 0.9), (0.8, 1.5));
    let apart = block((5.0, 6.0), (0.0, 1.0), (0.0, 1.0));
    let want = 16.0 * 1.7 + above(-0.3) + 0.7 * 3.24 - above(0.8) + 1.0;
    for pole in POLES {
        let cup = cup(pole, -0.3);
        let held = boolean_body(topo::union(&cup, &plate, tol()).expect("the two apart")).body;
        let ball = ball(pole);
        for (order, members) in [
            ("the ball first", [&ball, &held, &apart]),
            ("the ball second", [&held, &ball, &apart]),
        ] {
            let label = format!("pole {pole:?}, {order}");
            assert_volume(&label, &united(&label, members), want);
        }
    }
}

/// **The cut's first meridian lies along the rim of the face on its own
/// sphere.** The cup stands on one side of the ball, its rim in the plane that
/// holds the ball's poles and the middle of the plate's circle.
#[test]
fn a_ball_is_cut_in_beside_a_rim_through_its_poles() {
    let below = 4.0 * PI / 3.0 - above(0.4);
    let want = 2.0 * 4.0 * 2.4 - below / 2.0 + 4.0 * PI / 3.0 + 0.7 * 3.24 - above(0.8);
    let side = block((-2.0, 0.0), (-2.0, 2.0), (-2.0, 0.4));
    let plate = block((-0.9, 0.9), (-0.9, 0.9), (0.8, 1.5));
    for seat in POLES {
        let cup = boolean_body(topo::subtract(&side, &ball(seat), tol()).expect("the cup")).body;
        let held = boolean_body(topo::union(&cup, &plate, tol()).expect("the two apart")).body;
        for pole in POLES {
            let ball = ball(pole);
            for (order, [a, b]) in [
                ("the cup first", [&held, &ball]),
                ("the ball first", [&ball, &held]),
            ] {
                let label = format!("seat {seat:?}, ball {pole:?}, {order}");
                let united = topo::union(a, b, tol())
                    .unwrap_or_else(|e| panic!("{label}: builds, got {e:?}"));
                assert_volume(&label, &boolean_body(united).body, want);
            }
        }
    }
}
