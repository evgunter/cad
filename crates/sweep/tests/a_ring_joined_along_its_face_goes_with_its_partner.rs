//! **A ring whose every corner stands on the run that divides its face goes
//! to one piece of it**, by the middles of its own edges, or where those lie
//! on the run as well, by the segments still to be joined to it: the rings that
//! they connect it to, and where none of those is placed, a point inside each
//! segment (`topo`'s `ChordJoiner::rehome_rings`).
//!
//! Each solid is held to one volume and one count of cells whichever operand
//! is written first and whichever way the lump was united.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_join_builds_one_body_in_every_order::{prism, shape, tol};
use geom_core::Real as _;
use sweep::test_support::finished;
use topo::test_support as fixtures;
use topo::{AtRestBody, BooleanResult, join_segments_in_order};

fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> topo::BooleanBody<f64> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(built)) => built,
        other => panic!("{other:?}"),
    }
}

fn upright(profile: &[(f64, f64)], z: (f64, f64)) -> AtRestBody<f64> {
    let body = fixtures::prism_z::<f64>(profile, z.0, z.1, tol()).body;
    finished("a prism", body, tol())
}

/// `op` of `a` and `b` builds, of `volume` where given.
fn built(
    op: topo::BooleanOp,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    volume: Option<f64>,
) -> topo::BooleanBody<f64> {
    let built = match topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(built)) => built,
        other => panic!("{op:?}: {other:?}"),
    };
    if let Some(volume) = volume {
        let v = fixtures::pinned_volume("the solid", &built.body, tol()).volume;
        assert!((v - volume).abs() < 1e-9, "{op:?}: {v} {volume}");
    }
    built
}

/// The prism on `corners`, each with the bulge of the side after it.
fn arcs(corners: &[((f64, f64), f64)], z: (f64, f64)) -> AtRestBody<f64> {
    let profile = corners.iter();
    let profile = profile
        .map(|&((x, y), bulge)| (geom_core::Point2::new(x, y), bulge))
        .collect();
    let body = sweep::test_support::prism_at(profile, z.0, z.1 - z.0, tol());
    finished("a prism", body, tol())
}

/// The point at `t` of the way round the side from `p` to `q` of this bulge.
fn along((p, q): ((f64, f64), (f64, f64)), bulge: f64, t: f64) -> (f64, f64) {
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let half = 2.0 * bulge.atan();
    if half == 0.0 {
        return (p.0 + t * dx, p.1 + t * dy);
    }
    // The chord to it, of the side's own, turned from it by what is left of
    // the half angle.
    let (far, turn) = ((half * t).sin() / half.sin(), half * (t - 1.0));
    let (s, c) = turn.sin_cos();
    (p.0 + far * (dx * c - dy * s), p.1 + far * (dx * s + dy * c))
}

/// The area that `corners`' sides bound.
fn area(corners: &[((f64, f64), f64)]) -> f64 {
    let next = corners.iter().cycle().skip(1);
    let side = |(&((x0, y0), bulge), &((x1, y1), _)): (&((f64, f64), f64), &((f64, f64), f64))| {
        let turn = 4.0 * bulge.atan();
        let chord = (x1 - x0).hypot(y1 - y0);
        let radius = if turn == 0.0 {
            0.0
        } else {
            chord / 2.0 / (turn / 2.0).sin()
        };
        (x0 * y1 - x1 * y0) / 2.0 + radius * radius * (turn - turn.sin()) / 2.0
    };
    corners.iter().zip(next).map(side).sum()
}

/// [`built`] gives one shape with the join's segments taken in its own order,
/// and from each of them round, both ways: the count of its segments.
fn one_body_in_every_order(
    op: topo::BooleanOp,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    volume: Option<f64>,
) -> usize {
    let first = shape(&built(op, (a, b), volume));
    let sites = fixtures::boolean_segment_sites(op, a, b, tol()).unwrap();
    let n = sites.map_or(0, |(_, sites)| sites.len());
    for turned in 0..n {
        let forward: Vec<usize> = (0..n).map(|i| (i + turned) % n).collect();
        let back = forward.iter().rev().copied().collect();
        for order in [forward, back] {
            join_segments_in_order(Some(order.clone()));
            let got = shape(&built(op, (a, b), None));
            join_segments_in_order(None);
            assert_eq!(got, first, "{op:?} {order:?}");
        }
    }
    n
}

