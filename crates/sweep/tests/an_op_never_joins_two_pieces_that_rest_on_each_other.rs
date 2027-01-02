//! Two solids of one operand may lie on each other over an area with no
//! record to say so: the at-rest census records a seat only where every wall
//! about it clears and every other touch of the two reads. An op that
//! makes one solid of the two asks of their faces itself where nothing is on
//! record, and refuses rather than build the seat in as a crack. Where the
//! seat is on record a cut opens it, and a union that joins the two refuses
//! by the record. One that leaves them two solids, or takes the seat away, answers
//! as before.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::arc_seats::{OFF_THE_RECORD, Outline, SEATS, at_height, bars, prism};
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
    BooleanResult, Built, CensusContact, RestUnread, SweepStrategy, ValidationError,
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
        more => panic!("{} records: {more:?}", more.len()),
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
    /// One solid of this volume, clear of the seat.
    Builds(f64),
    /// One solid of this volume and area, the seat open in it: a crack left
    /// there would add its two sides to the area, and nothing to the volume.
    Opens(f64, f64),
}

/// **A cut by two bars at rest over an arc never leaves their seat in the
/// target as a crack**, refused or opened, for the four seats in three
/// poses: the seat inside
/// the target with the tool through it, the tool wholly inside, whose crack
/// parts two cavities of one solid, and the seat outside.
#[test]
fn a_cut_by_two_bars_at_rest_leaves_no_crack_at_their_seat() {
    use Cut::{Builds, Opens, Seat};
    // The block of 13 × 12 × 1 less the bar below the seat, half its height.
    let outside = |foot: f64| Builds(156.0 - 0.5 * foot);
    // Two bars by the area of the lower one's foot and of the upper one's, the
    // area that the two share, and the length of the two outlines.
    let on_record = |[lower, upper]: [f64; 2], shared: f64, round: f64| {
        let feet = lower + upper;
        let ledges = 2.0 * shared;
        [
            Opens(156.0 - 0.5 * feet, 362.0 - ledges + 0.5 * round),
            Opens(468.0 - feet, 462.0 + 2.0 * feet + round - ledges),
            outside(lower),
        ]
    };
    let pi = core::f64::consts::PI;
    let half_disc = pi / 8.0;
    let ends = on_record([10.0 + half_disc, 9.0 + half_disc], 1.0, 40.0 + pi);
    // What a round corner of radius a half takes from the square one.
    let off = 0.25 - pi / 16.0;
    let corner = on_record([10.0, 9.0 - off], 1.0 - off, 41.0 + pi / 4.0);
    let cuts = [ends, ends, corner, [Seat, Seat, outside(10.0)]];
    let seats = SEATS.into_iter().chain([OFF_THE_RECORD]);
    for ((what, a, b), cuts) in seats.zip(cuts) {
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
    let [ends, near, _] = SEATS;
    for (what, a, b) in [ends, near, OFF_THE_RECORD] {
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
    let (_, a, b) = OFF_THE_RECORD;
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
/// faces**: cut beside the seat, and through it. Through it, the cut makes an
/// edge of each bar at the seat's height, and the two lie along each other: a
/// touch of its own, on record too.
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
            let seat = at_height(side, 1.0);
            let (seats, cuts): (Vec<_>, Vec<_>) = (side.records().rows().iter())
                .map(|row| row.cells())
                .partition(|cells| {
                    (cells.iter()).all(|c| matches!(c, topo::Cell::Face(f) if seat.contains(f)))
                });
            assert_eq!(seats.len(), usize::from(solids == 2), "{what}, at {x}");
            let points: std::collections::BTreeMap<_, _> = side.vertex_points().collect();
            let on_the_cut = |cell: &topo::Cell| {
                let topo::Cell::Edge(e) = *cell else {
                    return false;
                };
                let (a, b) = side.edge_vertices(e).unwrap();
                [a, b].iter().all(|v| {
                    let p = points[v];
                    (p.x - x).abs() < 1e-9 && (p.z - 1.0).abs() < 1e-9
                })
            };
            assert_eq!(cuts.len(), usize::from(x < 1.0), "{what}, at {x}: {cuts:?}");
            assert!(cuts.iter().flatten().all(on_the_cut), "{what}: {cuts:?}");
            topo::validate_pseudomanifold(side, side.records(), tol()).unwrap();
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
            TouchesItself,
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

/// Two pieces that no area joins build where they stand apart (`clear`), and
/// the result validates. Two that share a line or a point of a curved face
/// refuse, since no record says so
/// (`an_op_settles_how_the_pieces_it_joins_meet.rs`).
#[test]
fn a_union_that_joins_two_pieces_with_no_curved_area_between_them_builds_where_they_are_clear() {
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
        if !clear {
            for (side, a, b) in [
                (topo::Operand::A, &two, &clamp),
                (topo::Operand::B, &clamp, &two),
            ] {
                let refused = op(BooleanOp::Union, a, b).map(|_| ()).unwrap_err();
                let BooleanError::JoinedTouchUnsettled { operand, .. } = refused else {
                    panic!("{what}: {refused}")
                };
                assert_eq!(operand, side, "{what}");
            }
            continue;
        }
        let shared = volume(&built(what, op(BooleanOp::Intersect, &two, &clamp)));
        let want = volume(&two) + volume(&clamp) - shared;
        for (a, b) in [(&two, &clamp), (&clamp, &two)] {
            let out = built(what, op(BooleanOp::Union, a, b));
            assert_eq!(out.solids().count(), 1, "{what}");
            let v = volume(&out);
            assert!((v - want).abs() < 1e-6, "{what}: {v} for {want}");
            topo::validate_pseudomanifold(&out, out.records(), tol()).unwrap();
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
    let u = finished(prism::<f64>(U, 0.5, 1.0));
    let block = finished(prism::<f64>(BLOCK, 0.5, 1.0));
    for (what, a, b) in SEATS.into_iter().chain([OFF_THE_RECORD]) {
        let flat = || [prism::<f64>(a, 0.0, 1.0), prism::<f64>(b, 1.0, 1.0)];
        builds_in_turn(what, Union, &u, flat());
        // A cut opens a seat on record, with both at once.
        let both = assembled(flat());
        if seat_on_record(&both) {
            built(what, op(Subtract, &block, &both));
        } else {
            builds_in_turn(what, Subtract, &block, flat());
        }
    }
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

/// **A spline wall seated in a round bore is refused, and a loose one joins
/// where its net stands clear of the bore.** No door reads a spline against
/// another kind, so what parts the two is the wall's control net alone. A
/// lofted half circle's net of radius 0.3 lies inside the bore's 0.4; one of
/// 0.39 is as loose and is refused, and joins with one piece at a time.
/// *Not yet*: `work/atrest/a-loose-spline-peg-in-a-round-bore-is-not-certified-apart.md`.
#[test]
fn a_spline_peg_in_its_bored_block_joins_where_its_net_stands_clear() {
    let circle = |r: f64| {
        bulge_loop(vec![
            (Point2::new(1.0 + r, 1.0), 1.0),
            (Point2::new(1.0 - r, 1.0), 1.0),
        ])
    };
    for r in [0.4, 0.39, 0.3] {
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
        let two = assembled([bored(), peg.clone()]);
        if r < 0.35 {
            let shared = volume(&built("loose", op(BooleanOp::Intersect, &two, &clamp())));
            let out = built("loose", op(BooleanOp::Union, &two, &clamp()));
            assert_eq!(out.solids().count(), 1, "loose");
            assert_eq!(
                topo::validate_pseudomanifold(&out, out.records(), tol()),
                Ok(()),
                "loose"
            );
            let (got, want) = (volume(&out), volume(&two) + volume(&clamp()) - shared);
            assert!((got - want).abs() < 1e-5, "loose: {got} for {want}");
            continue;
        }
        if r < 0.4 {
            builds_in_turn("loose", BooleanOp::Union, &clamp(), [bored(), peg]);
        }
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

/// **A seat's face that merges with the other operand's keeps its piece**:
/// a bridge whose top lies in the seat's plane, flush with the lower bar's
/// beside the seat, so the two tops become one face, on either key. Red where
/// a piece of a seat's face that only abuts the other face is not read as
/// apart from it, and the seat's record cannot be carried to say so.
#[test]
fn a_seat_merged_with_a_flush_bridge_still_refuses() {
    let square: Outline = &[
        (0.0, 0.0, 0.0),
        (10.0, 0.0, 0.0),
        (10.0, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ];
    let across: Outline = &[
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (1.0, 9.0, 0.0),
        (0.0, 9.0, 0.0),
    ];
    let more = [OFF_THE_RECORD, ("square bars", square, across)];
    for (what, a, b) in SEATS.into_iter().chain(more) {
        let two = bars::<f64>(a, b).body;
        for z0 in [0.5, 1.0] {
            let what = format!("{what}, bridge from {z0}");
            let bridge = finished(prism::<f64>(U, z0, 0.5));
            let last = op(BooleanOp::Union, &bridge, &two);
            let first = op(BooleanOp::Union, &two, &bridge);
            refuses_the_seat(&what, topo::Operand::B, &two, last);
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
    let (what, a, b) = OFF_THE_RECORD;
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

/// **Two flat faces with arcs that share an edge and no area are joined.** A
/// slab lies along a block's rim from outside, its foot in the plane of the
/// block's top, each with one corner rounded away from the other. A bar joins
/// them clear of the rim's ends. Red where the op's own reading of the two
/// faces leaves a pair with arcs unread.
#[test]
fn two_faces_with_arcs_that_share_an_edge_alone_are_joined() {
    const QUARTER: f64 = core::f64::consts::SQRT_2 - 1.0;
    let block = || {
        let outline = [
            (0.25, 0.0, 0.0),
            (3.0, 0.0, 0.0),
            (3.0, 2.0, 0.0),
            (0.0, 2.0, 0.0),
            (0.0, 0.25, QUARTER),
        ];
        prism::<f64>(&outline, 0.0, 1.0)
    };
    let slab = || {
        let outline = [
            (0.0, 2.0, 0.0),
            (3.0, 2.0, 0.0),
            (3.0, 3.75, QUARTER),
            (2.75, 4.0, 0.0),
            (0.0, 4.0, 0.0),
        ];
        prism::<f64>(&outline, 1.0, 1.0)
    };
    let bar = finished(bar_over_the_rim());
    let two = assembled([block(), slab()]);
    for (order, (a, b)) in [("two first", (&two, &bar)), ("bar first", (&bar, &two))] {
        let out = built(order, op(BooleanOp::Union, a, b));
        assert_eq!(out.solids().count(), 1, "{order}");
        topo::validate_pseudomanifold(&out, out.records(), tol()).unwrap();
    }
}

/// **A seat thirty tolerances deep under an arc is refused as a seat**, and not
/// as a pair left unread: a round post stands over a block's edge but for a lens
/// that deep. No point is certified inside both faces there, so the area that
/// the two outlines bound is what says so. A bar joins the two beside it. Red
/// where the op reads no area off an outline with an arc.
#[test]
fn a_thin_lens_of_a_seat_is_refused_as_the_seat() {
    let deep = 30.0 * tol().eps();
    let block = brick((0.0, 3.0), (0.0, 2.0), (0.0, 1.0), tol());
    let x = 3.5 - deep;
    let post = prism::<f64>(&[(x, 0.5, 1.0), (x, 1.5, 1.0)], 1.0, 1.0);
    let two = assembled([block, post]);
    let bar = finished(brick::<f64>((2.5, 3.4), (1.2, 1.4), (0.5, 1.5), tol()));
    let joined = op(BooleanOp::Union, &two, &bar);
    refuses_the_seat("a lens", topo::Operand::A, &two, joined);
}

/// A cut by `pieces` of a brick that holds both whole, which leaves one solid
/// with a cavity for the two.
fn cut_out(pieces: [Body<f64>; 2]) -> Result<BooleanResult<f64>, BooleanError> {
    let wide = (-9.0, 9.0);
    let target = finished(brick::<f64>(wide, wide, wide, tol()));
    op(BooleanOp::Subtract, &target, &assembled(pieces))
}

/// `pieces`, a block about a hole and what fills it, joined by a strap from the
/// top of the one round to the top of the other, clear of the wall between them.
fn strapped(pieces: [Body<f64>; 2]) -> Result<BooleanResult<f64>, BooleanError> {
    let bar = |x, z| finished(brick::<f64>(x, (-0.2, 0.2), z, tol()));
    let strap = [
        bar((-0.2, 0.2), (MID, 2.0)),
        bar((-0.1, 2.5), (1.5, 1.9)),
        bar((2.0, 2.4), (0.9, 1.8)),
    ]
    .into_iter()
    .reduce(|all, part| built("the strap", op(BooleanOp::Union, &all, &part)))
    .unwrap();
    op(BooleanOp::Union, &assembled(pieces), &strap)
}

/// Whether `refused` is a cut's, for want of a reading of whether two pieces of
/// its tool overlap: no answer of theirs says that they share nothing, so it
/// comes before the run.
fn unread_tool(refused: &BooleanError) -> bool {
    matches!(refused, BooleanError::ToolFuseRefused { why }
        if matches!(**why, topo::ToolFuseRefusal::Unread { .. }))
}

/// A round block, `z` 0 to 1, about a hole of radius `r(z)`, and a coin of
/// radius `q(z)`, its heights `z`, its seam turned off the block's.
fn coin_in_hole(
    r: impl Fn(f64) -> f64,
    q: impl Fn(f64) -> f64,
    (lo, hi): (f64, f64),
) -> [Body<f64>; 2] {
    let block = turned(&[
        (r(0.0), 0.0, 0.0),
        (3.0, 0.0, 0.0),
        (3.0, 1.0, 0.0),
        (r(1.0), 1.0, 0.0),
    ]);
    let coin = turned(&[
        (0.0, lo, 0.0),
        (q(lo), lo, 0.0),
        (q(hi), hi, 0.0),
        (0.0, hi, 0.0),
    ]);
    [block, about(&coin, Vec3::new(0.0, 0.0, 1.0), 0.0, 0.4)]
}

/// `body` turned by `turn` about the axis `axis` through `z` on the z axis.
fn about(body: &Body<f64>, axis: Vec3<f64>, z: f64, turn: f64) -> Body<f64> {
    let by = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, z), axis, turn);
    topo::transform_rigid(body, &rigid(&by, tol())).unwrap()
}

/// The height the coins stand about.
const MID: f64 = 0.37;

/// The heights `h` about [`MID`].
fn high(h: f64) -> (f64, f64) {
    (MID - h / 2.0, MID + h / 2.0)
}

/// Pairs of a hole and what fills it, on two carriers by Door 1's reading,
/// each wall within a tolerance of the other over all of the lower one, and
/// drawn in by `gap`: a coin turned a few tolerances in its bore or its cone,
/// a coin in a taper so slow that the rounding of its radii moves its apex
/// past the band, and a cone against a cylinder both ways round.
fn on_two_carriers(gap: f64) -> Vec<(String, [Body<f64>; 2])> {
    let e = tol().eps();
    let x = Vec3::new(1.0, 0.0, 0.0);
    let mut out = Vec::new();
    for k in [10.0, 20.0, 40.0] {
        let [block, coin] = coin_in_hole(|_| 1.0, |_| 1.0 - gap, high(0.02));
        let coin = about(&coin, x, MID, k * e);
        out.push((format!("a coin turned {k} tolerances"), [block, coin]));
        // About the point of the axis the wall's normals run to, so the wall
        // moves along itself.
        let cone = |z: f64| 1.0 + 0.5 * z;
        let [block, coin] = coin_in_hole(cone, |z| cone(z) - gap, high(0.02));
        let coin = about(&coin, x, MID + 0.5 * cone(MID), k * e);
        out.push((
            format!("a coin turned {k} tolerances in a cone"),
            [block, coin],
        ));
    }
    // A slower cone than these does not build at the finest tolerance: its
    // seam's chart is off by more than that.
    let fine = e < 1e-11;
    let tapers: &[f64] = if fine {
        &[3e-3, 1e-3]
    } else {
        &[3e-3, 1e-3, 3e-4]
    };
    for &s in tapers {
        let r = |z: f64| 1.0 + s * z;
        let pieces = coin_in_hole(r, |z| r(z) - gap, high(0.1));
        out.push((format!("a taper of {s}"), pieces));
    }
    if fine {
        return out;
    }
    // A slow cone and a cylinder, half a tolerance off each other at the ends
    // of what they share.
    let s = 1e-5_f64.max(20.0 * e);
    let heights = high(e / s);
    let slow = |z: f64| 1.0 + s * (z - MID);
    out.push((
        "a round coin in a cone's hole".to_string(),
        coin_in_hole(slow, |_| 1.0 - gap, heights),
    ));
    let [bore, long] = coin_in_hole(|_| 1.0, |z| slow(z) - gap, high(0.5));
    let slab = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), heights, tol());
    let slice = built(
        "a slice of the cone",
        op(BooleanOp::Intersect, &finished(long), &finished(slab)),
    );
    out.push((
        "a slice of a cone in a round bore".to_string(),
        [bore, slice.into_body()],
    ));
    out
}

/// **Two carriers that Door 1 reads apart hold a seat all the same**, where
/// the two faces stay within the band of each other over all of one. A cut by
/// the two may refuse before it runs, where nothing reads whether they overlap.
#[test]
fn a_seat_on_two_carriers_that_the_faces_never_leave_refuses() {
    for (what, pieces) in on_two_carriers(0.0) {
        let refused = cut_out(pieces.clone()).map(|_| ()).unwrap_err();
        let rest = |refused: &BooleanError| {
            matches!(
                refused.kind(),
                BooleanErrorKind::JoinedRestUnread | BooleanErrorKind::TouchesItself
            )
        };
        // The two faster tapers are read whole at the default tolerance.
        let read = (1e-11..1e-8).contains(&tol().eps())
            && ["a taper of 0.003", "a taper of 0.001"].contains(&&*what);
        assert!(
            rest(&refused) || !read && unread_tool(&refused),
            "{what}: {refused}"
        );
        // The strap's own edges, near a ruling of a slow cone, may not be read.
        let refused = strapped(pieces).map(|_| ()).unwrap_err();
        assert!(
            rest(&refused) || !read && !what.starts_with("a coin turned"),
            "{what}, strapped: {refused}"
        );
    }
}

/// **The same pairs with 100 tolerances between their walls are joined**. Only
/// a cone so slow that it is nearly a cylinder may refuse, because nothing
/// reads whether it and its hole overlap
/// (`work/bypiece/a-cut-by-two-round-pieces-that-nearly-touch-refuses-unread.md`).
#[test]
fn two_near_walls_on_two_carriers_are_joined() {
    // At the finest tolerance the faster tapers are too slow as well.
    let slow = if tol().eps() < 1e-11 {
        ["a taper", "a round coin"]
    } else {
        ["a taper of 0.0003", "a round coin"]
    };
    for (what, pieces) in on_two_carriers(100.0 * tol().eps()) {
        match cut_out(pieces) {
            Err(refused) if unread_tool(&refused) => {
                assert!(
                    slow.iter().any(|s| what.starts_with(s)),
                    "{what}: {refused}"
                );
            }
            answer => {
                let out = built(&what, answer);
                assert_eq!(out.solids().count(), 1, "{what}");
                topo::validate_pseudomanifold(&out, out.records(), tol()).unwrap();
            }
        }
    }
}

/// **Twenty tolerances of gap are no seat**: a coin turned in its bore, strapped
/// to its block, is not refused as a rest. The union refuses all the same, for
/// want of a reading of whether the two overlap, which comes after the gate has
/// passed.
#[test]
fn a_coin_twenty_tolerances_clear_of_its_bore_is_no_rest() {
    let (what, pieces) = on_two_carriers(20.0 * tol().eps()).swap_remove(1);
    let refused = strapped(pieces).map(|_| ()).unwrap_err();
    assert!(
        matches!(
            refused,
            BooleanError::SolidsOverlap {
                unread: Some(_),
                ..
            }
        ),
        "{what}: {refused:?}"
    );
}

/// **Two such walls sunk into each other are not cut out as they stand**: they
/// would cross in one cavity. That is what the refusal of a pair that nothing
/// reads is for, since a slow cone's gap and its overlap read alike.
#[test]
fn two_near_walls_that_cross_are_not_left_standing() {
    for sunk in [20.0, 1000.0] {
        let pairs = on_two_carriers(-sunk * tol().eps());
        for (what, pieces) in pairs.into_iter().rev().take(3) {
            if let Ok(out) = cut_out(pieces) {
                let out = built(&what, Ok(out));
                topo::validate_pseudomanifold(&out, out.records(), tol())
                    .unwrap_or_else(|f| panic!("{what}, {sunk} tolerances: {f:?}"));
            }
        }
    }
}

/// **Two walls on carriers too close to call refuse by that margin alone**:
/// a coin turned three tolerances in its bore, and strapped to it. One piece at a time meets the
/// same margin, so the refusal does not send its reader there.
#[test]
fn a_coin_too_close_to_call_refuses_by_its_margin() {
    let [block, coin] = coin_in_hole(|_| 1.0, |_| 1.0, high(0.02));
    let coin = about(&coin, Vec3::new(1.0, 0.0, 0.0), MID, 3.0 * tol().eps());
    let refused = strapped([block, coin]).map(|_| ()).unwrap_err();
    assert!(
        matches!(
            refused,
            BooleanError::JoinedRestUnread {
                why: RestUnread::Carriers(_),
                ..
            }
        ),
        "{refused:?}"
    );
    let said = refused.to_string();
    assert_eq!(said.matches("Recourse").count(), 1, "{said}");
    assert!(!said.contains("at a time"), "{said}");
}

/// **A cut by two pieces that nothing reads apart refuses so, though a
/// reading of their two walls finds no shared area**: the bore of a block
/// cut down to half its height on one side, and a piece of a coin turned
/// three tolerances that stands over the cut-down side. The two outlines
/// interlock, so no direction parts the faces, and only their regions do; and
/// nothing reads from that whether the two overlap.
#[test]
fn a_wall_that_interlocks_with_a_near_one_refuses_as_unread() {
    let [block, coin] = coin_in_hole(|_| 1.0, |_| 1.0, (0.6, 0.8));
    let low = brick::<f64>((-9.0, 9.0), (-9.0, 0.0), (0.5, 9.0), tol());
    let block = built(
        "the block cut down",
        op(BooleanOp::Subtract, &finished(block), &finished(low)),
    );
    let side = brick::<f64>((-9.0, 9.0), (-9.0, -0.1), (-9.0, 9.0), tol());
    let coin = built(
        "a side of the coin",
        op(BooleanOp::Intersect, &finished(coin), &finished(side)),
    );
    let coin = about(
        &coin.into_body(),
        Vec3::new(1.0, 0.0, 0.0),
        0.7,
        3.0 * tol().eps(),
    );
    let refused = cut_out([block.into_body(), coin]).map(|_| ()).unwrap_err();
    assert!(unread_tool(&refused), "{refused:?}");
}

/// `outline`'s corners with straight sides, as [`prism`] takes them.
fn straight(outline: &[(f64, f64)]) -> Vec<(f64, f64, f64)> {
    outline.iter().map(|&(x, y)| (x, y, 0.0)).collect()
}

/// A block, and a post standing on it whose foot reaches the middle of the
/// block's rim by a corner, so that the block's top passes that point twice.
fn block_and_post() -> [Body<f64>; 2] {
    let foot = straight(&[(1.75, 1.8), (1.6, 2.0), (1.45, 1.8), (1.6, 1.6)]);
    [
        brick((0.0, 3.0), (0.0, 2.0), (0.0, 1.0), tol()),
        prism(&foot, 1.0, 0.5),
    ]
}

/// A bar through the block's rim, clear of the post.
fn bar_over_the_rim() -> Body<f64> {
    brick((0.6, 1.1), (0.7, 3.4), (0.5, 1.5), tol())
}

/// Every order of `0..n`.
fn orders(n: usize) -> Vec<Vec<usize>> {
    let Some(last) = n.checked_sub(1) else {
        return vec![Vec::new()];
    };
    let mut all = Vec::new();
    for order in orders(last) {
        for at in 0..n {
            let mut order = order.clone();
            order.insert(at, last);
            all.push(order);
        }
    }
    all
}

/// **Two pieces that share a stretch of rim are joined, though a third stands
/// on that rim by a corner.** A slab lies along the block's rim from outside,
/// its foot in the plane of the block's top, and the two share the rim's run
/// and no area. A bar joins them. In every order the union has the volume and
/// the surface that the pieces owe, so no seat is left inside it. Red where a
/// face that passes a corner twice is not read there.
#[test]
fn two_pieces_along_a_rim_that_a_third_touches_by_a_corner_are_joined() {
    // The slab ends at the post's corner, and runs past it.
    for end in [1.6, 2.4] {
        let [block, post] = block_and_post();
        let slab = brick((0.4, end), (2.0, 3.0), (1.0, 1.2), tol());
        let pieces = [block, post, slab, bar_over_the_rim()].map(finished);
        let long = end - 0.4;
        let owed = 6.0 + 0.03 + 0.2 * long + 1.35 - 0.325 - 0.1;
        // The post hides its foot twice, and the bar what it shares with the
        // block and with the slab.
        let slab_area = 2.0 * (long + 0.2 * long + 0.2);
        let surface = 22.0 + 0.62 + slab_area + 9.1 - 0.12 - 3.1 - 1.6;
        for order in orders(pieces.len()) {
            let what = format!("slab to {end}, order {order:?}");
            let mut whole = pieces[order[0]].clone();
            for &i in &order[1..] {
                whole = built(&what, op(BooleanOp::Union, &whole, &pieces[i]));
            }
            let read =
                topo::mass_properties(&whole, tol(), topo::test_support::pinned_resolution(tol()))
                    .unwrap()
                    .enclosure;
            assert!((read.volume - owed).abs() < 1e-6, "{what}: {}", read.volume);
            assert!(
                (read.surface_area - surface).abs() < 1e-6,
                "{what}: {} of {surface}",
                read.surface_area
            );
            assert_eq!(whole.solids().count(), 1, "{what}");
        }
    }
}

/// **A piece that lies along such a rim and over it too still refuses.** The
/// slab reaches in over the block beside the post, so the two rest on each
/// other, and share the run of rim at the post's corner as well. The census
/// records the seat, with straight sides or with an arc in one. Red where the
/// census does not place the touch at that corner and so records no seat.
#[test]
fn a_piece_that_reaches_over_a_rim_a_third_touches_by_a_corner_refuses_its_seat() {
    let [block, post] = block_and_post();
    let block = built(
        "the post on the block",
        op(BooleanOp::Union, &finished(block), &finished(post)),
    )
    .into_body();
    for (what, bulge) in [("a straight seat", 0.0), ("a round one", 0.3)] {
        let mut slab = straight(&[
            (0.4, 1.5),
            (1.3, 1.5),
            (1.3, 2.0),
            (2.4, 2.0),
            (2.4, 3.0),
            (0.4, 3.0),
        ]);
        slab[0].2 = bulge;
        let two = assembled([block.clone(), prism(&slab, 1.0, 0.2)]);
        let joined = op(BooleanOp::Union, &two, &finished(bar_over_the_rim()));
        let refused = joined.map(|_| ()).unwrap_err();
        let BooleanError::TouchesItself {
            operand: topo::Operand::A,
            record,
            faces,
        } = refused
        else {
            panic!("{what}: {refused}")
        };
        assert!(record.is_some(), "{what}");
        let seat = at_height(&two, 1.0);
        assert!(
            faces[0] != faces[1] && faces.iter().all(|f| seat.contains(f)),
            "{what}: {faces:?} of {seat:?}"
        );
    }
}

/// **What stands on a face and meets the point where two edges of that face
/// touch rests on it, and the seat answers for the touch.** Two discs that
/// touch at the origin are made one solid by a plate, with no vertex where they
/// touch. A wedge stands over either disc with its corner there, or a coin
/// whose rim touches both. Whichever arc the point is first placed on, both
/// bound the top there. Red where the top is read from that arc alone: over the
/// other disc what stands there then has a finding of its own.
///
/// Counted beside the body alone, whose own touch is found again, since an
/// assembly of bare solids carries no records. The seat has an arc and is
/// reported as one.
#[test]
fn what_stands_on_the_touch_of_a_faces_own_two_edges_is_answered_for_by_its_seat() {
    // Each disc's two corners are at its least and greatest `y`.
    let discs = || [-0.5, 0.5].map(|x| prism::<f64>(&[(x, -0.5, 1.0), (x, 0.5, 1.0)], 0.0, 1.0));
    let plate = || {
        let corners = [(-0.6, -1.0), (0.6, -1.0), (0.6, -0.4), (-0.6, -0.4)];
        prism::<f64>(&straight(&corners), 0.0, 1.0)
    };
    let union =
        |a: &AtRestBody<f64>, b: Body<f64>| built("a union", op(BooleanOp::Union, a, &finished(b)));
    let [left, right] = discs();
    let plate_second = union(&union(&finished(left), plate()), right);
    let [left, right] = discs();
    let plate_last = union(&union(&finished(left), right), plate());
    let touches = |solids: Body<f64>| {
        let stood = topo::finish_assembled(Assembled::of_solids(solids), tol()).unwrap();
        let of_faces = |contact: &CensusContact| {
            use CensusContact::{ConformalPatch, FaceFaceTangent};
            matches!(contact, ConformalPatch { .. } | FaceFaceTangent { .. })
        };
        let found = stood.findings.iter().filter(|found| {
            matches!(found, ValidationError::UnrecordedContact { contact, .. } if !of_faces(contact))
        });
        found.count()
    };
    for (order, body) in [("second", plate_second), ("last", plate_last)] {
        assert_eq!(body.solids().count(), 1, "the plate {order}");
        for over in [0.0_f64, 180.0] {
            let out = |degrees: f64| {
                let turn = (over + degrees).to_radians();
                (0.3 * turn.cos(), 0.3 * turn.sin())
            };
            let wedge = straight(&[(0.0, 0.0), out(-20.0), out(20.0)]);
            let (x, _) = out(0.0);
            let coin = vec![(x, -0.3, 1.0), (x, 0.3, 1.0)];
            for (what, outline) in [("a wedge", wedge), ("a coin", coin)] {
                let mut two = body.clone().into_body();
                let alone = touches(two.clone());
                let stands = prism::<f64>(&outline, 1.0, 1.0);
                topo::graft_disjoint_all_keyed(&mut two, &stands).unwrap();
                let what = format!("{what}, the plate {order}, over {over}");
                assert_eq!(touches(two), alone, "{what}");
            }
        }
    }
}

/// A rectangle from `lo` to `hi` with its corners rounded by `r`.
fn rounded(lo: (f64, f64), hi: (f64, f64), r: f64) -> Vec<(f64, f64, f64)> {
    let quarter = core::f64::consts::FRAC_PI_8.tan();
    vec![
        (lo.0 + r, lo.1, 0.0),
        (hi.0 - r, lo.1, quarter),
        (hi.0, lo.1 + r, 0.0),
        (hi.0, hi.1 - r, quarter),
        (hi.0 - r, hi.1, 0.0),
        (lo.0 + r, hi.1, quarter),
        (lo.0, hi.1 - r, 0.0),
        (lo.0, lo.1 + r, quarter),
    ]
}

/// **A cut by two parts at rest builds as the cut by their union does**, in
/// ordinary shapes whose walls lie flush or touch across the seat: like plates
/// with round corners, a rounded plate on a square one, a slot flush in a bar
/// and one across it, a keyhole, and a post tangent inside an edge; with the
/// seat inside the target, outside it, and with one part alone in it.
///
/// *Breaks if* the tool's parts are united on their seat's record alone: walls
/// that lie flush or tangent across the seat meet unread, and the cut refuses.
#[test]
fn a_cut_by_two_parts_at_rest_with_flush_walls_is_the_cut_by_their_union() {
    use BooleanOp::{Subtract, Union};
    let square = vec![
        (0.0, 0.0, 0.0),
        (4.0, 0.0, 0.0),
        (4.0, 3.0, 0.0),
        (0.0, 3.0, 0.0),
    ];
    let plate = rounded((0.0, 0.0), (4.0, 3.0), 0.5);
    let disc = |(x, y), r: f64| vec![(x + r, y, 1.0), (x - r, y, 1.0)];
    let slot = |x0: f64, x1: f64| {
        vec![
            (x0, -0.5, 0.0),
            (x1, -0.5, 1.0),
            (x1, 0.5, 0.0),
            (x0, 0.5, 1.0),
        ]
    };
    let bar = vec![
        (0.0, -0.5, 0.0),
        (3.0, -0.5, 0.0),
        (3.0, 0.5, 0.0),
        (0.0, 0.5, 0.0),
    ];
    let across = vec![
        (0.5, -1.0, 0.0),
        (1.5, -1.0, 0.0),
        (1.5, 1.0, 1.0),
        (0.5, 1.0, 0.0),
    ];
    let pairs = [
        ("like rounded plates", plate.clone(), plate.clone()),
        ("a rounded plate on a square one", square.clone(), plate),
        ("a slot flush in a bar", bar.clone(), slot(0.6, 2.0)),
        ("a slot across a bar", bar, across),
        ("a keyhole", slot(0.0, 2.0), disc((0.0, 0.0), 0.5)),
        (
            "a post tangent inside an edge",
            square,
            disc((3.5, 1.5), 0.5),
        ),
    ];
    let target = |z0, height| {
        let block = [
            (-2.0, -2.0, 0.0),
            (6.0, -2.0, 0.0),
            (6.0, 5.0, 0.0),
            (-2.0, 5.0, 0.0),
        ];
        finished(prism::<f64>(&block, z0, height))
    };
    for (what, under, over) in pairs {
        let parts = || {
            [
                prism::<f64>(&under, 0.0, 1.0),
                prism::<f64>(&over, 1.0, 1.0),
            ]
        };
        let both = assembled(parts());
        assert!(seat_on_record(&both), "{what}: the premise");
        let [a, b] = parts().map(finished);
        let one = built(what, op(Union, &a, &b));
        for (pose, z0, height) in [
            ("the seat inside, through", 0.5, 1.0),
            ("both inside", -0.5, 3.0),
            ("the seat outside", -0.5, 1.0),
            ("the upper alone", 1.25, 0.5),
        ] {
            let what = format!("{what}, {pose}");
            let target = target(z0, height);
            let out = built(&what, op(Subtract, &target, &both));
            let want = built(&what, op(Subtract, &target, &one));
            for (read, got, want) in [
                ("volume", volume(&out), volume(&want)),
                ("area", area(&out), area(&want)),
            ] {
                assert!((got - want).abs() < 1e-9, "{what}: {read} {got} for {want}");
            }
            assert_eq!(out.faces().count(), want.faces().count(), "{what}");
            topo::validate_pseudomanifold(&out, out.records(), tol()).unwrap();
        }
    }
}
