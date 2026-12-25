//! Two solids of one operand may lie on each other over an area with no
//! record to say so: the at-rest census reports two bars whose seat holds
//! an arc, and records nothing. An op that makes one solid of the two asks
//! of their faces itself, and refuses rather than build the seat in as a
//! crack. One that leaves them two solids, or takes the seat away, answers
//! as before.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::arc_seats::{Outline, SEATS, at_height, bars, prism};
use geom_core::test_support::rigid;
use geom_core::{
    Affine3, Bounds, Decide, Dual64, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3,
};
use profile::test_support::bulge_loop;
use sweep::test_support::{
    ball_poled_y, ball_poled_z, bored_block_of_arcs, brick, cylinder_of_arcs_at,
    cylinder_of_arcs_in, extruded, revolved_about_y, sketch_at, stacked_at,
};
use topo::{
    Assembled, AtRestBody, AtRestPolicy, Body, BooleanError, BooleanErrorKind, BooleanOp,
    BooleanResult, Built, RestUnread, SweepStrategy,
};

fn tol() -> Tol {
    Tol::witness()
}

fn finished<T: Decide + AtRestPolicy>(body: Body<T>) -> T::Finished {
    topo::finish(Built::of(body), tol()).unwrap()
}

/// `solids` as one operand: each stands as it is, whatever the census says
/// of how they meet.
fn assembled(solids: impl IntoIterator<Item = Body<f64>>) -> AtRestBody<f64> {
    let mut solids = solids.into_iter();
    let mut all = solids.next().unwrap();
    for s in solids {
        topo::graft_disjoint_all_keyed(&mut all, &s).unwrap();
    }
    topo::finish_assembled(Assembled::of_solids(all), tol())
        .unwrap()
        .body
}

fn op(
    op: BooleanOp,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
) -> Result<BooleanResult<f64>, BooleanError> {
    topo::boolean_op_with(op, a, b, SweepStrategy::Realized, tol())
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap()
        .enclosure
        .volume
}