/// The frame and the plug in its hole, united in either order, and the plate
/// they are sunk in, flush with its top: each corner of the plug stands inside
/// a side of the hole.
fn flush() -> ([AtRestBody<f64>; 2], AtRestBody<f64>) {
    let square = |half: f64| [(half, 0.0), (0.0, half), (-half, 0.0), (0.0, -half)];
    let frame = topo::subtract(
        &upright(&square(2.0), (1.0, 2.0)),
        &upright(&square(1.5), (0.0, 3.0)),
        tol(),
    );
    let Ok(BooleanResult::Body(frame)) = frame else {
        panic!("the frame: {frame:?}");
    };
    let c = 0.75;
    let plug = upright(&[(c, c), (-c, c), (-c, -c), (c, -c)], (1.0, 2.0));
    let plate = upright(
        &[(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)],
        (0.5, 2.0),
    );
    let lumps = [
        united(&frame.body, &plug).body,
        united(&plug, &frame.body).body,
    ];
    (lumps, plate)
}

/// Each operation that builds on [`flush`]'s lump and plate, with its volume.
const FLUSH: [(topo::BooleanOp, f64); 2] = [
    (topo::BooleanOp::Union, 54.0),
    (topo::BooleanOp::Intersect, 8.0 - 4.5 + 2.25),
];

/// **A plug with its corners inside the sides of a frame's hole, flush with
/// the top of the plate they are sunk in.** On that plane the plug's outline
/// has every corner on the hole's. Where the hole is joined first the plug is
/// four lone struts, all on the run; where the plug is, it is a finished ring
/// whose every corner is.
///
/// Red where no point of the plug's segments still to be joined is asked, and
/// where the middles of its own edges are not.
#[test]
fn a_plug_in_a_frames_hole_meets_the_plate_they_are_flush_with() {
    let (lumps, plate) = flush();
    for lump in &lumps {
        for pair in [(lump, &plate), (&plate, lump)] {
            for (op, volume) in FLUSH {
                built(op, pair, Some(volume));
            }
        }
    }
}

/// **The same in every turn of the join's list, both ways**: some join the
/// frame's outline while the plug waits on the hole's edge, and go round both.
///
/// Red where a ring that waits is left behind by a run round it.
#[test]
fn a_plug_in_a_frames_hole_meets_the_plate_in_every_order() {
    let (lumps, plate) = flush();
    for lump in &lumps {
        let mut joined = 0;
        for pair in [(lump, &plate), (&plate, lump)] {
            for (op, volume) in FLUSH {
                joined += one_body_in_every_order(op, pair, Some(volume));
            }
        }
        // One of each operation's two ways round keeps an operand whole and
        // joins nothing. The other joins the outlines of the frame, its hole
        // and the plug.
        assert_eq!(joined, 2 * 12);
    }
}

/// **A plug of arcs in a frame's hole, and the plate they are sunk in**, its top
/// flush with theirs or through the middle of them, in every turn of the join's
/// list, both ways. Every segment of the plug's outline is an arc, and every
/// site of it is on the hole's: on the flush plane each segment is an edge of
/// the plug, and through the middle a section of its wall.
///
/// The last plug has two corners on one side of the hole, an arc that bends into
/// it, and between them a side that bends further in: the middle of the chord
/// between those two is outside the hole, and the arc's inside.
///
/// Red where no point of an arc is asked, and where one of its chord is.
#[test]
fn a_plug_of_arcs_in_a_frames_hole_meets_the_plate_in_every_order() {
    let corners = [(1.5, 0.0), (0.0, 1.5), (-1.5, 0.0), (0.0, -1.5)];
    let straight = [0.0; 4];
    let bent = [-0.15, 0.0, 0.0, 0.0];
    // The hole's sides, and the plug's corners, each by the side of the hole
    // that it stands on and how far along, with the bulge after it.
    let four = |b: [f64; 4]| [0, 1, 2, 3].map(|i| (i, 0.5, b[i])).to_vec();
    let cases = [
        (straight, four([0.1; 4])),
        (straight, four([-0.1; 4])),
        (straight, four([0.1, -0.1, 0.05, -0.2])),
        (bent, vec![(0, 0.2, -0.3), (0, 0.8, 0.0), (2, 0.5, 0.0)]),
        (bent, vec![(0, 0.2, -0.3), (0, 0.8, 0.1), (2, 0.5, 0.1)]),
    ];
    let outer = [(2.0, 0.0), (0.0, 2.0), (-2.0, 0.0), (0.0, -2.0)];
    for (bulges, plug) in cases {
        let hole: Vec<_> = corners.into_iter().zip(bulges).collect();
        let plug: Vec<_> = (plug.iter())
            .map(|&(i, t, bulge)| {
                let side = (corners[i], corners[(i + 1) % 4]);
                (along(side, bulges[i], t), bulge)
            })
            .collect();
        let section = 8.0 - area(&hole) + area(&plug);
        let frame = topo::subtract(
            &upright(&outer, (1.0, 2.0)),
            &arcs(&hole, (0.0, 3.0)),
            tol(),
        );
        let Ok(BooleanResult::Body(frame)) = frame else {
            panic!("the frame: {frame:?}");
        };
        let lump = united(&frame.body, &arcs(&plug, (1.0, 2.0))).body;
        for top in [2.0, 1.5] {
            let square = [(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)];
            let plate = upright(&square, (0.5, top));
            for (op, volume) in [
                (
                    topo::BooleanOp::Union,
                    36.0 * (top - 0.5) + section * (2.0 - top),
                ),
                (topo::BooleanOp::Intersect, section * (top - 1.0)),
            ] {
                let joined = one_body_in_every_order(op, (&lump, &plate), Some(volume));
                // Flush, the lump meets the plate whole and nothing is joined.
                let whole = top == 2.0 && op == topo::BooleanOp::Intersect;
                assert_eq!(joined == 0, whole, "{plug:?} top {top} {op:?}");
            }
        }
    }
}

