//! **A body cut in two is the body again when its halves unite.** The
//! halves share the cut's faces and the rim round them, and either lies
//! on the other all along the seam, so the join decides its roles off
//! the shared rim alone:
//!
//! - the region beside a chord that runs along the other half's rim is
//!   read against that rim's wedge (`boolean::join`'s `wedge_side`);
//! - a rim that is a ring of a cylinder, sphere, cone or torus face closes
//!   by the rim's own curve (`RingClosure::AlongEdge`).
//!
//! Every union is held to tier 3, tier 3′ and the whole body's
//! closed-form volume, in both orders.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled, brick, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

use crate::common::oracles::{ball_volume, cap_volume};

type Out = Result<BooleanResult<f64>, BooleanError>;

const X: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
const Y: Vec3<f64> = Vec3::new(0.0, 1.0, 0.0);
const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);

fn tol() -> Tol {
    Tol::witness()
}

fn rest(what: &str, body: Body<f64>) -> AtRestBody<f64> {
    finished(what, body, tol())
}

/// The body's volume, and what may part it from the exact one: the
/// bracket the reading certifies, and no more than a millionth where a
/// coarse ε leaves that wide; with the rounding of a closed form.
fn volume_of(body: &AtRestBody<f64>) -> (f64, f64) {
    let read = topo::test_support::pinned_volume("the measured body", body, tol());
    (read.volume, read.volume_pad.min(1e-6) + 1e-9 * read.volume)
}

/// `out` is a body at tiers 3 and 3′ of volume `want`.
fn assert_body(label: &str, out: Out, want: f64) -> AtRestBody<f64> {
    let body = match out {
        Ok(BooleanResult::Body(b)) => {
            topo::validate_geometric(&b.body, tol())
                .unwrap_or_else(|e| panic!("{label}: tier 3: {e:?}"));
            topo::validate_pseudomanifold(&b.body, b.contacts(), tol())
                .unwrap_or_else(|e| panic!("{label}: tier 3′: {e:?}"));
            b.body
        }
        out => panic!("{label}: wanted a body, got {out:?}"),
    };
    let (v, slack) = volume_of(&body);
    assert!(
        (v - want).abs() <= slack,
        "{label}: volume {v}, not {want} within {slack}"
    );
    body
}

/// `whole ∖ tool` and `whole ∩ tool`, the second of volume `shared`.
fn halves(
    pose: &str,
    (whole, volume): (Body<f64>, f64),
    tool: Body<f64>,
    shared: f64,
) -> [(AtRestBody<f64>, f64); 2] {
    let (whole, tool) = (rest("the whole", whole), rest("the tool", tool));
    let near = topo::subtract(&whole, &tool, tol());
    let far = topo::intersect(&whole, &tool, tol());
    let left = volume - shared;
    [
        (
            assert_body(&format!("{pose}: whole ∖ tool"), near, left),
            left,
        ),
        (
            assert_body(&format!("{pose}: whole ∩ tool"), far, shared),
            shared,
        ),
    ]
}

/// The halves unite in both orders.
fn assert_unites(pose: &str, [(near, vn), (far, vf)]: &[(AtRestBody<f64>, f64); 2]) {
    assert_body(
        &format!("{pose}: near ∪ far"),
        topo::union(near, far, tol()),
        vn + vf,
    );
    assert_body(
        &format!("{pose}: far ∪ near"),
        topo::union(far, near, tol()),
        vn + vf,
    );
}

/// Each half less the other is itself, and the two share nothing.
fn assert_apart(pose: &str, [(near, vn), (far, vf)]: &[(AtRestBody<f64>, f64); 2]) {
    assert_body(
        &format!("{pose}: near ∖ far"),
        topo::subtract(near, far, tol()),
        *vn,
    );
    assert_body(
        &format!("{pose}: far ∖ near"),
        topo::subtract(far, near, tol()),
        *vf,
    );
    for (order, out) in [
        ("near ∩ far", topo::intersect(near, far, tol())),
        ("far ∩ near", topo::intersect(far, near, tol())),
    ] {
        assert!(
            matches!(out, Ok(BooleanResult::Empty)),
            "{pose}: {order}: {out:?}"
        );
    }
}