/// The kinds of finding the at-rest gate has on a body, each once: none
/// where it validates.
fn findings(body: &AtRestBody<f64>) -> Vec<core::mem::Discriminant<topo::ValidationError>> {
    let mut kinds = Vec::new();
    for finding in topo::validate_pseudomanifold(body, body.records(), tol())
        .err()
        .unwrap_or_default()
    {
        let kind = core::mem::discriminant(&finding);
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    kinds
}

/// A U over the two bars, meeting each away from the seat.
const U: Outline = &[
    (4.5, -0.5, 0.0),
    (5.5, -0.5, 0.0),
    (5.5, 5.5, 0.0),
    (-0.5, 5.5, 0.0),
    (-0.5, 4.5, 0.0),
    (4.5, 4.5, 0.0),
];

/// A block the two bars lie well inside, seen from above.
const BLOCK: Outline = &[
    (-1.0, -1.0, 0.0),
    (12.0, -1.0, 0.0),
    (12.0, 11.0, 0.0),
    (-1.0, 11.0, 0.0),
];

/// An L from the brick `[0, 1]²` round to the brick `[1, 2]²`, clear of the
/// line they share.
const L: Outline = &[
    (0.3, -1.0, 0.0),
    (3.0, -1.0, 0.0),
    (3.0, 1.7, 0.0),
    (1.7, 1.7, 0.0),
    (1.7, 1.3, 0.0),
    (2.6, 1.3, 0.0),
    (2.6, -0.6, 0.0),
    (0.7, -0.6, 0.0),
    (0.7, 0.3, 0.0),
    (0.3, 0.3, 0.0),
];

/// The body `result` built.
fn built(what: &str, result: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match result {
        Ok(BooleanResult::Body(out)) => out.body,
        Ok(BooleanResult::Empty) => panic!("{what}: empty"),
        Err(e) => panic!("{what}: {e}"),
    }
}

/// `result` refuses the seat of the operand `side`: the pair of faces at
/// `z = 1` of it, by no record.
fn refuses_the_seat(
    what: &str,
    side: topo::Operand,
    of: &AtRestBody<f64>,
    result: Result<BooleanResult<f64>, BooleanError>,
) {
    let refused = result.map(|_| ()).unwrap_err();
    let BooleanError::TouchesItself {
        operand,
        record,
        faces,
    } = refused
    else {
        panic!("{what}: {refused}")
    };
    assert_eq!((operand, record), (side, None), "{what}");
    let seat = at_height(of, 1.0);
    assert!(
        faces[0] != faces[1] && faces.iter().all(|f| seat.contains(f)),
        "{what}: {faces:?} of {seat:?}"
    );
}

/// What a cut by one of the arc tools answers.
enum Cut {
    /// Refuses the tool's seat.
    Seat,
    /// Refuses before the gate.
    Before(BooleanErrorKind),
    /// One solid of this volume, clear of the seat.
    Builds(f64),
}

/// **A cut by two bars at rest over an arc never leaves their seat in the
/// target as a crack**, for the three seats in three poses: the seat inside
/// the target with the tool through it, the tool wholly inside, whose crack
/// parts two cavities of one solid, and the seat outside.
#[test]
fn a_cut_by_two_bars_at_rest_leaves_no_crack_at_their_seat() {
    use Cut::{Before, Builds, Seat};
    let revert = || Before(BooleanErrorKind::Revert);
    let half_disc = core::f64::consts::PI / 8.0;
    // The block of 13 × 12 × 1 less the bar below the seat, half its height.
    let outside = |foot: f64| Builds(156.0 - 0.5 * foot);
    let cuts = [
        [Seat, revert(), outside(10.0 + half_disc)],
        [Seat, Seat, outside(10.0 + half_disc)],
        [Seat, revert(), outside(10.0)],
    ];
    for ((what, a, b), cuts) in SEATS.into_iter().zip(cuts) {
        let tool = bars::<f64>(a, b).body;
        let poses = [
            ("through", 0.5, 1.0),
            ("inside", -0.5, 3.0),
            ("outside", -0.5, 1.0),
        ];
        for ((pose, z0, height), want) in poses.into_iter().zip(cuts) {
            let what = format!("{what}, {pose}");
            let target = finished(prism::<f64>(BLOCK, z0, height));
            let cut = op(BooleanOp::Subtract, &target, &tool);
            match want {
                Seat => refuses_the_seat(&what, topo::Operand::B, &tool, cut),
                Before(kind) => {
                    assert_eq!(cut.map(|_| ()).map_err(|e| e.kind()), Err(kind), "{what}");
                }
                Builds(want) => {
                    let out = built(&what, cut);
                    assert_eq!(out.solids().count(), 1, "{what}");
                    let v = volume(&out);
                    assert!((v - want).abs() < 1e-9, "{what}: {v} for {want}");
                    topo::validate_pseudomanifold(&out, out.records(), tol()).unwrap();
                }
            }
        }
    }
}

/// A U that joins the two bars away from their seat, whichever operand they
/// are.
#[test]
fn a_union_that_joins_two_bars_at_rest_refuses_their_seat() {
    let u = finished(prism::<f64>(U, 0.5, 1.0));
    for (what, a, b) in SEATS {
        let two = bars::<f64>(a, b).body;
        let last = op(BooleanOp::Union, &u, &two);
        refuses_the_seat(what, topo::Operand::B, &two, last);
        let first = op(BooleanOp::Union, &two, &u);
        refuses_the_seat(what, topo::Operand::A, &two, first);
    }
}

/// **The pieces are known through a cut-in**: a ball of the tool pokes out
/// of the block with no edge crossing it, so the op re-enters on operands
/// whose faces it cut, and still tells the two bars apart.
#[test]
fn an_op_that_cuts_a_ball_in_still_refuses_the_seat() {
    let block = finished(prism::<f64>(BLOCK, -0.5, 3.0));
    for (what, a, b) in SEATS {
        let ball = ball_poled_y(0.4, Vec3::new(8.0, 8.0, 2.7), tol());
        let three = assembled([prism(a, 0.0, 1.0), prism(b, 1.0, 1.0), ball]);
        topo::test_support::take_cut_ins();
        let cut = op(BooleanOp::Subtract, &block, &three);
        assert!(
            (topo::test_support::take_cut_ins().iter()).any(|&[_, tool]| tool > 0),
            "{what}: the ball's face is cut in"
        );
        refuses_the_seat(what, topo::Operand::B, &three, cut);
    }
}

fn wholly_inside<T: Decide + Bounds + AtRestPolicy>(
    a: Outline,
    b: Outline,
) -> Option<BooleanErrorKind> {
    topo::boolean_op_with(
        BooleanOp::Subtract,
        &finished(prism::<T>(BLOCK, -0.5, 3.0)),
        &bars::<T>(a, b).body,
        SweepStrategy::Realized,
        tol(),
    )
    .err()
    .map(|e| e.kind())
}

/// A scalar that carries a tangent has no region door of its own, and
/// refuses the seat its base refuses.
#[test]
fn a_dual_refuses_the_seat_its_base_refuses() {
    let [_, (_, a, b), _] = SEATS;
    let refused = Some(BooleanErrorKind::TouchesItself);
    assert_eq!(wholly_inside::<f64>(a, b), refused);
    assert_eq!(wholly_inside::<Dual64>(a, b), refused);
}

/// Two bars at rest that stay two solids are not asked about: a knob on the
/// end of one builds.
#[test]
fn two_bars_at_rest_that_stay_two_solids_build() {
    let knob = finished(brick::<f64>((9.0, 9.5), (-1.0, 2.0), (0.25, 0.75), tol()));
    for (what, a, b) in SEATS {
        let out = built(what, op(BooleanOp::Union, &bars::<f64>(a, b).body, &knob));
        assert_eq!(out.solids().count(), 2, "{what}");
        assert_eq!(at_height(&out, 1.0).len(), 2, "{what}");
    }
}

/// Two bricks that share a line, or a point, and are joined elsewhere are
/// sound: no two of their faces rest on each other, though two lie in one
/// plane and face each other.
#[test]
fn two_bricks_that_share_a_line_or_a_point_are_joined() {
    let brick = |x, y, z| brick::<f64>(x, y, z, tol());
    let low = || brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    for (what, z, l_at, l_height) in [
        ("a line", (0.0, 1.0), 0.25, 0.5),
        ("a point", (1.0, 2.0), 0.5, 1.0),
    ] {
        let two = assembled([low(), brick((1.0, 2.0), (1.0, 2.0), z)]);
        let out = built(
            what,
            op(
                BooleanOp::Union,
                &two,
                &finished(prism::<f64>(L, l_at, l_height)),
            ),
        );
        assert_eq!(out.solids().count(), 1, "{what}");
        topo::validate_pseudomanifold(&out, out.records(), tol()).unwrap();
    }
}

/// **A pair whose rest is not read is refused as unread, not built and not
/// called a rest**: a round boss whose foot overlaps the plate's top by a
/// sliver 5e-9 deep, too thin for a point certified
/// inside both.
#[test]
fn a_joined_pair_that_is_not_read_refuses_as_unread() {
    const PLATE: Outline = &[
        (0.0, 0.0, 0.0),
        (4.0, 0.0, 0.0),
        (4.0, 4.0, 0.0),
        (0.0, 4.0, 0.0),
    ];
    const ROUND: Outline = &[(4.5 - 5e-9, 1.5, 1.0), (4.5 - 5e-9, 2.5, 1.0)];
    /// From the plate's side round to the boss's.
    const HOOK: Outline = &[
        (0.3, -1.0, 0.0),
        (6.0, -1.0, 0.0),
        (6.0, 2.2, 0.0),
        (4.7, 2.2, 0.0),
        (4.7, 1.8, 0.0),
        (5.6, 1.8, 0.0),
        (5.6, -0.6, 0.0),
        (0.7, -0.6, 0.0),
        (0.7, 0.3, 0.0),
        (0.3, 0.3, 0.0),
    ];
    let two = assembled([prism(PLATE, 0.0, 1.0), prism(ROUND, 1.0, 1.0)]);
    let hook = finished(prism::<f64>(HOOK, 0.5, 1.0));
    let refused = op(BooleanOp::Union, &two, &hook).map(|_| ()).unwrap_err();
    assert!(
        matches!(
            refused,
            BooleanError::JoinedRestUnread {
                operand: topo::Operand::A,
                why: RestUnread::Area(_),
                ..
            }
        ),
        "{refused:?}"
    );
}

/// The block `[0, 2]² × [0, 0.5]` bored at `(1, 1)`, its bore two arcs of
/// radius 0.4.
fn bored() -> Body<f64> {
    bored_block_of_arcs(2, 2.0, 0.5, 0.4, tol())
}

/// A pin of three arcs about `(x, 1)`, `height` up from `z0`.
fn pin(radius: f64, x: f64, z0: f64, height: f64) -> Body<f64> {
    cylinder_of_arcs_at(3, radius, Point2::new(x, 1.0), z0, height, tol())
}

/// The union of `bricks`, each its spans along the axes.
fn joined<const N: usize>(bricks: [[(f64, f64); 3]; N]) -> AtRestBody<f64> {
    let mut parts = (bricks.into_iter()).map(|[x, y, z]| finished(brick::<f64>(x, y, z, tol())));
    let first = parts.next().unwrap();
    parts.fold(first, |all, part| {
        built("the clamp", op(BooleanOp::Union, &all, &part))
    })
}

/// From a pin standing above the bored block round to the block's side.
fn clamp() -> AtRestBody<f64> {
    let y = (0.9, 1.1);
    joined([
        [(1.0, 3.0), y, (0.7, 0.9)],
        [(2.6, 3.0), y, (0.1, 0.9)],
        [(1.8, 3.0), y, (0.1, 0.3)],
    ])
}

/// From a pin's inside, over the block's top, round to the block's side.
fn post_clamp() -> AtRestBody<f64> {
    let y = (0.9, 1.1);
    joined([
        [(0.9, 1.05), y, (0.3, 0.9)],
        [(0.9, 3.0), y, (0.7, 0.9)],
        [(2.6, 3.0), y, (0.1, 0.9)],
        [(1.8, 3.0), y, (0.1, 0.3)],
    ])
}

/// The meridian `points`, each with the bulge of the side leaving it, turned
/// about the z axis.
fn turned(points: &[(f64, f64, f64)]) -> Body<f64> {
    let meridian = (points.iter())
        .map(|&(r, z, bulge)| (Point2::new(r, z), bulge))
        .collect();
    let about_y = revolved_about_y(meridian, sweep::Revolution::Full, tol());
    let upright = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        core::f64::consts::FRAC_PI_2,
    );
    topo::transform_rigid(&about_y, &rigid(&upright, tol())).unwrap()
}