/// **The same at an enclosure**, of a plug whose every side is an arc: a point
/// of one is read over a box as at a point, in the list's own order and in that turned
/// back.
///
/// Red where no point of an arc is asked.
#[test]
fn a_plug_of_arcs_meets_the_plate_at_an_interval() {
    use geom_core::Interval;
    let c = |x: f64| Interval::from_f64(x);
    let prism = |corners: &[(f64, f64)], bulge: f64, z: (f64, f64)| {
        let profile = corners.iter();
        let profile = profile
            .map(|&(x, y)| (geom_core::Point2::new(c(x), c(y)), c(bulge)))
            .collect();
        let body = sweep::test_support::prism_at(profile, c(z.0), c(z.1 - z.0), tol());
        finished("a prism", body, tol())
    };
    let square = |half: f64| [(half, 0.0), (0.0, half), (-half, 0.0), (0.0, -half)];
    let body = |got: Result<BooleanResult<Interval>, topo::BooleanError>| match got {
        Ok(BooleanResult::Body(built)) => built.body,
        other => panic!("{other:?}"),
    };
    let frame = body(topo::subtract(
        &prism(&square(2.0), 0.0, (1.0, 2.0)),
        &prism(&square(1.5), 0.0, (0.0, 3.0)),
        tol(),
    ));
    let m = 0.75;
    let plug = prism(&[(m, m), (-m, m), (-m, -m), (m, -m)], 0.1, (1.0, 2.0));
    let lump = body(topo::union(&frame, &plug, tol()));
    for (top, n) in [(2.0, 12), (1.5, 16)] {
        let around = [(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)];
        let plate = prism(&around, 0.0, (0.5, top));
        for order in [(0..n).collect::<Vec<_>>(), (0..n).rev().collect()] {
            join_segments_in_order(Some(order));
            let got = topo::union(&lump, &plate, tol());
            join_segments_in_order(None);
            body(got);
        }
    }
}

/// **A round plug that touches all four sides of a square hole, and the plate
/// they are flush with**, the plug as high as the frame, or standing out of the
/// plate's top. Every end of its four arcs is a touch, so every site of its
/// outline is on the hole's. Each arc is an edge of the plug where it is as high,
/// and a section of its wall where it stands out.
///
/// Red where no point of an arc is asked, on an edge or on a section.
#[test]
fn a_round_plug_that_touches_a_square_hole_meets_the_plate_in_every_order() {
    let square = |half: f64| [(-half, -half), (half, -half), (half, half), (-half, half)];
    let (hole, reach) = (1.2, 2.5);
    let disc = core::f64::consts::PI * hole * hole;
    let frame = topo::subtract(
        &upright(&square(reach), (1.0, 2.0)),
        &upright(&square(hole), (0.5, 2.5)),
        tol(),
    );
    let Ok(BooleanResult::Body(frame)) = frame else {
        panic!("the frame: {frame:?}");
    };
    let plate = upright(&square(3.0), (0.0, 2.0));
    for n in [4] {
        for high in [2.0, 2.5] {
            let centre = geom_core::Point2::new(0.0, 0.0);
            let rod =
                sweep::test_support::cylinder_of_arcs_at(n, hole, centre, 1.0, high - 1.0, tol());
            let lump = united(&frame.body, &finished("a rod", rod, tol())).body;
            for (op, pair, volume) in [
                (
                    topo::BooleanOp::Union,
                    (&lump, &plate),
                    72.0 + disc * (high - 2.0),
                ),
                (
                    topo::BooleanOp::Intersect,
                    (&plate, &lump),
                    4.0 * (reach * reach - hole * hole) + disc,
                ),
            ] {
                assert_ne!(one_body_in_every_order(op, pair, Some(volume)), 0);
            }
        }
    }
}