/// The unit ball about the origin, poled along `pole`.
fn ball(pole: Vec3<f64>) -> (Body<f64>, f64) {
    (ball_poled(1.0, Vec3::zero(), pole, tol()), ball_volume(1.0))
}

/// The cone of base radius 1 on `y = 0` with its apex at `(0, 1, 0)`.
fn cone() -> (Body<f64>, f64) {
    let p = |x, y| (Point2::new(x, y), 0.0);
    let body = revolved_about_y(
        vec![p(0.0, 0.0), p(1.0, 0.0), p(0.0, 1.0)],
        Revolution::Full,
        tol(),
    );
    (body, PI / 3.0)
}

/// The drum about `y` of radius 1, from `y = 0` to `y = 2`.
fn drum() -> (Body<f64>, f64) {
    let p = |x, y| (Point2::new(x, y), 0.0);
    let body = revolved_about_y(
        vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 2.0), p(0.0, 2.0)],
        Revolution::Full,
        tol(),
    );
    (body, 2.0 * PI)
}

/// The torus about `y` of centre radius 2 and tube radius 1/2.
fn torus() -> (Body<f64>, f64) {
    let body = revolved_about_y(
        vec![(Point2::new(2.5, 0.0), 1.0), (Point2::new(1.5, 0.0), 1.0)],
        Revolution::Full,
        tol(),
    );
    (body, PI * PI)
}

/// The part of space `x > c`, as far as a unit body reaches.
fn beyond_x(c: f64) -> Body<f64> {
    brick::<f64>((c, 5.0), (-3.0, 3.0), (-5.0, 5.0), tol())
}

fn above_y(c: f64) -> Body<f64> {
    brick::<f64>((-5.0, 5.0), (c, 5.0), (-5.0, 5.0), tol())
}

/// `body` turned by `angle` about `axis` through the origin, then moved.
fn placed(body: &Body<f64>, (axis, angle): (Vec3<f64>, f64), by: Vec3<f64>) -> Body<f64> {
    let turn = Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    let turned =
        topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    topo::transform_rigid(&turned, &RigidMotion::translation(by).unwrap()).unwrap()
}

/// The volume the unit cap beyond `x = c` holds.
fn cap(c: f64) -> f64 {
    cap_volume(1.0, 1.0 - c)
}

/// **The ball cut beside its poles' axis or through it.** The rim passes
/// the wrap edge (`c` at 0.3 and 0.9), runs through both poles (0), or
/// leaves the wrap edge whole on the far half, where it is a ring of the
/// sphere face (−0.4 and −0.999). A half whose sphere face has the rim
/// alone has every vertex and edge of it on the other half.
///
/// Red where a chord along the other half's rim reads nothing, and at the
/// negative cuts where the ring has no closing.
#[test]
fn a_ball_cut_beside_its_poles_axis_unites_again() {
    for c in [-0.999, -0.4, 0.0, 0.3, 0.9] {
        let pose = format!("the ball poled on y, cut at x = {c}");
        assert_unites(&pose, &halves(&pose, ball(Y), beyond_x(c), cap(c)));
    }
}

/// The ball poled off every axis, and one cut by a tilted plane at the
/// distance 0.4 from its centre.
#[test]
fn a_ball_poled_or_cut_aslant_unites_again() {
    let aslant = Vec3::new(0.48, 0.6, 0.64);
    for c in [-0.999, 0.9] {
        let pose = format!("the ball poled aslant, cut at x = {c}");
        assert_unites(&pose, &halves(&pose, ball(aslant), beyond_x(c), cap(c)));
    }
    let tool = placed(
        &beyond_x(-0.4),
        (Vec3::new(0.6, 0.0, 0.8), 0.3),
        Vec3::zero(),
    );
    let pose = "the ball cut by a tilted plane";
    assert_unites(pose, &halves(pose, ball(Y), tool, cap(-0.4)));
}

