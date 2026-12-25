//! Two solids of one operand may lie on each other over an area with no
//! record to say so: the at-rest census reports two bars whose seat holds
//! an arc, and records it only where every wall about it clears. An op that
//! makes one solid of the two asks of their faces itself where nothing is on
//! record, and refuses rather than build the seat in as a crack. Where the
//! seat is on record a cut opens it, and a union that joins the two refuses
//! by the record. One that leaves them two solids, or takes the seat away, answers
//! as before.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::arc_seats::{Outline, SEATS, at_height, bars, prism};
use geom_core::test_support::rigid;
use geom_core::{Affine3, Bounds, Decide, Dual64, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_y, bored_block_of_arcs, brick, cylinder_of_arcs_at};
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
    topo::props::mass_properties_structural(body, tol())
        .unwrap()
        .volume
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
/// `z = 1` of it, by its record where it holds one.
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
    let held = seat_on_record(of).then_some(0);
    assert_eq!((operand, record), (side, held), "{what}");
    let seat = at_height(of, 1.0);
    assert!(
        faces[0] != faces[1] && faces.iter().all(|f| seat.contains(f)),
        "{what}: {faces:?} of {seat:?}"
    );
}

/// Whether `two` holds a record, which is of its seat.
fn seat_on_record(two: &AtRestBody<f64>) -> bool {
    match two.records().rows() {
        [] => false,
        [row] => {
            let seat = at_height(two, 1.0);
            assert!(
                (row.cells().iter()).all(|c| matches!(c, topo::Cell::Face(f) if seat.contains(f)))
            );
            true
        }
        more => panic!("{} records", more.len()),
    }
}

fn area(body: &AtRestBody<f64>) -> f64 {
    topo::props::mass_properties_structural(body, tol())
        .unwrap()
        .surface_area
}

/// What a cut by one of the arc tools answers.
#[derive(Clone, Copy)]
enum Cut {
    /// Refuses the tool's seat.
    Seat,
    /// Refuses before the gate.
    Before(BooleanErrorKind),
    /// One solid of this volume, clear of the seat.
    Builds(f64),
    /// One solid of this volume and area, the seat open in it: a crack left
    /// there would add its two sides to the area, and nothing to the volume.
    Opens(f64, f64),
}