/// A clamp of revolution, from a post up from `z0` on the axis round to the
/// side of a round block of radius 1 below `z = 0`.
fn cap(z0: f64) -> AtRestBody<f64> {
    finished(turned(&[
        (0.0, z0, 0.0),
        (0.2, z0, 0.0),
        (0.2, 0.6, 0.0),
        (1.2, 0.6, 0.0),
        (1.2, -0.55, 0.0),
        (0.9, -0.55, 0.0),
        (0.9, -0.7, 0.0),
        (1.3, -0.7, 0.0),
        (1.3, 0.8, 0.0),
        (0.0, 0.8, 0.0),
    ]))
}

/// A bar from inside a part standing on the axis, `x0` out, round to the side
/// of the same round block.
fn hook(x0: f64, z: (f64, f64)) -> AtRestBody<f64> {
    let y = (-0.1, 0.1);
    joined([
        [(x0, 1.5), y, z],
        [(1.3, 1.5), y, (-0.7, z.1)],
        [(0.8, 1.5), y, (-0.7, -0.55)],
    ])
}

/// The round block of radius 1 below `z = 0`, its top cut to `seat`: from the
/// block's rim in to the axis.
fn seated_block(seat: &[(f64, f64, f64)]) -> Body<f64> {
    let block = [(0.0, -1.0, 0.0), (1.0, -1.0, 0.0), (1.0, 0.0, 0.0)];
    turned(&[&block, seat].concat())
}