/// **A half's difference and meet with the other**, where a pole of each
/// half stands off the rim and tells its shell: the ball poled on the
/// cut's axis, the drum cut across, aslant and along its axis, and the
/// cone and the torus cut square to theirs or, the torus, through it.
#[test]
fn halves_that_stand_off_the_rim_share_nothing() {
    let tip = |y: f64| PI / 3.0 * (1.0 - y).powi(3);
    for (pose, whole, tool, shared) in [
        ("the ball poled on x", ball(X), beyond_x(0.3), cap(0.3)),
        ("the cone low", cone(), above_y(0.3), tip(0.3)),
        ("the cone near its apex", cone(), above_y(0.9), tip(0.9)),
        ("the drum across", drum(), above_y(0.7), 1.3 * PI),
        ("the drum along its axis", drum(), beyond_x(0.0), PI),
        (
            "the drum beside its axis",
            drum(),
            beyond_x(0.3),
            2.0 * (0.3f64.acos() - 0.3 * 0.91f64.sqrt()),
        ),
        (
            "the drum aslant",
            drum(),
            placed(&above_y(0.0), (Z, 0.3), Vec3::new(0.0, 1.0, 0.0)),
            PI,
        ),
        (
            "the torus across its hole",
            torus(),
            above_y(0.0),
            PI * PI / 2.0,
        ),
        (
            "the torus across its tube",
            torus(),
            beyond_x(0.0),
            PI * PI / 2.0,
        ),
    ] {
        let two = halves(pose, whole, tool, shared);
        assert_unites(pose, &two);
        assert_apart(pose, &two);
    }
}

/// The ball's halves whose shells every vertex and edge of the other's
/// touches: the difference and the meet refuse as a shell the other's
/// boundary coincides with, never a wrong body
/// (`work/sectarms/a-balls-two-halves-refuse-their-difference-and-their-meet.md`).
#[test]
fn halves_with_the_rim_alone_refuse_their_difference_typed() {
    let pose = "the ball poled on y, cut at x = 0.3";
    let [(near, _), (far, _)] = halves(pose, ball(Y), beyond_x(0.3), cap(0.3));
    for out in [
        topo::subtract(&near, &far, tol()),
        topo::subtract(&far, &near, tol()),
        topo::intersect(&near, &far, tol()),
        topo::intersect(&far, &near, tol()),
    ] {
        assert!(
            matches!(out, Err(BooleanError::CoincidentShell { .. })),
            "{out:?}"
        );
    }
}

/// What a tool holds of a whole, read off the operands' own difference:
/// a rim of several arcs has no short closed form, and the union is held
/// to the whole's.
fn halves_by_difference(pose: &str, whole: (Body<f64>, f64), tool: Body<f64>) {
    let (at_rest, tool) = (rest("the whole", whole.0), rest("the tool", tool));
    let [near, far] = [
        topo::subtract(&at_rest, &tool, tol()),
        topo::intersect(&at_rest, &tool, tol()),
    ]
    .map(|out| match out {
        Ok(BooleanResult::Body(b)) => b.body,
        out => panic!("{pose}: a half: {out:?}"),
    });
    let ((vn, sn), (vf, sf)) = (volume_of(&near), volume_of(&far));
    assert!(
        (vn + vf - whole.1).abs() <= sn + sf,
        "{pose}: the halves hold {vn} and {vf} of {}",
        whole.1
    );
    // The halves' volumes are shares of the whole's, so the union is held
    // to the whole's own.
    assert_unites(pose, &[(near, whole.1 - vf), (far, vf)]);
}

