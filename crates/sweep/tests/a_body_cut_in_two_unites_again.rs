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

/// The ball's halves whose every vertex and edge lies on the other's
/// boundary: their one flat face and their round one meet at the rim alone,
/// and the round one leaves the other half there.
#[test]
fn halves_with_the_rim_alone_share_nothing() {
    for c in [-0.999, -0.4, 0.0, 0.3, 0.9] {
        let pose = format!("the ball poled on y, cut at x = {c}");
        assert_apart(&pose, &halves(&pose, ball(Y), beyond_x(c), cap(c)));
    }
}

/// Every operation of `whole`, of volume `volume`, with a part of itself of
/// volume `held`, in either order: they unite to the whole and meet in the
/// part, the whole less the part is the rest of it, and the part less the
/// whole is nothing.
fn assert_holds(
    pose: &str,
    (whole, volume): (&AtRestBody<f64>, f64),
    (part, held): (&AtRestBody<f64>, f64),
) {
    for (order, a, b) in [("whole, part", whole, part), ("part, whole", part, whole)] {
        let united = topo::union(a, b, tol());
        assert_body(&format!("{pose}: ∪ {order}"), united, volume);
        let met = topo::intersect(a, b, tol());
        assert_body(&format!("{pose}: ∩ {order}"), met, held);
    }
    let left = topo::subtract(whole, part, tol());
    assert_body(&format!("{pose}: whole ∖ part"), left, volume - held);
    let none = topo::subtract(part, whole, tol());
    assert!(
        matches!(none, Ok(BooleanResult::Empty)),
        "{pose}: part ∖ whole: {none:?}"
    );
}