/// A round socket of radius 0.5 about the origin.
fn socket() -> Body<f64> {
    let quarter = -core::f64::consts::FRAC_PI_8.tan();
    seated_block(&[(0.5, 0.0, quarter), (0.0, -0.5, 0.0)])
}

/// A half-round groove about the axis.
fn groove() -> Body<f64> {
    seated_block(&[(0.7, 0.0, -1.0), (0.3, 0.0, 0.0), (0.0, 0.0, 0.0)])
}

/// A ring of the groove's circle, of tube `r`.
fn ring(r: f64) -> Body<f64> {
    turned(&[(0.5 - r, 0.0, 1.0), (0.5 + r, 0.0, 1.0)])
}

/// A countersink narrowing from 0.5 at the top, with a floor.
fn countersink() -> Body<f64> {
    seated_block(&[(0.5, 0.0, 0.0), (0.25, -0.5, 0.0), (0.0, -0.5, 0.0)])
}

/// A plug of the countersink's taper, `up` along the axis from its cone.
fn plug(up: f64) -> Body<f64> {
    turned(&[
        (0.0, up - 0.4, 0.0),
        (0.3, up - 0.4, 0.0),
        (0.7, up + 0.4, 0.0),
        (0.0, up + 0.4, 0.0),
    ])
}