/// **A ring of several edges**: a box's corner bitten into a sphere, whose
/// rim is three arcs, and a roof's ridge, whose rim is two. The run a
/// segment closes then holds the arcs glued before it, walked in either
/// sense.
#[test]
fn a_bite_with_a_rim_of_several_arcs_unites_again() {
    let deep = |z0: f64| brick::<f64>((0.0, 6.0), (0.0, 6.0), (z0, 6.0), tol());
    for (pole, x, turn) in [(Y, -0.4, -0.5), (Y, 0.6, 0.4), (Z, 0.6, 0.4)] {
        let pose = format!("a box corner at x = {x} turned {turn}, poled {pole:?}");
        let tool = placed(&deep(0.0), (Z, turn), Vec3::new(x, 0.1, 0.05));
        halves_by_difference(&pose, ball(pole), tool);
    }
    for (x, turn) in [(-0.4, -0.5), (0.6, 0.4)] {
        let pose = format!("a roof at x = {x} turned {turn}");
        let tool = placed(&deep(-6.0), (Z, turn), Vec3::new(x, 0.1, 0.0));
        halves_by_difference(&pose, ball(Z), tool);
    }
}

/// **A torus's rims that wind the tube, the hole and neither**: a quarter
/// of the ring above `y = 0.2`, on either side of the wrap edges, whose
/// rim runs along parallels and meridians.
#[test]
fn a_bite_out_of_a_torus_unites_again() {
    for (side, x) in [("on the wrap edge", (0.0, 6.0)), ("off it", (-6.0, 0.0))] {
        let pose = format!("a quarter of the torus's top, {side}");
        let tool = brick::<f64>(x, (0.2, 6.0), (0.0, 6.0), tol());
        halves_by_difference(&pose, torus(), tool);
    }
}

/// **A ring beside a cone's apex**: a wedge driven into the wall from the
/// side away from the wrap edge, its two planes flatter than the cone's
/// rulings, so each cuts an ellipse and the rim is a ring of the cone
/// face winding round nothing.
#[test]
fn a_wedge_driven_into_a_cone_unites_again() {
    for (at, tip) in [("low", (-0.5, 0.3)), ("beside the apex", (-0.02, 0.96))] {
        let (x, y): (f64, f64) = tip;
        halves_by_difference(&format!("a wedge {at}"), cone(), wedge(x, y));
    }
}

/// A wedge along `z` with its ridge at `(x, y)`, opening toward `−x`
/// with each plane `0.9` in `3` off the level.
fn wedge(x: f64, y: f64) -> Body<f64> {
    let p = |x, y| (Point2::new(x, y), 0.0);
    prism_at::<f64>(
        vec![p(x, y), p(x - 3.0, y + 0.9), p(x - 3.0, y - 0.9)],
        -4.0,
        8.0,
        tol(),
    )
}

/// **A ring on a cylinder's wall**: the wedge driven into the drum off its
/// wrap edge, level and aslant, where the rim winds round nothing, and
/// across the wrap edge, where it is no ring but the rim runs over it.
#[test]
fn a_wedge_driven_into_a_drum_unites_again() {
    let level = wedge(-0.5, 1.0);
    let half_turn = placed(&wedge(-0.5, -1.0), (Z, PI), Vec3::zero());
    for (at, tool) in [
        (
            "aslant",
            placed(&wedge(-0.5, 0.0), (Z, 0.2), Vec3::new(0.0, 1.0, 0.0)),
        ),
        (
            "turned about the axis",
            placed(&level, (Y, 0.7), Vec3::zero()),
        ),
        ("level", level),
        ("across the wrap edge", half_turn),
    ] {
        halves_by_difference(&format!("a wedge {at}"), drum(), tool);
    }
}

/// **A ring that goes round the drum**: a slice of a quarter of its height,
/// whose two rims each go round the axis, cut out and put back, and the
/// drum's middle united with its two ends in turn.
#[test]
fn a_drum_cut_into_three_across_unites_again() {
    let [(ends, ve), (middle, vm)] = halves(
        "the drum's middle",
        drum(),
        brick::<f64>((-5.0, 5.0), (0.7, 1.2), (-5.0, 5.0), tol()),
        PI / 2.0,
    );
    assert_unites("the drum's middle", &[(ends, ve), (middle, vm)]);
}