/// **Six wedges along one line, united with the slab they stand on.** A ring
/// of the slab's top is joined to a second strut along the line and has every
/// vertex and every middle on the run. The segments still to be joined to it
/// say its side (chain 1860 of
/// `work/boxfinish/a-ring-on-a-run-has-no-side-under-some-orders-of-a-joins-segments.md`).
///
/// Red where such a ring refuses, or goes to a piece by the order it is
/// asked in.
#[test]
fn a_ring_along_a_run_goes_with_the_segments_still_to_be_joined_to_it() {
    let wedges = [
        ((45.0, 0.6941), (135.0, 0.3152), (0.625, 1.5), 0),
        ((180.0, 0.5081), (225.0, 0.6742), (0.625, 1.875), 2),
        ((45.0, 0.3973), (90.0, 0.6917), (0.625, 0.75), 1),
        ((0.0, 0.7167), (90.0, 0.7161), (1.0, 1.5), 1),
        ((0.0, 0.5231), (45.0, 0.4142), (1.375, 2.125), 1),
        ((315.0, 0.6005), (0.0, 0.7170), (1.625, 2.125), 1),
    ];
    let lump = wedges
        .iter()
        .map(|&(a, b, x, from)| {
            let at = |(angle, far): (f64, f64)| {
                let angle = angle.to_radians();
                (2.0 + far * angle.cos(), 1.0 + far * angle.sin())
            };
            let mut profile = [(2.0, 1.0), at(a), at(b)];
            profile.rotate_left(from);
            prism(&profile, x)
        })
        .reduce(|lump, wedge| united(&lump, &wedge).body)
        .unwrap();
    let slab = prism(
        &[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)],
        (-1.0, 5.0),
    );
    assert_eq!(
        one_body_in_every_order(topo::BooleanOp::Union, (&lump, &slab), None),
        15
    );
}

/// **A strut goes with its partner though a later run passes through the
/// partner.** A plug in a five-sided frame's hole, its corners on the hole's
/// sides and one side an arc, under a plate's top. In this order of the
/// union's segments a run goes through two of the plug's corners and leaves a
/// third off it, and the next run goes through that one: the first two are
/// placed by it while it still says its side.
///
/// Red where a segment whose two ends an earlier run left in two faces is not
/// asked, and where a strut is left behind to wait for its own join.
#[test]
fn a_strut_goes_with_its_partner_before_a_run_passes_through_the_partner() {
    let around = |radius: f64, from: f64| -> [(f64, f64); 5] {
        core::array::from_fn(|i| {
            let (s, c) = (from + core::f64::consts::TAU * i as f64 / 5.0).sin_cos();
            (radius * c, radius * s)
        })
    };
    let arcs = |at: [(f64, f64); 5], bulges: [f64; 5], z: (f64, f64)| {
        arcs(&at.into_iter().zip(bulges).collect::<Vec<_>>(), z)
    };
    let turn = 0.3;
    let corners = around(1.5, turn);
    let bulge = -0.06;
    let hole = arcs(corners, [0.0, 0.0, bulge, 0.0, 0.0], (0.0, 3.0));
    let frame = arcs(
        around(2.4, turn + 0.1),
        [0.1, 0.0, 0.0, 0.0, 0.0],
        (1.0, 2.0),
    );
    let frame = match topo::subtract(&frame, &hole, tol()) {
        Ok(BooleanResult::Body(frame)) => frame.body,
        other => panic!("{other:?}"),
    };
    // On each side of the hole, from the third: its middle, on the arc where it
    // is one, but on the last a little past it.
    let on = |i: usize, t: f64, bulge: f64| {
        let ((x0, y0), (x1, y1)) = (corners[i], corners[(i + 1) % 5]);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let out = bulge / 2.0;
        (x0 + t * dx + out * dy, y0 + t * dy - out * dx)
    };
    let plug = [
        on(2, 0.5, bulge),
        on(3, 0.5, 0.0),
        on(4, 0.62, 0.0),
        on(0, 0.5, 0.0),
        on(1, 0.5, 0.0),
    ];
    let plug = arcs(plug, [0.0, 0.0, 0.0, 0.0, 0.1], (1.0, 2.0));
    let lump = united(&frame, &plug).body;
    let (s, c) = turn.sin_cos();
    let sides = [(-3.0, -3.0), (1.2, -3.0), (1.2, 3.0), (-3.0, 3.0)];
    let plate = upright(
        &sides.map(|(x, y)| (x * c - y * s, x * s + y * c)),
        (0.5, 2.0),
    );
    let op = topo::BooleanOp::Union;
    let sites = fixtures::boolean_segment_sites(op, &lump, &plate, tol()).unwrap();
    let order = [
        16, 6, 7, 18, 9, 5, 19, 11, 10, 0, 14, 17, 12, 8, 13, 20, 15, 3, 2, 1, 4,
    ];
    assert_eq!(sites.map(|(_, sites)| sites.len()), Some(order.len()));
    let first = shape(&built(op, (&lump, &plate), None));
    join_segments_in_order(Some(order.to_vec()));
    let got = shape(&built(op, (&lump, &plate), None));
    join_segments_in_order(None);
    assert_eq!(got, first);
}