/// **An op refuses to join two pieces seated on each other along a curved
/// face**, whichever operand they are. The kind says whether their area was
/// proved or no reading certified them apart.
#[test]
fn a_union_that_joins_two_pieces_on_a_curved_seat_refuses() {
    use BooleanErrorKind::{JoinedRestUnread, TouchesItself};
    let headed = built(
        "the headed pin",
        op(
            BooleanOp::Union,
            &finished(pin(0.4, 1.0, -0.5, 1.5)),
            &finished(brick::<f64>((0.4, 1.6), (0.4, 1.6), (0.5, 1.0), tol())),
        ),
    );
    let ball = ball_poled_z(0.5, Vec3::new(0.0, 0.0, 0.0), tol());
    let scenes = [
        (
            "a pin of the bore's radius",
            [bored(), pin(0.4, 1.0, -0.5, 1.5)],
            clamp(),
            TouchesItself,
        ),
        (
            "a pin with a square head",
            [bored(), headed.into_body()],
            clamp(),
            TouchesItself,
        ),
        (
            "a flush pin",
            [bored(), pin(0.4, 1.0, 0.0, 0.5)],
            post_clamp(),
            JoinedRestUnread,
        ),
        (
            "a ball in its socket",
            [socket(), ball],
            hook(0.0, (0.2, 0.3)),
            JoinedRestUnread,
        ),
        (
            "a ring in its groove",
            [groove(), ring(0.2)],
            hook(0.5, (0.05, 0.15)),
            JoinedRestUnread,
        ),
        (
            "a cone in its seat",
            [countersink(), plug(0.0)],
            cap(0.2),
            JoinedRestUnread,
        ),
    ];
    for (what, pieces, clamp, kind) in scenes {
        let two = assembled(pieces);
        for (a, b) in [(&two, &clamp), (&clamp, &two)] {
            let refused = op(BooleanOp::Union, a, b).map(|_| ()).unwrap_err();
            assert_eq!(refused.kind(), kind, "{what}: {refused}");
        }
    }
}

/// **By solid and not by shell**: a seated pin wholly inside the target,
/// whose crack would part two cavities of one solid.
#[test]
fn a_cut_by_a_seated_pin_leaves_no_crack_between_two_cavities() {
    let target = finished(brick::<f64>((-3.0, 5.0), (-3.0, 5.0), (-3.0, 5.0), tol()));
    // A quarter turn about (1, 1), so its arcs' ends lie off the bore's.
    let turn = RigidMotion::rotation_then_translation(
        UnitVec3::exact_z(),
        core::f64::consts::FRAC_PI_2,
        Vec3::new(2.0, 0.0, 0.0),
    )
    .unwrap();
    let cut = |radius| {
        let pin = topo::transform_rigid(&pin(radius, 1.0, 0.1, 0.3), &turn).unwrap();
        op(BooleanOp::Subtract, &target, &assembled([bored(), pin]))
    };
    let refused = cut(0.4).map(|_| ()).unwrap_err();
    assert_eq!(refused.kind(), BooleanErrorKind::TouchesItself, "{refused}");
    let out = built("loose", cut(0.3));
    assert_eq!((out.solids().count(), out.shells().count()), (1, 3));
    topo::validate_pseudomanifold(&out, out.records(), tol()).unwrap();
}

/// The cut of a target that holds a seated pin and its bored block wholly.
fn seated_inside<T: Decide + Bounds + AtRestPolicy>() -> Option<BooleanErrorKind> {
    let at = |v: f64| T::from_f64(v);
    let corner = |x: f64, y: f64, bulge: f64| (Point2::new(at(x), at(y)), at(bulge));
    // The bore's arcs meet a quarter turn from the pin's first end.
    let mut both = extruded(
        sketch_at(at(0.0)),
        vec![
            bulge_loop(vec![
                corner(0.0, 0.0, 0.0),
                corner(2.0, 0.0, 0.0),
                corner(2.0, 2.0, 0.0),
                corner(0.0, 2.0, 0.0),
            ]),
            bulge_loop(vec![corner(1.0, 0.6, 1.0), corner(1.0, 1.4, 1.0)]),
        ],
        at(0.5),
        tol(),
    );
    let pin = cylinder_of_arcs_in::<T>(3, 0.4, Point2::new(1.0, 1.0), 0.1, 0.3, tol());
    topo::graft_disjoint_all_keyed(&mut both, &pin).unwrap();
    let tool = topo::finish_assembled(Assembled::of_solids(both), tol()).unwrap();
    let wide = || (-3.0, 5.0);
    let target = finished(brick::<T>(wide(), wide(), wide(), tol()));
    let strategy = SweepStrategy::Realized;
    topo::boolean_op_with(BooleanOp::Subtract, &target, &tool.body, strategy, tol())
        .err()
        .map(|e| e.kind())
}