/// **A cut by two bars at rest over an arc never leaves their seat in the
/// target as a crack**, refused or opened, for the three seats in three
/// poses: the seat inside
/// the target with the tool through it, the tool wholly inside, whose crack
/// parts two cavities of one solid, and the seat outside.
#[test]
fn a_cut_by_two_bars_at_rest_leaves_no_crack_at_their_seat() {
    use Cut::{Before, Builds, Opens, Seat};
    let revert = || Before(BooleanErrorKind::Revert);
    let half_disc = core::f64::consts::PI / 8.0;
    // The block of 13 × 12 × 1 less the bar below the seat, half its height.
    let outside = |foot: f64| Builds(156.0 - 0.5 * foot);
    // The first two bars' feet and outlines; they share one unit of area.
    let feet = 19.0 + 2.0 * half_disc;
    let round = 40.0 + core::f64::consts::PI;
    let cuts = [
        [
            Opens(156.0 - 0.5 * feet, 362.0 - 2.0 + 0.5 * round),
            Opens(468.0 - feet, 462.0 + 2.0 * feet + round - 2.0),
            outside(10.0 + half_disc),
        ],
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
            let want_area = want;
            match want {
                Seat => refuses_the_seat(&what, topo::Operand::B, &tool, cut),
                Before(kind) => {
                    assert_eq!(cut.map(|_| ()).map_err(|e| e.kind()), Err(kind), "{what}");
                }
                Builds(want) | Opens(want, _) => {
                    let out = built(&what, cut);
                    if let Opens(_, want) = want_area {
                        let got = area(&out);
                        assert!((got - want).abs() < 1e-9, "{what}: area {got} for {want}");
                        // A cavity, where there is one, is one.
                        assert!(out.shells().count() <= 2, "{what}");
                    }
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

/// **The pieces are known where the op cuts a face in**: a ball of the tool
/// pokes out of the block with no edge crossing it, so the op re-enters on a
/// tool whose ball it cut, and still tells the two bars apart. The seat's own
/// faces are not cut in, since only a sphere's are.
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
        if !seat_on_record(&three) {
            refuses_the_seat(what, topo::Operand::B, &three, cut);
            continue;
        }
        let out = built(what, cut);
        // The tools one at a time leave no seat to open.
        let mut whole = block.clone();
        for tool in [
            prism(a, 0.0, 1.0),
            prism(b, 1.0, 1.0),
            ball_poled_y(0.4, Vec3::new(8.0, 8.0, 2.7), tol()),
        ] {
            whole = built(what, op(BooleanOp::Subtract, &whole, &finished(tool)));
        }
        for (got, want) in [(volume(&out), volume(&whole)), (area(&out), area(&whole))] {
            assert!((got - want).abs() < 1e-9 * want, "{what}: {got} for {want}");
        }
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
/// end of one builds, and a seat on record stays there.
#[test]
fn two_bars_at_rest_that_stay_two_solids_build() {
    let knob = finished(brick::<f64>((9.0, 9.5), (-1.0, 2.0), (0.25, 0.75), tol()));
    for (what, a, b) in SEATS {
        let two = bars::<f64>(a, b).body;
        let out = built(what, op(BooleanOp::Union, &two, &knob));
        assert_eq!(out.solids().count(), 2, "{what}");
        assert_eq!(at_height(&out, 1.0).len(), 2, "{what}");
        assert_eq!(seat_on_record(&out), seat_on_record(&two), "{what}");
    }
}

/// **A split carries a seat on record to each side that holds both its
/// faces**: cut beside the seat, and through it.
#[test]
fn a_split_keeps_a_seat_on_record_where_both_its_faces_are() {
    let (what, a, b) = SEATS[0];
    let two = bars::<f64>(a, b).body;
    assert!(seat_on_record(&two), "{what}: the premise");
    for (x, solids) in [(5.0, [1, 2]), (0.3, [2, 2])] {
        let at = Point3::new(x, 0.0, 0.0);
        let plane = topo::test_support::split_plane(at, Vec3::unit_x(), tol());
        let cut = topo::split(&two, &plane, tol()).unwrap();
        let sides = [&cut.above, &cut.below].map(|side| side.body().unwrap());
        for (side, solids) in sides.into_iter().zip(solids) {
            assert_eq!(side.solids().count(), solids, "{what}, at {x}");
            assert_eq!(seat_on_record(side), solids == 2, "{what}, at {x}");
        }
        let sum: f64 = sides.into_iter().map(volume).sum();
        assert!((sum - volume(&two)).abs() < 1e-9, "{what}, at {x}: {sum}");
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
/// sliver five tolerances deep, too thin for a point certified inside both.
#[test]
fn a_joined_pair_that_is_not_read_refuses_as_unread() {
    const PLATE: Outline = &[
        (0.0, 0.0, 0.0),
        (4.0, 0.0, 0.0),
        (4.0, 4.0, 0.0),
        (0.0, 4.0, 0.0),
    ];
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
    let x = 4.5 - 5.0 * tol().eps();
    let boss = prism(&[(x, 1.5, 1.0), (x, 2.5, 1.0)], 1.0, 1.0);
    let two = assembled([prism(PLATE, 0.0, 1.0), boss]);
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
    let u = finished(prism::<f64>(U, 0.5, 1.0));
    let block = finished(prism::<f64>(BLOCK, 0.5, 1.0));
    for (what, a, b) in SEATS {
        let flat = || [prism::<f64>(a, 0.0, 1.0), prism::<f64>(b, 1.0, 1.0)];
        builds_in_turn(what, Union, &u, flat());
        // A cut opens a seat on record, with both at once.
        if seat_on_record(&assembled(flat())) {
            built(what, op(Subtract, &block, &assembled(flat())));
        } else {
            builds_in_turn(what, Subtract, &block, flat());
        }
    }
}

/// **A curved pair is not asked about, nor refused as unread**: a pin
/// through a bored block, joined to it by a clamp round the outside. A
/// loose pin is sound. One of the bore's own radius rests on its wall, and
/// that seat is not seen yet
/// (`work/scalar/a-cut-by-a-curved-seat-keeps-its-two-faces-held-apart-by-the-record.md`).
#[test]
fn a_pin_clamped_to_its_bored_block_is_not_refused_for_its_curved_pair() {
    let bar = |x, z| finished(brick::<f64>(x, (0.9, 1.1), z, tol()));
    let [arm, leg, foot] = [
        bar((1.0, 3.0), (0.7, 0.9)),
        bar((2.6, 3.0), (0.1, 0.9)),
        bar((1.8, 3.0), (0.1, 0.3)),
    ];
    let clamp = built("the clamp", op(BooleanOp::Union, &arm, &leg));
    let clamp = built("the clamp", op(BooleanOp::Union, &clamp, &foot));
    for (what, radius) in [("loose", 0.3), ("seated", 0.4)] {
        let pin = cylinder_of_arcs_at(3, radius, Point2::new(1.0, 1.0), -0.5, 1.5, tol());
        let both = assembled([bored_block_of_arcs(2, 2.0, 0.5, 0.4, tol()), pin]);
        let out = built(what, op(BooleanOp::Union, &both, &clamp));
        assert_eq!(out.solids().count(), 1, "{what}");
        assert_eq!(
            topo::validate_pseudomanifold(&out, out.records(), tol()).is_ok(),
            radius < 0.4,
            "{what}"
        );
    }
}

/// **A seat's face that merges with the other operand's keeps its piece**:
/// a bridge whose top lies in the seat's plane, flush with the lower bar's
/// beside the seat, so the two tops become one face, on either key.
#[test]
fn a_seat_merged_with_a_flush_bridge_still_refuses() {
    for (what, a, b) in SEATS {
        let two = bars::<f64>(a, b).body;
        for z0 in [0.5, 1.0] {
            let what = format!("{what}, bridge from {z0}");
            let bridge = finished(prism::<f64>(U, z0, 0.5));
            let last = op(BooleanOp::Union, &bridge, &two);
            refuses_the_seat(&what, topo::Operand::B, &two, last);
            let first = op(BooleanOp::Union, &two, &bridge);
            refuses_the_seat(&what, topo::Operand::A, &two, first);
        }
    }
}

/// **A seat's face the output stage parts keeps its piece**: the target's
/// tunnel has its apex line in the seat's plane, under the upper bar and
/// beside the seat, and the cut parts that bar's bottom along the line, the
/// seat falling to the face the parting made.
#[test]
fn a_seat_parted_along_a_tunnels_edge_still_refuses() {
    let turn = |axis: Vec3<f64>, angle: f64| {
        let about = geom_core::Point3::new(0.0, 0.0, 0.0);
        let turned = geom_core::Affine3::rotation_about_axis(about, axis, angle);
        geom_core::test_support::rigid(&turned, tol())
    };
    let tau = core::f64::consts::TAU;
    // Drawn across `y` and `z`, run along `x`, then turned half about.
    let tunnel = prism::<f64>(
        &[(-3.4, 0.3, 0.0), (-2.6, 0.3, 0.0), (-3.0, 1.0, 0.0)],
        -14.0,
        18.0,
    );
    let tunnel =
        topo::transform_rigid(&tunnel, &turn(Vec3::new(1.0, 1.0, 1.0), tau / 3.0)).unwrap();
    let tunnel =
        topo::transform_rigid(&tunnel, &turn(Vec3::new(0.0, 0.0, 1.0), tau / 2.0)).unwrap();
    let [_, (what, a, b), _] = SEATS;
    let two = bars::<f64>(a, b).body;
    let block = finished(prism::<f64>(BLOCK, -0.5, 3.0));
    let target = built(
        "the tunnel",
        op(BooleanOp::Subtract, &block, &finished(tunnel)),
    );
    refuses_the_seat(
        what,
        topo::Operand::B,
        &two,
        op(BooleanOp::Subtract, &target, &two),
    );
}

/// **Two pieces that stand apart are joined, whatever the gap between their
/// planes**: two round pins side by side, 0.02 apart, one's foot three
/// tolerances above the other's top. They share no area at any height.
#[test]
fn two_pins_apart_with_planes_in_band_are_joined() {
    const PIN: Outline = &[(-1.0, 0.0, 1.0), (1.0, 0.0, 1.0)];
    const BESIDE: Outline = &[(1.0, 0.3, 1.0), (3.0, 0.3, 1.0)];
    let block = finished(prism::<f64>(
        &[
            (-5.0, -5.0, 0.0),
            (5.0, -5.0, 0.0),
            (5.0, 5.0, 0.0),
            (-5.0, 5.0, 0.0),
        ],
        -0.5,
        3.0,
    ));
    for gap in [0.0, 3.0, -3.0, 9.0] {
        let two = assembled([
            prism(PIN, 0.0, 1.0),
            prism(BESIDE, 1.0 + gap * tol().eps(), 1.0),
        ]);
        let out = built(
            &format!("{gap} tolerances"),
            op(BooleanOp::Subtract, &block, &two),
        );
        topo::validate_pseudomanifold(&out, out.records(), tol()).unwrap();
    }
}

/// A block standing on a plate 80 long, the plate turned by `turn` about the
/// line on its top at `x = pivot`; the block's foot is `x` 0 to 1.
fn block_on_a_turned_plate(turn: f64, pivot: f64) -> [Body<f64>; 2] {
    let plate = brick((-40.0, 40.0), (-1.0, 0.0), (-1.0, 1.0), tol());
    let about =
        Affine3::rotation_about_axis(Point3::new(pivot, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), turn);
    let plate = topo::transform_rigid(&plate, &rigid(&about, tol())).unwrap();
    [plate, brick((0.0, 1.0), (0.0, 1.0), (-0.5, 0.5), tol())]
}

/// From the block's side round to the plate's top, clear of the seat.
const ELBOW: Outline = &[
    (0.5, 0.3, 0.0),
    (2.0, 0.3, 0.0),
    (2.0, -0.5, 0.0),
    (3.0, -0.5, 0.0),
    (3.0, 0.8, 0.0),
    (0.5, 0.8, 0.0),
];

/// **A small face that never leaves a long one's plane rests on it, however
/// far the long one's ends stand off**: Door 1 reads the two planes apart by
/// the plate's ends, 20 tolerances and more off the block's foot, and the
/// block's whole foot is within one of the plate.
#[test]
fn a_block_on_a_long_plate_a_few_tolerances_out_of_true_refuses() {
    let elbow = finished(prism::<f64>(ELBOW, -0.2, 0.4));
    for k in [1.0, -1.0, 0.5] {
        let two = assembled(block_on_a_turned_plate(k * tol().eps(), 0.5));
        let refused = op(BooleanOp::Union, &two, &elbow).map(|_| ()).unwrap_err();
        assert!(
            matches!(
                refused,
                BooleanError::JoinedRestUnread {
                    why: RestUnread::Unparted,
                    ..
                }
            ),
            "{k} tolerances: {refused:?}"
        );
    }
}

/// **Two long bars turned about their length are a seat, however far off a
/// ball round both would put their planes**: no point of either's face is
/// past one tolerance of the other. The same two with 20 tolerances between
/// them are joined.
#[test]
fn a_long_bar_turned_a_few_tolerances_on_another_refuses() {
    let e = tol().eps();
    let wide = (-9.0, 9.0);
    let target = finished(brick::<f64>(wide, wide, wide, tol()));
    // From the end of the upper bar round to the end of the lower.
    let bar = |x, z| finished(brick::<f64>(x, (0.0, 0.02), z, tol()));
    let clamp = [
        bar((4.5, 5.0), (-0.6, 0.6)),
        bar((3.5, 5.0), (0.4, 0.6)),
        bar((3.5, 5.0), (-0.6, -0.4)),
    ]
    .into_iter()
    .reduce(|all, part| built("the clamp", op(BooleanOp::Union, &all, &part)))
    .unwrap();
    let two = |k: f64, gap: f64| {
        let low = brick::<f64>((-4.0, 4.0), (-0.05, 0.05), (-1.0, 0.0), tol());
        let top = brick::<f64>((-3.9, 3.9), (-0.04, 0.04), (gap * e, 1.0), tol());
        let about = Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            k * e,
        );
        assembled([
            low,
            topo::transform_rigid(&top, &rigid(&about, tol())).unwrap(),
        ])
    };
    let ops = |two: &AtRestBody<f64>| {
        [
            ("cut", op(BooleanOp::Subtract, &target, two)),
            ("clamped", op(BooleanOp::Union, two, &clamp)),
        ]
    };
    for k in [15.0, 20.0] {
        for (what, answer) in ops(&two(k, 0.0)) {
            let refused = answer.map(|_| ()).unwrap_err();
            assert!(
                matches!(
                    refused.kind(),
                    BooleanErrorKind::JoinedRestUnread | BooleanErrorKind::TouchesItself
                ),
                "{what}, {k} tolerances: {refused}"
            );
        }
        for (what, answer) in ops(&two(k, 20.0)) {
            let out = built(what, answer);
            assert_eq!(out.solids().count(), 1, "{what}, {k} tolerances");
            topo::validate_pseudomanifold(&out, out.records(), tol()).unwrap();
        }
    }
}

/// **A wedge of a gap is no rest**: the block touches the plate along one
/// edge of its foot, and the foot's other edge stands off it.
#[test]
fn a_block_that_touches_a_plate_along_one_edge_is_joined() {
    let elbow = finished(prism::<f64>(ELBOW, -0.2, 0.4));
    for turn in [1e-3, 1e3 * tol().eps()] {
        let two = assembled(block_on_a_turned_plate(-turn, 0.0));
        let out = built(
            &format!("turned {turn}"),
            op(BooleanOp::Union, &two, &elbow),
        );
        assert_eq!(out.solids().count(), 1, "{turn}");
    }
}