/// **The ball and a half of itself**, poled along the cut and beside it. The
/// half's round face lies on the ball's, and its flat one in it. At the
/// negative cuts the rim is one closed edge inside the ball's one face, and
/// its lone vertex stands there with the section leaving and arriving along
/// that edge: the strut minted at it faces as the orbit says, which the
/// halves' closed volumes check.
///
/// Red where that strut is refused, and where it is minted facing the other
/// way.
#[test]
fn a_ball_holds_each_half_of_itself() {
    for pole in [Y, Z] {
        let whole = rest("the whole", ball(pole).0);
        for c in [-0.999, -0.4, 0.0, 0.3] {
            let pose = format!("the ball poled {pole:?}, cut at x = {c}");
            for (i, (half, held)) in halves(&pose, ball(pole), beyond_x(c), cap(c))
                .iter()
                .enumerate()
            {
                let pose = format!("{pose}, half {i}");
                assert_holds(&pose, (&whole, ball_volume(1.0)), (half, *held));
            }
        }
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

/// A torus and a quarter of itself, or what is left of it, in every
/// operation and either order: the quarter's rim lies in the torus's face on
/// one side of its wrap edges, and meets them on the other.
#[test]
fn a_torus_holds_a_bite_of_itself() {
    let whole = rest("the whole", torus().0);
    for (side, x) in [("on the wrap edge", (0.0, 6.0)), ("off it", (-6.0, 0.0))] {
        let tool = rest("the tool", brick::<f64>(x, (0.2, 6.0), (0.0, 6.0), tol()));
        for (what, out) in [
            ("the rest", topo::subtract(&whole, &tool, tol())),
            ("the bite", topo::intersect(&whole, &tool, tol())),
        ] {
            let pose = format!("the torus and {what} of a quarter, {side}");
            let Ok(BooleanResult::Body(part)) = out else {
                panic!("{pose}: {out:?}")
            };
            let held = volume_of(&part.body).0;
            assert_holds(&pose, (&whole, torus().1), (&part.body, held));
        }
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

/// The pole along each axis, and off all three.
const POLES: [Vec3<f64>; 4] = [X, Y, Z, Vec3::new(0.48, 0.6, 0.64)];

/// The ball of radius `r` about `(0, y, 0)`, poled along `pole`.
fn ball_at(r: f64, y: f64, pole: Vec3<f64>) -> AtRestBody<f64> {
    rest("a ball", ball_poled(r, Vec3::new(0.0, y, 0.0), pole, tol()))
}

/// The drum about `y` of radius `r`, from `y0` to `y1`.
fn drum_at(r: f64, y0: f64, y1: f64) -> AtRestBody<f64> {
    turned(&[(0.0, y0), (r, y0), (r, y1), (0.0, y1)])
}

/// The cone about `y` with its base circle of radius `r` at `y0` and its
/// apex at `y1`.
fn cone_at(r: f64, y0: f64, y1: f64) -> AtRestBody<f64> {
    turned(&[(0.0, y0), (r, y0), (0.0, y1)])
}

/// A straight-edged profile turned about `y`.
fn turned(profile: &[(f64, f64)]) -> AtRestBody<f64> {
    let profile = profile.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
    rest(
        "a turned body",
        revolved_about_y(profile.collect(), Revolution::Full, tol()),
    )
}

/// The material of an operation that only makes an operand.
fn made(out: Out) -> AtRestBody<f64> {
    match out {
        Ok(BooleanResult::Body(b)) => b.body,
        out => panic!("an operand: {out:?}"),
    }
}

fn above(body: &AtRestBody<f64>, y: f64) -> AtRestBody<f64> {
    made(topo::intersect(body, &rest("above", above_y(y)), tol()))
}

fn below(body: &AtRestBody<f64>, y: f64) -> AtRestBody<f64> {
    made(topo::subtract(body, &rest("above", above_y(y)), tol()))
}

/// **A cap and a cone on its rim**: the cone stands on the cap's own flat
/// circle, and leaves the sphere again higher up. The chord along the rim
/// divides the sphere's face with that upper circle a ring of it, and the
/// ring goes with the face it lies in, at every pole. From 0.6 the rim
/// runs through the last pole.
///
/// Red where a chord standing alone as its match's second leaves the
/// other rings of the face where they were: at two of the poles the
/// sphere's outer piece keeps a ring that bounds nothing of it.
#[test]
fn a_cap_and_a_cone_on_its_rim_keep_the_circle_they_cross_in() {
    for ((base, apex), pole) in [(0.3f64, 1.1), (0.6, 1.4)]
        .into_iter()
        .flat_map(|cone| POLES.map(|pole| (cone, pole)))
    {
        // On `base < y < top` the sphere stands outside the cone: the
        // squared radii part by `k (y − base)(top − y)`.
        let (squared, height) = (1.0 - base * base, apex - base);
        let slope = squared / (height * height);
        let k = 1.0 + slope;
        let top = 2.0 * slope * apex / k - base;
        let outside = PI * k * (top - base).powi(3) / 6.0;
        let (cap, cone_volume) = (cap(base), PI * squared * height / 3.0);
        let a = above(&ball_at(1.0, 0.0, pole), base);
        let b = cone_at(squared.sqrt(), base, apex);
        let joined = cone_volume + outside;
        let within = cap - outside;
        for (op, out, want) in [
            ("cap ∖ cone", topo::subtract(&a, &b, tol()), outside),
            (
                "cone ∖ cap",
                topo::subtract(&b, &a, tol()),
                cone_volume - within,
            ),
            ("cap ∩ cone", topo::intersect(&a, &b, tol()), within),
            ("cone ∩ cap", topo::intersect(&b, &a, tol()), within),
            ("cap ∪ cone", topo::union(&a, &b, tol()), joined),
            ("cone ∪ cap", topo::union(&b, &a, tol()), joined),
        ] {
            assert_body(&format!("{op} from {base}, poled {pole:?}"), out, want);
        }
    }
}

/// **A ball cut in three across**, put back from either end: a slice has
/// two rims, and the one not being joined is a ring of the sphere's face,
/// which goes with the slice.
#[test]
fn a_ball_cut_in_three_unites_again() {
    for pole in POLES {
        let ball = ball_at(1.0, 0.0, pole);
        let foot = below(&ball, 0.3);
        let slice = below(&above(&ball, 0.3), 0.5);
        let head = above(&ball, 0.5);
        let label = |of: &str| format!("{of}, poled {pole:?}");
        let all = ball_volume(1.0);
        let low = assert_body(
            &label("foot ∪ slice"),
            topo::union(&foot, &slice, tol()),
            all - cap(0.5),
        );
        assert_body(
            &label("slice ∪ foot"),
            topo::union(&slice, &foot, tol()),
            all - cap(0.5),
        );
        let high = assert_body(
            &label("slice ∪ head"),
            topo::union(&slice, &head, tol()),
            cap(0.3),
        );
        assert_body(
            &label("(foot ∪ slice) ∪ head"),
            topo::union(&low, &head, tol()),
            all,
        );
        assert_body(
            &label("(slice ∪ head) ∪ foot"),
            topo::union(&high, &foot, tol()),
            all,
        );
    }
}

/// **A bored block cut through its own edge**: the chord along the edge
/// walls nothing off the bored face, whose bore stays in it.
///
/// Red where a chord along the segment's own edge always takes the
/// face's rings with it.
#[test]
fn a_bored_block_cut_through_its_edge_keeps_its_bore() {
    let block = rest(
        "a block",
        brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol()),
    );
    let bored = made(topo::subtract(&block, &drum_at(0.5, -7.0, 7.0), tol()));
    // A plane through the edge at `(1, −1)`, clear of the bore.
    let lean = 0.2f64;
    let tool = rest(
        "the tool",
        placed(&beyond_x(0.0), (Z, lean), Vec3::new(1.0, -1.0, 0.0)),
    );
    let (block, tool_volume, shared) = (8.0 - PI / 2.0, 300.0, 4.0 * lean.tan());
    for (op, out, want) in [
        (
            "block ∖ tool",
            topo::subtract(&bored, &tool, tol()),
            block - shared,
        ),
        (
            "tool ∖ block",
            topo::subtract(&tool, &bored, tol()),
            tool_volume - shared,
        ),
        (
            "block ∩ tool",
            topo::intersect(&bored, &tool, tol()),
            shared,
        ),
        (
            "tool ∩ block",
            topo::intersect(&tool, &bored, tol()),
            shared,
        ),
        (
            "block ∪ tool",
            topo::union(&bored, &tool, tol()),
            block + tool_volume - shared,
        ),
        (
            "tool ∪ block",
            topo::union(&tool, &bored, tol()),
            block + tool_volume - shared,
        ),
    ] {
        assert_body(op, out, want);
    }
}

/// **Two lenses with one rim**: each one's sphere lies inside the other
/// on one side of the rim and outside it on the other, so a chord along
/// the rim reads the two faces beside it apart, and the edge's convexity
/// says which of them settles its side.
#[test]
fn two_lenses_on_one_rim_read_each_others_wedge() {
    // Every sphere passes through the circle of radius 0.8 at `y = 0.2`.
    let lens = |low: f64, high: f64, pole| {
        let r = |y: f64| (0.64 + (y - 0.2) * (y - 0.2)).sqrt();
        made(topo::intersect(
            &ball_at(r(low), low, pole),
            &ball_at(r(high), high, pole),
            tol(),
        ))
    };
    // What the sphere about `y` holds past the rim, on its far side.
    let beyond = |y: f64| {
        let off = (y - 0.2).abs();
        let r = (0.64 + off * off).sqrt();
        cap_volume(r, r - off)
    };
    // Below the rim, the first lens's sphere and the second's, and above.
    let ([a0, b0], [a1, b1]) = ([beyond(0.8), beyond(0.5)], [beyond(-0.4), beyond(-0.8)]);
    for pole in POLES {
        let (a, b) = (lens(0.8, -0.4, pole), lens(0.5, -0.8, pole));
        for (op, out, want) in [
            ("a ∪ b", topo::union(&a, &b, tol()), b0 + a1),
            ("b ∪ a", topo::union(&b, &a, tol()), b0 + a1),
            ("a ∖ b", topo::subtract(&a, &b, tol()), a1 - b1),
            ("b ∖ a", topo::subtract(&b, &a, tol()), b0 - a0),
            ("a ∩ b", topo::intersect(&a, &b, tol()), a0 + b1),
            ("b ∩ a", topo::intersect(&b, &a, tol()), a0 + b1),
        ] {
            assert_body(&format!("{op}, poled {pole:?}"), out, want);
        }
    }
}

/// **A cap inside a drum on the same base circle**: the drum's rim is
/// between a wall and a flat, so one of the two faces beside a chord
/// along it is square to the other body's.
#[test]
fn a_cap_inside_a_drum_on_its_base_reads_the_drums_wedge() {
    for pole in POLES {
        let a = above(&ball_at(1.0, -0.4, pole), 0.2);
        let b = drum_at(0.8, 0.2, 0.7);
        let drum = 0.32 * PI;
        for (op, out, want) in [
            ("cap ∪ drum", topo::union(&a, &b, tol()), drum),
            ("drum ∖ cap", topo::subtract(&b, &a, tol()), drum - cap(0.6)),
            ("drum ∩ cap", topo::intersect(&b, &a, tol()), cap(0.6)),
        ] {
            assert_body(&format!("{op}, poled {pole:?}"), out, want);
        }
    }
}

/// **A cone inside the half ball it shares its base with.**
#[test]
fn a_cone_inside_a_half_ball_on_its_base_reads_the_half_balls_wedge() {
    let (half, cone) = (cap(0.0), PI * 0.8 / 3.0);
    for pole in POLES {
        let a = cone_at(1.0, 0.0, 0.8);
        let b = above(&ball_at(1.0, 0.0, pole), 0.0);
        for (op, out, want) in [
            ("cone ∪ half", topo::union(&a, &b, tol()), half),
            ("half ∖ cone", topo::subtract(&b, &a, tol()), half - cone),
            ("half ∩ cone", topo::intersect(&b, &a, tol()), cone),
        ] {
            assert_body(&format!("{op}, poled {pole:?}"), out, want);
        }
    }
}

/// **A ball less a body whose rim touches it from inside.** What is left
/// pinches at that rim, where two faces of the ball's sphere are parted
/// at one edge, and it refuses by that edge and face, never a panic.
///
/// Red at the pole `X` where the drum's rim, whose middle lies on the
/// sphere's own wrap edge, is taken to lie off the sphere's face: a body
/// comes out that tier 3′ does not pass.
///
/// The cone's poses at the aslant pole are not here: they refuse
/// otherwise.
#[test]
fn a_ball_less_a_body_touching_it_at_a_rim_refuses_by_the_rim() {
    let r = 0.91f64.sqrt();
    let aslant = POLES[3];
    let ball = |pole| ball_at(1.0, 0.0, pole);
    let lens = |pole| {
        made(topo::intersect(
            &ball_at(0.68f64.sqrt(), 0.4, pole),
            &ball_at(1.7, -1.3, pole),
            tol(),
        ))
    };
    let mut poses = Vec::new();
    for pole in POLES {
        let (drum, tall) = (|| drum_at(r, -0.3, 0.3), || drum_at(r, -0.3, 2.0));
        // At `Z` the join reads no side of the tall drum's rim, and refuses.
        if pole.z < 1.0 {
            poses.push(("ball ∖ tall drum", pole, ball(pole), tall()));
        }
        poses.push(("foot ∖ tall drum", pole, below(&ball(pole), 0.3), tall()));
        poses.push(("ball ∖ drum", pole, ball(pole), drum()));
        poses.push(("foot ∖ drum", pole, below(&ball(pole), 0.3), drum()));
        poses.push((
            "a longer foot ∖ drum",
            pole,
            below(&ball(pole), 0.2),
            drum(),
        ));
    }
    for pole in [X, Y] {
        let cone = || cone_at(r, 0.3, 1.1);
        poses.push(("ball ∖ cone", pole, ball(pole), cone()));
        poses.push(("head ∖ cone", pole, above(&ball(pole), 0.2), cone()));
    }
    for pole in [Y, aslant] {
        poses.push(("ball ∖ lens", pole, ball_at(1.0, -0.4, pole), lens(pole)));
    }
    for (pose, pole, a, b) in poses {
        let out = topo::subtract(&a, &b, tol());
        assert!(
            matches!(out, Err(BooleanError::EdgeInFace { .. })),
            "{pose}, poled {pole:?}: {out:?}"
        );
    }
}

/// **A slab less a bowl whose sharp rim lies in the slab's top**, with a hole
/// beside the bowl and without: the bowl is the ball's foot less a cone on the foot's
/// own top. The rim parts the top, and what stood in the bowl is a solid of its own that
/// touches the rest along the rim. It is built alike with the ball poled on each axis, the
/// rim alone in its loop on the bowl's sphere or not: as many faces, at the closed form.
///
/// Off the axes it refuses otherwise
/// (`work/nearcopy/a-slab-less-a-bowl-refuses-by-where-its-spheres-have-their-poles.md`).
///
/// Tier 3′ is not asked: it does not read whether the curved faces of two solids
/// touch
/// (`work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md`).
///
/// Red at the pole `X` where a rim alone in its loop is parted with one of its two
/// edges left out: the cut answers `JoinDesync`.
#[test]
fn a_slab_less_a_bowl_with_its_rim_in_the_top_builds_alike_at_three_poles() {
    let (top, floor) = (0.3, -2.0);
    let slab = rest(
        "a slab",
        brick::<f64>((-3.0, 3.0), (floor, top), (-3.0, 3.0), tol()),
    );
    let hole = placed(&drum_at(0.2, -3.0, 1.0), (Y, 0.0), Vec3::new(2.0, 0.0, 0.5));
    let holed = made(topo::subtract(&slab, &rest("a hole", hole), tol()));
    let (area, deep) = (PI * 0.91, 0.5);
    let bowl_volume = ball_volume(1.0) - cap(top) - area * deep / 3.0;
    let mut faces = [Vec::new(), Vec::new()];
    for pole in [X, Y, Z] {
        let foot = below(&ball_at(1.0, 0.0, pole), top);
        let hollow = cone_at(0.91f64.sqrt(), top, top - deep);
        let bowl = made(topo::subtract(&foot, &hollow, tol()));
        for (k, (what, slab)) in [("slab", &slab), ("holed slab", &holed)]
            .into_iter()
            .enumerate()
        {
            let label = format!("{what} ∖ bowl, poled {pole:?}");
            let out = made(topo::subtract(slab, &bowl, tol()));
            assert_eq!(
                topo::validate_geometric(&out, tol()),
                Ok(()),
                "{label}: tier 3"
            );
            assert_eq!(out.solids().count(), 2, "{label}: the rest and the plug");
            let ((v, slack), (whole, more)) = (volume_of(&out), volume_of(slab));
            assert!(
                (v - (whole - bowl_volume)).abs() <= slack + more,
                "{label}: volume {v}, not {}",
                whole - bowl_volume
            );
            faces[k].push(out.faces().count());
        }
    }
    for per_pole in faces {
        assert!(
            per_pole.windows(2).all(|two| two[0] == two[1]),
            "{per_pole:?}"
        );
    }
}

/// **A half ball and the ball less a cap that touches the half's rim**:
/// the cap's rim is a ring of the sphere's face that touches the chord
/// along the half's rim to within rounding, and it stays with the face.
///
/// Red where that chord takes the ring with it, or where the path that
/// reads the ring's side is stopped by the touch.
#[test]
fn a_half_ball_and_a_ball_less_a_cap_on_its_rim_unite() {
    let (lean, quarter) = (0.5f64, PI / 2.0);
    let (half, less) = (cap(0.0), ball_volume(1.0) - cap(lean.cos()));
    let ball = ball_at(1.0, 0.0, X);
    let past = |y: f64| brick::<f64>((-6.0, 6.0), (y, 6.0), (-6.0, 6.0), tol());
    let turned = |body: &Body<f64>, angle| placed(body, (X, angle), Vec3::zero());
    let [a, b] = [
        turned(&past(0.0), quarter),
        turned(&turned(&past(lean.cos()), lean), quarter),
    ]
    .map(|tool| made(topo::subtract(&ball, &rest("a half space", tool), tol())));
    for (op, out, want) in [
        ("half ∪ rest", topo::union(&a, &b, tol()), less),
        ("rest ∖ half", topo::subtract(&b, &a, tol()), less - half),
        ("rest ∩ half", topo::intersect(&b, &a, tol()), half),
    ] {
        assert_body(op, out, want);
    }
}

/// **A ball halved by a tilted plane through its own pole does not unite
/// again yet**, and says so as a limit: the rim runs through the pole,
/// where the sphere's chart gives it no azimuth, and the kernel derives no
/// image of it there
/// (`work/sectarms/a-ball-halved-by-a-tilted-plane-through-its-own-pole-refuses-its-own-union.md`).
///
/// Red where that is typed as a defect of the kernel, and where the halves
/// unite.
#[test]
fn a_ball_halved_aslant_through_its_own_pole_is_not_built_yet() {
    for (pole, turn) in [(X, 0.5), (Y, 0.5 - PI / 2.0)] {
        let ball = ball_at(1.0, 0.0, pole);
        let far = rest("a half space", placed(&above_y(0.0), (Z, turn), pole));
        let a = made(topo::subtract(&ball, &far, tol()));
        let b = made(topo::intersect(&ball, &far, tol()));
        for (order, out) in [
            ("near ∪ far", topo::union(&a, &b, tol())),
            ("far ∪ near", topo::union(&b, &a, tol())),
        ] {
            let Err(refused @ BooleanError::OneRecordUncertified { .. }) = out else {
                panic!("{order}, poled {pole:?}: {out:?}");
            };
            let said = refused.to_string();
            assert!(
                said.ends_with(geom_core::NOT_YET_ENDING),
                "{order}, poled {pole:?}: {said}"
            );
        }
    }
}