/// A dual refuses the curved seat its base refuses, as it does a flat one.
#[test]
fn a_dual_refuses_the_curved_seat_its_base_refuses() {
    let refused = Some(BooleanErrorKind::TouchesItself);
    assert_eq!(seated_inside::<f64>(), refused);
    assert_eq!(seated_inside::<Dual64>(), refused);
}

/// Two pieces that no area joins build: `clear` where they stand apart, and
/// the result validates. Two that share a line or a point build the right
/// material too, but the at-rest census records no such contact of a curved
/// face, so what it says of the operand it says of the result.
#[test]
fn a_union_that_joins_two_pieces_with_no_curved_area_between_them_builds() {
    let short = 1e-6_f64.max(1e3 * tol().eps());
    let ball = |r, z| ball_poled_z(r, Vec3::new(0.0, 0.0, z), tol());
    // The plug's cone carried on above the countersink's rim.
    let above = turned(&[
        (0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.7, 0.4, 0.0),
        (0.0, 0.4, 0.0),
    ]);
    let y = (0.9, 1.1);
    let between_ends = joined([
        [(1.0, 3.0), y, (0.7, 0.9)],
        [(2.6, 3.0), y, (-0.7, 0.9)],
        [(1.0, 3.0), y, (-0.7, -0.5)],
    ]);
    let scenes = [
        (
            "a pin just short of the bore",
            [bored(), pin(0.4 - short, 1.0, -0.5, 1.5)],
            clamp(),
            true,
        ),
        (
            "a loose pin",
            [bored(), pin(0.3, 1.0, -0.5, 1.5)],
            clamp(),
            true,
        ),
        (
            "two pins end to end",
            [pin(0.4, 1.0, -1.0, 0.99), pin(0.4, 1.0, 0.0, 1.0)],
            between_ends,
            true,
        ),
        (
            "a loose ball",
            [socket(), ball(0.45, 0.0)],
            hook(0.0, (0.2, 0.3)),
            true,
        ),
        (
            "a loose ring",
            [groove(), ring(0.17)],
            hook(0.5, (0.05, 0.15)),
            true,
        ),
        (
            "a plug lifted off its seat",
            [countersink(), plug(0.05)],
            cap(0.2),
            true,
        ),
        (
            "a pin along a line of a wider bore",
            [bored(), pin(0.3, 1.1, -0.5, 1.5)],
            clamp(),
            false,
        ),
        (
            "a pin over the mouth of a bore of its radius",
            [bored(), pin(0.4, 1.0, 0.5, 0.7)],
            clamp(),
            false,
        ),
        (
            "a plug on its seat's cone, above it",
            [countersink(), above],
            cap(0.2),
            false,
        ),
        (
            "the upper half of a ring, over its groove",
            [groove(), turned(&[(0.3, 0.0, 0.0), (0.7, 0.0, 1.0)])],
            hook(0.5, (0.05, 0.15)),
            false,
        ),
        (
            "the upper half of a ball, over its socket",
            [
                socket(),
                turned(&[
                    (0.0, 0.0, 0.0),
                    (0.5, 0.0, core::f64::consts::FRAC_PI_8.tan()),
                    (0.0, 0.5, 0.0),
                ]),
            ],
            hook(0.0, (0.2, 0.3)),
            false,
        ),
    ];
    for (what, pieces, clamp, clear) in scenes {
        let two = assembled(pieces);
        let shared = volume(&built(what, op(BooleanOp::Intersect, &two, &clamp)));
        let want = volume(&two) + volume(&clamp) - shared;
        for (a, b) in [(&two, &clamp), (&clamp, &two)] {
            let out = built(what, op(BooleanOp::Union, a, b));
            assert_eq!(out.solids().count(), 1, "{what}");
            let v = volume(&out);
            assert!((v - want).abs() < 1e-6, "{what}: {v} for {want}");
            let (now, before) = (findings(&out), findings(&two));
            assert_eq!(now.is_empty(), clear, "{what}: {now:?}");
            assert!(
                now.iter().all(|kind| before.contains(kind)),
                "{what}: {now:?}"
            );
        }
    }
}

/// **What the refusal offers works**: `kind` of `other` and `pieces`, which
/// refuses with both as one operand, is one valid solid with one at a time,
/// in either order.
fn builds_in_turn(what: &str, kind: BooleanOp, other: &AtRestBody<f64>, pieces: [Body<f64>; 2]) {
    let refused = op(kind, other, &assembled(pieces.clone()))
        .map(|_| ())
        .unwrap_err();
    assert!(
        matches!(
            refused.kind(),
            BooleanErrorKind::TouchesItself | BooleanErrorKind::JoinedRestUnread
        ),
        "{what}: {refused}"
    );
    let [a, b] = pieces.map(finished);
    for (first, second) in [(&a, &b), (&b, &a)] {
        let one = built(what, op(kind, other, first));
        let out = built(what, op(kind, &one, second));
        assert_eq!(out.solids().count(), 1, "{what}");
        topo::validate_pseudomanifold(&out, out.records(), tol()).unwrap();
    }
}

#[test]
fn an_op_that_refuses_two_resting_pieces_builds_with_one_at_a_time() {
    use BooleanOp::{Subtract, Union};
    let (_, a, b) = SEATS[1];
    let flat = || [prism::<f64>(a, 0.0, 1.0), prism::<f64>(b, 1.0, 1.0)];
    let u = finished(prism::<f64>(U, 0.5, 1.0));
    let block = finished(prism::<f64>(BLOCK, -0.5, 3.0));
    builds_in_turn("a flat seat", Union, &u, flat());
    builds_in_turn("a flat seat, cut", Subtract, &block, flat());
    let seated = [bored(), pin(0.4, 1.0, -0.5, 1.5)];
    builds_in_turn("a seated pin", Union, &clamp(), seated);
}

/// A seated pin that stays a solid of its own is not asked about.
#[test]
fn a_seated_pin_that_stays_a_second_solid_builds() {
    let two = assembled([bored(), pin(0.4, 1.0, -0.5, 1.5)]);
    let y = (0.9, 1.1);
    for (what, on) in [
        ("a knob on the pin", [(0.9, 1.1), y, (0.8, 1.4)]),
        ("a bar on the block", [(-0.2, 0.2), y, (0.1, 0.3)]),
    ] {
        let out = built(what, op(BooleanOp::Union, &two, &joined([on])));
        assert_eq!(out.solids().count(), 2, "{what}");
    }
}

/// **A spline wall in a round bore is refused, seated or loose**: no door
/// reads a spline against another kind, and the loose peg's wall crosses the
/// plane of the block's top, so nothing proves the two apart. The loose one
/// is sound, and joins with one piece at a time.
/// *Not yet*: `work/atrest/a-loose-spline-peg-in-a-round-bore-is-not-certified-apart.md`.
#[test]
fn a_spline_peg_joined_to_its_bored_block_refuses_as_unread() {
    let circle = |r: f64| {
        bulge_loop(vec![
            (Point2::new(1.0 + r, 1.0), 1.0),
            (Point2::new(1.0 - r, 1.0), 1.0),
        ])
    };
    for r in [0.4, 0.3] {
        let peg = sweep::loft_body::<f64>(
            &[vec![circle(r)], vec![circle(r)]],
            &stacked_at(&[-0.5, 1.0]),
            &sweep::LoftMatch::InOrder,
            1,
            tol(),
        )
        .unwrap()
        .body
        .into_body();
        if r < 0.4 {
            builds_in_turn("loose", BooleanOp::Union, &clamp(), [bored(), peg.clone()]);
        }
        let two = assembled([bored(), peg]);
        let refused = op(BooleanOp::Union, &two, &clamp())
            .map(|_| ())
            .unwrap_err();
        assert!(
            matches!(
                refused,
                BooleanError::JoinedRestUnread {
                    why: RestUnread::Pair(topo::PairUnread::OutsideInventory),
                    ..
                }
            ),
            "{r}: {refused:?}"
        );
    }
}
