//! **A wall of a full turn is drilled alike wherever its seam stands.** A
//! pipe, a cup, a cone's pipe and a rod, each one full revolve, less a tool
//! that goes through both sides. Where the seam runs through an opening the
//! cut walls off the whole rest of the wall as the new piece, and the piece
//! left is half the opening, whose whole boundary lies on the new one's: so
//! the wall's other opening has to be placed by the new piece's own boundary.
//!
//! `y` is the axis, and the seam stands at azimuth 0. The tool is turned
//! about the axis instead, so an azimuth is the angle from the opening's
//! middle to the seam.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{at_rest, extruded, revolved_about_y, sketch_from_axes};
use topo::{AtRestBody, BooleanOp, BooleanResult};

type Solid = AtRestBody<f64>;

fn tol() -> Tol {
    Tol::witness()
}

/// The full revolve of the polygon `at` of `(radius, height)`.
fn turned(at: &[(f64, f64)]) -> Solid {
    let outline = at.iter().map(|&(r, y)| (Point2::new(r, y), 0.0)).collect();
    at_rest(&revolved_about_y(outline, Revolution::Full, tol()), tol())
}

fn pipe(bore: f64) -> Solid {
    turned(&[(bore, 0.0), (1.0, 0.0), (1.0, 2.0), (bore, 2.0)])
}

fn cup() -> Solid {
    turned(&[
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 2.0),
        (0.55, 2.0),
        (0.55, 0.3),
        (0.0, 0.3),
    ])
}

fn cone_pipe() -> Solid {
    turned(&[(0.75, 0.0), (1.2, 0.0), (0.9, 2.0), (0.45, 2.0)])
}

fn ball() -> Solid {
    let half = vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)];
    at_rest(&revolved_about_y(half, Revolution::Full, tol()), tol())
}

fn rod() -> Solid {
    turned(&[(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.0, 2.0)])
}

/// The prism of `outline` (across, up; with its bulges) through the axis at
/// azimuth `degrees`, from 2 before it to 2 past it.
fn through(degrees: f64, outline: &[([f64; 2], f64)]) -> Solid {
    let (s, c) = degrees.to_radians().sin_cos();
    let along = Vec3::new(c, 0.0, -s);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let across = up.cross(along);
    let sketch = sketch_from_axes(Point3::origin() - along * 2.0, across, up, tol());
    let outline = outline
        .iter()
        .map(|&([x, y], bulge)| (Point2::new(x, y), bulge))
        .collect();
    at_rest(
        &extruded(sketch, vec![bulge_loop(outline)], 4.0, tol()),
        tol(),
    )
}

/// A slot across `x` and up `y`.
fn slot(degrees: f64, x: [f64; 2], y: [f64; 2]) -> Solid {
    let corners = [[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]];
    through(degrees, &corners.map(|p| (p, 0.0)))
}

/// A round pin at mid height. Its two arcs meet level with its middle, so
/// a wall's seam through the middle runs between them.
fn pin(degrees: f64, radius: f64) -> Solid {
    through(degrees, &[([-radius, 1.0], 1.0), ([radius, 1.0], 1.0)])
}

/// The volume of `a op b`, a sound body.
fn volume(what: &str, op: BooleanOp, a: &Solid, b: &Solid) -> f64 {
    measured(what, op, a, b).volume
}

/// [`volume`] with the bound it was measured to.
fn measured(what: &str, op: BooleanOp, a: &Solid, b: &Solid) -> topo::MassProperties<f64> {
    let made = topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol());
    let out = match made {
        Ok(BooleanResult::Body(out)) => out,
        Ok(BooleanResult::Empty) => panic!("{what}: empty"),
        Err(refused) => panic!("{what}: {refused}"),
    };
    let found = topo::validate_geometric(&out.body, tol());
    assert!(found.is_ok(), "{what}: {found:?}");
    let found = topo::validate_pseudomanifold(&out.body, out.contacts(), tol());
    assert!(found.is_ok(), "{what}: {found:?}");
    topo::test_support::pinned_volume(what, &out.body, tol())
}

/// `wall` less `tool` has one volume with the seam in either opening and
/// clear of both.
fn alike(what: &str, wall: &Solid, tool: impl Fn(f64) -> Solid, seams: &[f64]) {
    let clear = volume(what, BooleanOp::Subtract, wall, &tool(90.0));
    for &seam in seams {
        let what = format!("{what}, the seam {seam} degrees off");
        let got = volume(&what, BooleanOp::Subtract, wall, &tool(seam));
        assert!((got - clear).abs() < 1e-6, "{what}: {got} against {clear}");
    }
}

/// The slot of the tracker's row, off the middle and off mid height.
fn row_slot(degrees: f64) -> Solid {
    slot(degrees, [-0.2, 0.15], [0.7, 1.3])
}

const IN_AN_OPENING: [f64; 5] = [0.0, 1.0, 4.0, -3.0, 180.0];

/// *Breaks if* a wall's other opening is placed by a point outside the new
/// piece: none is.
#[test]
fn a_pipe_is_slotted_alike_wherever_its_seam_stands() {
    alike("a pipe", &pipe(0.55), row_slot, &IN_AN_OPENING);
}

#[test]
fn a_thick_and_a_thin_pipe_are_slotted_alike() {
    for bore in [0.05, 0.3, 0.95] {
        alike(&format!("bore {bore}"), &pipe(bore), row_slot, &[0.0, 4.0]);
    }
}

#[test]
fn a_cup_is_slotted_alike_wherever_its_seam_stands() {
    alike("a cup", &cup(), row_slot, &[0.0, 4.0, 180.0]);
}

#[test]
fn a_rod_is_slotted_alike_wherever_its_seam_stands() {
    alike("a rod", &rod(), row_slot, &IN_AN_OPENING);
}

/// Round pins, whose arcs on the wall are splines.
#[test]
fn a_pipe_is_cross_drilled_alike_wherever_its_seam_stands() {
    alike("a pin", &pipe(0.55), |at| pin(at, 0.2), &[0.0, 180.0]);
}

#[test]
fn a_cup_a_cone_and_a_rod_are_cross_drilled_alike() {
    for (what, wall) in [("a cup", cup()), ("a cone", cone_pipe()), ("a rod", rod())] {
        alike(what, &wall, |at| pin(at, 0.2), &[4.0]);
    }
}

/// The union, in both orders, and the intersection add up with the cut.
#[test]
fn a_beam_through_a_pipe_unites_and_meets_it_wherever_its_seam_stands() {
    let wall = pipe(0.55);
    for seam in [0.0, 4.0, 180.0] {
        let beam = row_slot(seam);
        let ask = |op, a, b| volume(&format!("{op:?} at {seam}"), op, a, b);
        let own = |b| topo::test_support::pinned_volume("an operand", b, tol()).volume;
        let shared = ask(BooleanOp::Intersect, &wall, &beam);
        let united = ask(BooleanOp::Union, &wall, &beam);
        let turned = ask(BooleanOp::Union, &beam, &wall);
        assert!((united - turned).abs() < 1e-6, "{united} against {turned}");
        let sum = own(&wall) + own(&beam) - shared;
        assert!((united - sum).abs() < 1e-6, "{united} against {sum}");
    }
}

/// The sector from azimuth `from` to `to`, in degrees, over the heights `y`
/// and the radii `r`: a wedge from the axis where `r[0]` is zero.
fn sector([from, to]: [f64; 2], y: [f64; 2], r: [f64; 2]) -> Solid {
    let floor = Point3::new(0.0, y[0], 0.0);
    let sketch = sketch_from_axes(floor, Vec3::unit_x(), -Vec3::unit_z(), tol());
    let at = |r: f64, degrees: f64| {
        let (s, c) = degrees.to_radians().sin_cos();
        (Point2::new(r * c, r * s), 0.0)
    };
    let outline = if r[0] > 0.0 {
        vec![at(r[0], from), at(r[1], from), at(r[1], to), at(r[0], to)]
    } else {
        vec![at(0.0, 0.0), at(r[1], from), at(r[1], to)]
    };
    let made = extruded(sketch, vec![bulge_loop(outline)], y[1] - y[0], tol());
    at_rest(&made, tol())
}

fn less(what: &str, a: &Solid, b: &Solid) -> Solid {
    match topo::subtract(a, b, tol()) {
        Ok(BooleanResult::Body(out)) => out.body,
        Ok(BooleanResult::Empty) => panic!("{what}: empty"),
        Err(refused) => panic!("{what}: {refused}"),
    }
}

/// `wall` with a hole through it at azimuths 127 to 147 over `hole`, less a
/// wedge from azimuth 0 to 20 over `cut`, all turned on by `turn` degrees
/// against the seam.
fn holed_then_cut(wall: &Solid, hole: [f64; 2], cut: [f64; 2], turn: f64) -> f64 {
    let what = format!("turned {turn:e}");
    let hole = sector([127.0 + turn, 147.0 + turn], hole, [0.3, 1.5]);
    let holed = less(&what, wall, &hole);
    let wedge = sector([turn, 20.0 + turn], cut, [0.0, 3.0]);
    volume(&what, BooleanOp::Subtract, &holed, &wedge)
}

/// **A tool's side on a wall's seam, or a hair from it, cuts as it does
/// clear of it**: the side's copy of the seam walls off a piece of no width,
/// which holds none of the wall's holes. A ball's whole face runs back along its
/// seam as well, and is told from the piece by the rest of the seam. *Breaks
/// if* such a piece is asked by a path to its own edges: each lies on the
/// other.
#[test]
fn a_tools_side_on_the_seam_cuts_as_clear_of_it() {
    let ball = ball();
    let (mid, top) = ([0.6, 1.1], [1.0, 3.0]);
    let slit = [1.3, 1.35];
    for (what, wall, hole, cut) in [
        ("a pipe, through the middle", pipe(0.55), slit, mid),
        ("a pipe, open at the top", pipe(0.55), slit, top),
        ("a cup, through the middle", cup(), slit, mid),
        ("a rod, through the middle", rod(), slit, mid),
        ("a ball", ball.clone(), [-0.1, 0.1], [-0.3, 0.3]),
        ("a ball, low", ball.clone(), [0.5, 0.55], [-0.3, -0.15]),
        ("a ball, high", ball, [-0.55, -0.5], [0.2, 0.35]),
    ] {
        let clear = holed_then_cut(&wall, hole, cut, 60.0);
        // Half of a billionth of the radius, as an angle.
        let hair = 5e-10_f64.to_degrees();
        for turn in [0.0, hair, -hair, -20.0] {
            let got = holed_then_cut(&wall, hole, cut, turn);
            assert!(
                (got - clear).abs() < 1e-6,
                "{what}, turned {turn:e}: {got} against {clear}"
            );
        }
    }
}

/// The volumes of the halves of a pipe, drilled at azimuths 40 to 50, 127 to
/// 147 and 175 to 185, on either side of the plane through its axis at
/// azimuth 0, all turned on by `turn` degrees against the seam.
fn drilled_then_split(turn: f64) -> [f64; 2] {
    let what = format!("a split turned {turn:e}");
    let reach = [0.3, 1.5];
    let holes = [
        sector([40.0 + turn, 50.0 + turn], [1.6, 1.7], reach),
        sector([127.0 + turn, 147.0 + turn], [1.3, 1.35], reach),
        sector([175.0 + turn, 185.0 + turn], [0.4, 0.5], reach),
    ];
    let wall = holes.iter().fold(pipe(0.55), |w, h| less(&what, &w, h));
    halves(&what, &wall, turn)
}

/// A wedge from the axis out past the ball and both its poles, from azimuth
/// `from` through `width` degrees, however wide.
fn past_both_poles(from: f64, width: f64) -> Solid {
    wedge_past_the_ball((0.0, 0.0), from, width)
}

/// [`past_both_poles`] with its edge moved off the axis, to `(radius,
/// azimuth)`.
fn wedge_past_the_ball((radius, azimuth): (f64, f64), from: f64, width: f64) -> Solid {
    let sketch = sketch_from_axes(
        Point3::new(0.0, -2.0, 0.0),
        Vec3::unit_x(),
        -Vec3::unit_z(),
        tol(),
    );
    let (s, c) = azimuth.to_radians().sin_cos();
    let (x, y) = (radius * c, radius * s);
    let steps = (width / 50.0).ceil();
    let rim = (0..=steps as u32).map(|k| {
        let (s, c) = (from + width * f64::from(k) / steps).to_radians().sin_cos();
        (Point2::new(x + 3.0 * c, y + 3.0 * s), 0.0)
    });
    let outline = core::iter::once((Point2::new(x, y), 0.0)).chain(rim);
    let made = extruded(sketch, vec![bulge_loop(outline.collect())], 4.0, tol());
    at_rest(&made, tol())
}

/// A ball with holes at azimuths 127 to 147, 40 to 50 and 200 to 210, off
/// `from`.
fn ball_with_holes(from: f64) -> Solid {
    let at = |a: f64, b: f64, y| sector([a + from, b + from], y, [0.3, 1.5]);
    let holes = [
        at(127.0, 147.0, [-0.1, 0.1]),
        at(40.0, 50.0, [0.3, 0.4]),
        at(200.0, 210.0, [-0.5, -0.4]),
    ];
    holes.iter().fold(ball(), |b, h| less("a ball", &b, h))
}

/// **A wedge from pole to pole of a drilled ball cuts alike wherever the
/// ball's seam stands**: in what it takes, in what it leaves, or along one of
/// its sides. The holes lie on either side of the wedge, and some in it.
/// *Breaks if* the ball's holes are not placed by the wedge's second side
/// where the first runs the whole seam: it leaves two pieces that nothing
/// tells apart.
#[test]
fn a_wedge_over_both_poles_of_a_ball_cuts_alike() {
    for width in [20.0, 90.0, 200.0] {
        for op in [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union] {
            let cut = |turn: f64| {
                let what = format!("{op:?}, {width} wide, turned {turn}");
                volume(
                    &what,
                    op,
                    &ball_with_holes(turn),
                    &past_both_poles(turn, width),
                )
            };
            let clear = cut(23.0);
            for turn in [0.0, -width, -0.5 * width] {
                let got = cut(turn);
                let what = format!("{op:?}, {width} wide, turned {turn}");
                assert!((got - clear).abs() < 1e-6, "{what}: {got} against {clear}");
            }
        }
    }
}

/// **A tool of two wedges cuts alike**: one from pole to pole with a side
/// along the ball's seam, and one across the ball beside the axis, whose
/// chords divide the same piece.
#[test]
fn two_wedges_in_one_tool_cut_a_ball_alike() {
    for op in [BooleanOp::Subtract, BooleanOp::Intersect] {
        let cut = |turn: f64| {
            let what = format!("{op:?}, turned {turn}");
            let beside = wedge_past_the_ball((0.3, turn + 180.0), turn + 160.0, 40.0);
            let both = topo::union(&past_both_poles(turn, 20.0), &beside, tol());
            let Ok(BooleanResult::Body(both)) = both else {
                panic!("{what}: two wedges apart are one body");
            };
            volume(&what, op, &ball_with_holes(turn), &both.body)
        };
        let clear = cut(23.0);
        for turn in [0.0, -20.0] {
            let got = cut(turn);
            assert!((got - clear).abs() < 1e-6, "turned {turn}: {got}");
        }
    }
}

/// **A wedge whose sides are flush with holes of a ball cuts alike**, in each
/// order and wherever the seam stands. The wedge's chords meet the holes, so
/// the ball's face may be divided by a loop that leaves the whole seam to the
/// piece that is left. *Breaks if* a face bounded by one edge up and back is
/// read as a piece of no width: it is the whole ball.
#[test]
fn a_wedge_flush_with_a_balls_holes_cuts_alike() {
    let ops = |turn: f64| {
        let holes = [
            sector([40.0 + turn, 48.0 + turn], [0.31, 0.44], [0.3, 1.6]),
            sector([turn, 7.0 + turn], [-0.4, -0.32], [0.3, 1.6]),
        ];
        let drilled = holes.iter().fold(ball(), |b, h| less("a ball", &b, h));
        let wedge = past_both_poles(turn, 40.0);
        let of = |what: &str, op, a: &Solid, b: &Solid| {
            volume(&format!("{what}, turned {turn}"), op, a, b)
        };
        [
            of("ball less wedge", BooleanOp::Subtract, &drilled, &wedge),
            of("wedge less ball", BooleanOp::Subtract, &wedge, &drilled),
            of("ball and wedge", BooleanOp::Intersect, &drilled, &wedge),
            of("wedge and ball", BooleanOp::Intersect, &wedge, &drilled),
            of("ball with wedge", BooleanOp::Union, &drilled, &wedge),
            of("wedge with ball", BooleanOp::Union, &wedge, &drilled),
        ]
    };
    let clear = ops(23.0);
    assert!((clear[4] - clear[5]).abs() < 1e-6, "the union's two orders");
    for turn in [0.0, -40.0] {
        for (k, (got, clear)) in ops(turn).into_iter().zip(clear).enumerate() {
            assert!((got - clear).abs() < 1e-6, "op {k}, turned {turn}: {got}");
        }
    }
}

/// **A ball with a hole flush with one wedge of a tool of two is cut**: the
/// hole's chord is minted while the other wedge's section still stands open on
/// the same face, held by a null edge. That wedge stands near the axis, or
/// cuts the ball's far side from the hole. The parts add up to the ball and the
/// tool. *Breaks if* that null edge is asked for its curve where the face's
/// extent is read at a pole: it has none, and the operation panics.
#[test]
fn a_hole_flush_with_one_of_two_wedges_is_cut() {
    let near = (0.3, 200.0);
    let far = (0.85, 217.0);
    for (turn, (radius, azimuth)) in [(23.0, near), (0.0, near), (-40.0, near), (23.0, far)] {
        let hole = sector([34.0 + turn, 40.0 + turn], [0.07, 0.19], [0.3, 1.6]);
        let drilled = less("a ball", &ball(), &hole);
        let edge = (radius, turn + azimuth);
        let beside = wedge_past_the_ball(edge, turn + azimuth - 10.0, 20.0);
        let both = topo::union(&past_both_poles(turn, 40.0), &beside, tol());
        let Ok(BooleanResult::Body(tool)) = both else {
            panic!("two wedges apart are one body");
        };
        let tool = tool.body;
        let own = |what, solid| topo::test_support::pinned_volume(what, solid, tol()).volume;
        let (a, t) = (own("the ball", &drilled), own("the tool", &tool));
        let of = |what: &str, op, x: &Solid, y: &Solid| {
            volume(&format!("{what}, turned {turn}"), op, x, y)
        };
        for (x, y) in [(&drilled, &tool), (&tool, &drilled)] {
            let common = of("the common part", BooleanOp::Intersect, x, y);
            let united = of("the union", BooleanOp::Union, x, y);
            assert!((united + common - a - t).abs() < 1e-6, "turned {turn}");
            let first = of("the first alone", BooleanOp::Subtract, x, y);
            let second = own("the second", y);
            assert!((first + second - united).abs() < 1e-6, "turned {turn}");
        }
    }
}

/// A bracket's slot in the ball round azimuth `from`, open towards rising
/// azimuth where `rising`: an upright and two arms.
fn bracket(from: f64, rising: bool) -> [Solid; 3] {
    let at = |[a, b]: [f64; 2]| {
        let [a, b] = if rising { [a, b] } else { [-b, -a] };
        [from + a, from + b]
    };
    let reach = [0.5, 1.6];
    let arm = |y| sector(at([-28.0, 20.0]), y, reach);
    [
        sector(at([-28.0, -22.0]), [-0.45, 0.45], reach),
        arm([0.4, 0.45]),
        arm([-0.45, -0.4]),
    ]
}

/// **A flat milled on a ball leaves its holes where they are**: its circle
/// crosses no edge, so the ball is cut along the meridian through the circle's
/// middle first, and closed again after. Turned so that the seam runs through
/// the circle, no such cut is made, and each op has the volume it has there.
/// The hole stands beside the cut, or inside the circle, or runs round the
/// circle and is met by the cut twice, or one hole stands inside the circle and
/// one elsewhere, where a hole left on the wrong piece is lost from the result
/// with no refusal. *Breaks if* a hole in the new piece is
/// left on the old one, if the piece that the cut closes off within the hole is
/// not the new one, or if closing the cut leaves behind the hole of the piece it
/// takes away (`boolean::slit::close_cuts`).
#[test]
fn a_flat_on_a_ball_leaves_its_holes_alone() {
    let reach = [0.5, 1.6];
    let one = |a: f64, b: f64, y| move |from: f64| vec![sector([from + a, from + b], y, reach)];
    let round = |rising| move |from| bracket(from, rising).to_vec();
    type Holes = Box<dyn Fn(f64) -> Vec<Solid>>;
    let two = |a: [f64; 2]| {
        move |from: f64| {
            let inside = sector([from + 3.0, from + 8.0], [-0.05, 0.05], reach);
            vec![
                inside,
                sector([from + a[0], from + a[1]], [0.1, 0.2], reach),
            ]
        }
    };
    let cases: [(&str, Holes); 8] = [
        ("one past the cut", Box::new(one(100.0, 110.0, [0.1, 0.2]))),
        ("one before it", Box::new(one(-110.0, -100.0, [0.1, 0.2]))),
        (
            "one inside the circle",
            Box::new(one(3.0, 9.0, [-0.05, 0.05])),
        ),
        (
            "one inside it, before",
            Box::new(one(-9.0, -3.0, [-0.05, 0.05])),
        ),
        (
            "one inside, one past the cut",
            Box::new(two([100.0, 110.0])),
        ),
        (
            "one inside, one before the cut",
            Box::new(two([-110.0, -100.0])),
        ),
        ("one round it, open past", Box::new(round(true))),
        ("one round it, open before", Box::new(round(false))),
    ];
    for (what, holes) in cases {
        let ops = |from: f64| {
            let drilled = holes(from)
                .iter()
                .fold(ball(), |b, h| less("a ball", &b, h));
            let flat = sector([from - 30.0, from + 30.0], [-0.5, 0.5], [1.1, 2.0]);
            let of = |op, a: &Solid, b: &Solid| {
                volume(&format!("{what}, {op:?}, turned {from}"), op, a, b)
            };
            [
                of(BooleanOp::Subtract, &drilled, &flat),
                of(BooleanOp::Subtract, &flat, &drilled),
                of(BooleanOp::Intersect, &drilled, &flat),
                of(BooleanOp::Union, &drilled, &flat),
            ]
        };
        let through_the_seam = ops(5.0);
        for from in [60.0, 180.0] {
            for (k, (got, seam)) in ops(from).into_iter().zip(through_the_seam).enumerate() {
                assert!(
                    (got - seam).abs() < 1e-6,
                    "{what}, op {k}, turned {from}: {got} against {seam}"
                );
            }
        }
    }
}

/// **A wedge whose far face cuts the ball too leaves its hole where it is**:
/// the far face's circle crosses no edge, so the ball is cut through its middle
/// first, and the wedge's sides then divide the pieces of that cut. The hole
/// stands on either side of the cut, and the seam in the wedge or out of it.
/// Where the result keeps the ball's face inside the wedge, that face is bounded
/// by the wedge's sides, which meet at the ball's poles, and by the far face's
/// circle, and the sides keep the outline. *Breaks if* the hole is left on the
/// piece the cut took it from, or if the closing asks only for a pole beyond one
/// of the two.
#[test]
fn a_wedge_with_a_far_face_leaves_a_balls_hole_alone() {
    for hole in [[-100.0, -90.0], [170.0, 180.0]] {
        let ops = |from: f64| {
            let [a, b] = hole.map(|at| from + at);
            let drilled = less("a ball", &ball(), &sector([a, b], [0.1, 0.2], [0.5, 1.6]));
            let wedge = sector([from, from + 150.0], [-2.0, 2.0], [0.0, 3.0]);
            [
                (BooleanOp::Subtract, &drilled, &wedge),
                (BooleanOp::Subtract, &wedge, &drilled),
                (BooleanOp::Intersect, &drilled, &wedge),
                (BooleanOp::Union, &drilled, &wedge),
            ]
            .map(|(op, a, b)| {
                let what = format!("a hole at {hole:?}, {op:?}, turned {from}");
                volume(&what, op, a, b)
            })
        };
        let clear = ops(290.0);
        for from in [23.0, 60.0] {
            for (got, clear) in ops(from).into_iter().zip(clear) {
                assert!((got - clear).abs() < 1e-6, "{hole:?}, {from}: {got}");
            }
        }
    }
}

/// A round bore along azimuth `degrees` at height `y`, over the distances `r`
/// from the axis, `ends` its radius at each.
fn bore(degrees: f64, y: f64, r: [f64; 2], ends: [f64; 2]) -> Solid {
    let (s, c) = degrees.to_radians().sin_cos();
    let along = Vec3::new(c, 0.0, -s);
    let length = r[1] - r[0];
    let round = turned(&[(0.0, 0.0), (ends[0], 0.0), (ends[1], length), (0.0, length)]);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let foot = Point3::origin() + along * r[0] + up * y;
    // The revolve's axis, `y`, goes along the bore.
    let stands = sketch_from_axes(foot, up.cross(along), along, tol());
    let motion = topo::Isometry::Proper(stands.frame());
    topo::FinishedBody::moved_by(&round, &motion, tol()).expect("a bore moves")
}

/// The ball less round `holes` (azimuth, height, distances from the axis and
/// radii at those), against a flat 60 degrees round from its seam: each of
/// `ops` has the volume that the operands' own and the common part's give, each
/// within the bounds it was measured to. Returns the common part's.
fn flat_past_round_holes(
    what: &str,
    holes: &[(f64, f64, [f64; 2], [f64; 2])],
    ops: &[BooleanOp],
) -> f64 {
    let from = 60.0;
    let drilled = holes.iter().fold(ball(), |b, &(at, y, r, ends)| {
        less(what, &b, &bore(from + at, y, r, ends))
    });
    let flat = sector([from - 30.0, from + 30.0], [-0.5, 0.5], [1.1, 2.0]);
    let own = |solid| topo::test_support::pinned_volume(what, solid, tol());
    let (a, t) = (own(&drilled), own(&flat));
    let common = measured(what, BooleanOp::Intersect, &drilled, &flat);
    for &op in ops {
        let got = measured(what, op, &drilled, &flat);
        let (want, pads) = match op {
            BooleanOp::Subtract => (a.volume - common.volume, a.volume_pad),
            BooleanOp::Union => (
                a.volume + t.volume - common.volume,
                a.volume_pad + t.volume_pad,
            ),
            BooleanOp::Intersect => (common.volume, 0.0),
        };
        let within = 1e-9 + got.volume_pad + pads + common.volume_pad;
        assert!(
            (got.volume - want).abs() <= within && within < 1e-2,
            "{what}, {op:?}: {} for {want}, within {within}",
            got.volume
        );
    }
    common.volume
}

/// The volume of the ball's cap that [`flat_past_round_holes`]' flat takes,
/// `πh²(3 − h)/3`.
fn cap() -> f64 {
    let h = 1.0 - 1.1 * 30.0_f64.to_radians().cos();
    std::f64::consts::PI * h * h * (3.0 - h) / 3.0
}

/// **A flat milled on a ball leaves its round holes alone**: a bore whose axis
/// misses the ball's centre meets the ball in no circle, and where such an edge
/// meets the meridian the ball is cut along is not read, but only that it stands
/// clear of it. One hole stands inside the flat's circle and one past the cut.
/// *Breaks if* an edge that is no circle refuses the cut wherever it stands, or
/// if a hole is left on the wrong piece.
#[test]
fn a_flat_on_a_ball_leaves_its_round_holes_alone() {
    let round = |at, y| (at, y, [0.4, 1.6], [0.06, 0.06]);
    let ops = [BooleanOp::Subtract, BooleanOp::Union];
    let holes = [round(8.0, 0.1), round(100.0, 0.2)];
    let common = flat_past_round_holes("one inside the flat, one past", &holes, &ops);
    assert!(common < cap() - 1e-4, "the hole is in the cap: {common}");
}

/// **A bore through the ball**, whose two rims stand on either side of the cut.
#[test]
fn a_flat_on_a_ball_bored_through_leaves_both_rims() {
    let holes = [(70.0, 0.2, [-1.6, 1.6], [0.06, 0.06])];
    let common = flat_past_round_holes("a bore through", &holes, &[BooleanOp::Subtract]);
    assert!((common - cap()).abs() < 1e-6, "the cap is whole: {common}");
}

/// **A tapered bore**, a cone's edge on the ball.
#[test]
fn a_flat_on_a_ball_with_a_tapered_hole_leaves_it() {
    let holes = [(-100.0, 0.2, [0.4, 1.6], [0.04, 0.09])];
    let common = flat_past_round_holes("a tapered bore", &holes, &[BooleanOp::Subtract]);
    assert!((common - cap()).abs() < 1e-6, "the cap is whole: {common}");
}

/// Every face of `a op b` leads back to a face that `a` or `b` holds, on a
/// carrier of one kind with it: what a name is read by.
fn faces_lead_to_operands(what: &str, op: BooleanOp, a: &Solid, b: &Solid) {
    let made = topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol());
    let Ok(BooleanResult::Body(out)) = made else {
        panic!("{what}: builds");
    };
    let grafted = &out.naming.graft_faces;
    for (face, held) in out.body.faces() {
        let (operand, origin) = match grafted.iter().find(|&&(_, made)| made == face) {
            Some(&(from, _)) => (b, out.naming.face_fragments_b.root(from)),
            None => (a, out.naming.face_fragments_a.root(face)),
        };
        let kind = |body: &topo::Body<f64>, surface| {
            body.get_surface(surface).expect("a face's surface").kind()
        };
        let origin = operand.get_face(origin).expect("a face of the operand");
        assert_eq!(
            kind(&out.body, held.surface),
            kind(operand, origin.surface),
            "{what}: {face}"
        );
    }
}

/// **A bracket's slot round a wedge's far face leaves one face behind**: the cut
/// runs from the slot to itself, so one of its two pieces lies inside a hole of
/// the other, and closing it takes that one, whichever key the ball held: each
/// face of the result still leads back to an operand's. *Breaks if* the piece
/// with the hole is taken, whose own outline then has nowhere to go.
#[test]
fn a_bracket_round_a_wedges_far_face_closes_to_one_face() {
    for rising in [true, false] {
        let ops = |from: f64| {
            let slot = bracket(from, rising);
            let slotted = slot.iter().fold(ball(), |b, s| less("a ball", &b, s));
            let wedge = sector([from - 50.0, from + 50.0], [-2.0, 2.0], [0.0, 1.47]);
            [
                (BooleanOp::Subtract, &slotted, &wedge),
                (BooleanOp::Subtract, &wedge, &slotted),
                (BooleanOp::Intersect, &slotted, &wedge),
                (BooleanOp::Union, &slotted, &wedge),
            ]
            .map(|(op, a, b)| {
                let what = format!("open towards rising {rising}, {op:?}, turned {from}");
                faces_lead_to_operands(&what, op, a, b);
                volume(&what, op, a, b)
            })
        };
        let through_the_seam = ops(5.0);
        for from in [60.0, 180.0] {
            for (got, seam) in ops(from).into_iter().zip(through_the_seam) {
                assert!((got - seam).abs() < 1e-6, "{rising}, {from}: {got}");
            }
        }
    }
}

/// **A flat across the mouth of a ball's hole builds**: the meridian through the
/// middle of the flat's circle runs into the hole, or along its edge, so the
/// ball is cut along another beside it. Turned so that the seam runs through the
/// circle, no such cut is made, and each op has the volume it has there. The
/// holes differ in which meridian is the first to clear them, one wide enough to
/// leave a single degree or two beside it, and one is met by a small flat, whose
/// circle only the turns of its own width reach. Each face of a result leads
/// back to an operand's. *Breaks if* the ball is cut along one meridian or not at
/// all.
#[test]
fn a_flat_across_the_mouth_of_a_balls_hole_builds() {
    let wide = (30.0, 1.1);
    let small = (4.0, 1.001);
    for (what, [a, b], y, (half, near)) in [
        ("across the middle", [-5.0, 5.0], [-0.1, 0.1], wide),
        ("above it", [-5.0, 5.0], [0.12, 0.2], wide),
        ("off the flat", [-5.0, 5.0], [0.5, 0.6], wide),
        ("with an edge on the middle", [0.0, 8.0], [0.5, 0.6], wide),
        (
            "nearly as wide as the flat",
            [-13.0, 13.0],
            [-0.1, 0.1],
            wide,
        ),
        ("before a small flat", [-0.5, 0.5], [-0.01, 0.01], small),
    ] {
        let ops = |from: f64| {
            let hole = sector([from + a, from + b], y, [0.5, 1.6]);
            let drilled = less("a ball", &ball(), &hole);
            let flat = sector([from - half, from + half], [-0.5, 0.5], [near, 2.0]);
            [
                (BooleanOp::Subtract, &drilled, &flat),
                (BooleanOp::Subtract, &flat, &drilled),
                (BooleanOp::Intersect, &drilled, &flat),
                (BooleanOp::Union, &drilled, &flat),
            ]
            .map(|(op, x, y)| {
                let what = format!("{what}, {op:?}, turned {from}");
                faces_lead_to_operands(&what, op, x, y);
                volume(&what, op, x, y)
            })
        };
        let through_the_seam = ops(0.3);
        for (got, seam) in ops(60.0).into_iter().zip(through_the_seam) {
            assert!((got - seam).abs() < 1e-6, "{what}: {got} against {seam}");
        }
    }
}

/// The vertices of `a op b`, in order.
fn corners(op: BooleanOp, a: &Solid, b: &Solid) -> Vec<[f64; 3]> {
    let made = topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol());
    let Ok(BooleanResult::Body(out)) = made else {
        panic!("{op:?}: builds");
    };
    let mut at: Vec<_> = out
        .body
        .vertex_points()
        .map(|(_, p)| [p.x, p.y, p.z])
        .collect();
    at.sort_by(|p, q| p.partial_cmp(q).expect("a corner is a number"));
    at
}

/// **Both operand orders leave a flat's circle its vertex in one place**, whichever
/// meridian the ball was cut along: with no hole the circle's own, and with a hole
/// in its way another. A circle that nothing else meets keeps one vertex, at a
/// crossing of the cut. *Breaks if* the turns are tried from the operands and not
/// off the circle.
#[test]
fn a_flats_circle_keeps_its_vertex_in_either_order() {
    let flat = sector([30.0, 90.0], [-0.5, 0.5], [1.1, 2.0]);
    let hole = sector([57.0, 63.0], [-0.05, 0.05], [0.5, 1.6]);
    for ball in [ball(), less("a ball", &ball(), &hole)] {
        for op in [BooleanOp::Intersect, BooleanOp::Union] {
            let [ab, ba] = [corners(op, &ball, &flat), corners(op, &flat, &ball)];
            assert_eq!(ab.len(), ba.len(), "{op:?}");
            for (p, q) in ab.iter().flatten().zip(ba.iter().flatten()) {
                assert!((p - q).abs() < 1e-9, "{op:?}: {ab:?} against {ba:?}");
            }
        }
    }
}

/// **A round hole across the mouth**, whose edge is no circle.
#[test]
fn a_flat_across_the_mouth_of_a_balls_round_hole_builds() {
    let holes = [(0.0, 0.1, [0.4, 1.6], [0.06, 0.06])];
    let common = flat_past_round_holes("across the mouth", &holes, &[BooleanOp::Subtract]);
    assert!(common < cap() - 1e-4, "the hole is in the cap: {common}");
}

/// **A flat between two slots of a ball refuses**: each is as wide as the
/// flat's circle or wider, one above it and one below, so every meridian of the
/// circle runs from one to the other
/// (`work/borders/a-flat-between-two-slots-of-a-ball-refuses.md`). Every op
/// refuses and names the reading.
#[test]
fn a_flat_between_two_slots_of_a_ball_refuses() {
    let slots = [[0.4, 0.45], [-0.45, -0.4]].map(|y| sector([35.0, 85.0], y, [0.5, 1.6]));
    let slotted = slots.iter().fold(ball(), |b, s| less("a ball", &b, s));
    let flat = sector([30.0, 90.0], [-0.5, 0.5], [1.1, 2.0]);
    for op in [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union] {
        let made = topo::boolean_op_with(op, &slotted, &flat, topo::SweepStrategy::Realized, tol());
        let Err(refused) = made else {
            panic!("{op:?}: every meridian joins the two slots");
        };
        assert!(
            matches!(
                refused,
                topo::BooleanError::FallbackExtentUnsupported { .. }
            ),
            "{op:?}: {refused}"
        );
    }
}

/// The volumes of the halves of `solid` on either side of the plane through
/// the axis at azimuth `turn`.
fn halves(what: &str, solid: &Solid, turn: f64) -> [f64; 2] {
    let (s, c) = turn.to_radians().sin_cos();
    let across = Vec3::new(s, 0.0, c);
    let plane = topo::test_support::split_plane(Point3::origin(), across, tol());
    let halves = topo::split(solid, &plane, tol()).unwrap_or_else(|e| panic!("{what}: {e}"));
    [halves.above, halves.below].map(|half| {
        let topo::SplitPart::Body(half) = half else {
            panic!("{what}: an empty half");
        };
        topo::validate_geometric(&half, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        topo::test_support::pinned_volume(what, &half, tol()).volume
    })
}

/// **A hole beside two pieces of no width is placed in every order.** A ball
/// drilled at azimuths 30 to 50 (and at 5 to 15, inside the wedge), against a
/// wedge over both its poles with a side on its seam. The chord along that
/// side and the seam bound both pieces, so no path and no width says which
/// holds the drilled hole, and it waits for the next chord. In each order of
/// the join's segments the result is the one the wedge has clear of the seam.
///
/// Red where a ring that nothing reads is put on either piece at once.
#[test]
fn a_hole_beside_a_wedge_on_a_balls_seam_is_placed_in_every_order() {
    for hole in [[30.0, 50.0], [5.0, 15.0]] {
        let pair = |turn: f64| {
            let drill = sector(hole.map(|a| a + turn), [-0.1, 0.1], [0.3, 1.5]);
            let wedge = sector([turn, 20.0 + turn], [-2.0, 2.0], [0.0, 3.0]);
            (less("the drilled ball", &ball(), &drill), wedge)
        };
        let (clear, on_the_seam) = (pair(60.0), pair(0.0));
        for op in [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract] {
            let want = volume("clear of the seam", op, &clear.0, &clear.1);
            let (a, b) = (&on_the_seam.0, &on_the_seam.1);
            let sites = topo::test_support::boolean_segment_sites(op, a, b, tol()).unwrap();
            let n = sites.map_or(0, |(_, sites)| sites.len());
            assert!(n > 0, "{op:?} joins nothing");
            for turned in 0..n {
                let forward: Vec<usize> = (0..n).map(|i| (i + turned) % n).collect();
                let back = forward.iter().rev().copied().collect();
                for order in [forward, back] {
                    topo::join_segments_in_order(Some(order.clone()));
                    let got = topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol());
                    topo::join_segments_in_order(None);
                    match got {
                        Ok(BooleanResult::Body(out)) => {
                            let got = topo::test_support::pinned_volume("it", &out.body, tol());
                            let off = (got.volume - want).abs();
                            assert!(off < 1e-6, "{op:?} {order:?}: {} {want}", got.volume);
                        }
                        other => panic!("{op:?} {order:?}: {other:?}"),
                    }
                }
            }
        }
    }
}

/// **A drilled pipe splits along its seam as it does clear of it**: the
/// chord along the seam walls off a piece of no width.
#[test]
fn a_drilled_pipe_splits_through_its_seam_as_clear_of_it() {
    let clear = drilled_then_split(60.0);
    for turn in [0.0, 180.0] {
        let got = drilled_then_split(turn);
        for (got, clear) in got.into_iter().zip(clear) {
            assert!(
                (got - clear).abs() < 1e-6,
                "turned {turn:e}: {got} against {clear}"
            );
        }
    }
}

/// **A ball drilled through its seam takes a wedge over both poles in every
/// op**, the wedge clear of the seam and of the hole. What the hole leaves of
/// the seam is an edge that the ball's face has on both sides.
///
/// *Breaks if* the ball's side is asked of its loop with that edge in it, which
/// passes one pole twice.
#[test]
fn a_ball_drilled_through_its_seam_meets_a_wedge_over_both_poles() {
    // A wedge of 20 degrees, from the axis past the ball.
    let edge = |degrees: f64| {
        let (s, c) = degrees.to_radians().sin_cos();
        (Point2::new(3.0 * c, 3.0 * s), 0.0)
    };
    let outline = vec![(Point2::origin(), 0.0), edge(23.0), edge(43.0)];
    let floor = Point3::new(0.0, -2.0, 0.0);
    let sketch = sketch_from_axes(floor, Vec3::unit_x(), -Vec3::unit_z(), tol());
    let wedge = extruded(sketch, vec![bulge_loop(outline)], 4.0, tol());
    let wedge = at_rest(&wedge, tol());
    // A round hole at the seam's middle, clear of the poles and the wedge.
    let across = Vec3::new(0.0, 0.0, 1.0);
    let sketch = sketch_from_axes(Point3::new(0.3, 0.0, 0.0), Vec3::unit_y(), across, tol());
    let round = [0.26, 0.46].map(|y| (Point2::new(y, 0.0), 1.0)).to_vec();
    let peg = at_rest(
        &extruded(sketch, vec![bulge_loop(round)], 2.0, tol()),
        tol(),
    );
    let holed = topo::boolean_op_with(
        BooleanOp::Subtract,
        &ball(),
        &peg,
        topo::SweepStrategy::Realized,
        tol(),
    );
    let Ok(BooleanResult::Body(holed)) = holed else {
        panic!("the hole: {holed:?}");
    };
    let own = |b| topo::test_support::pinned_volume("an operand", b, tol()).volume;
    let (whole, tool) = (own(&holed.body), own(&wedge));
    let shared = 4.0 / 3.0 * std::f64::consts::PI * 20.0 / 360.0;
    let ask = |op, a, b, want: f64| {
        let got = volume(&format!("{op:?}"), op, a, b);
        assert!((got - want).abs() < 1e-6, "{op:?}: {got} against {want}");
    };
    ask(BooleanOp::Subtract, &holed.body, &wedge, whole - shared);
    ask(BooleanOp::Subtract, &wedge, &holed.body, tool - shared);
    ask(BooleanOp::Intersect, &holed.body, &wedge, shared);
    ask(BooleanOp::Union, &holed.body, &wedge, whole + tool - shared);
}

/// Where a round hole is drilled in a ball, against its seam.
#[derive(Clone, Copy, Debug)]
enum Hole {
    None,
    OnTheSeam,
    Opposite,
}

/// The ball with a round hole `at`. No closed form reads the side of a face
/// with such a hole.
fn drilled_ball(at: Hole) -> Solid {
    let (y, z) = (Vec3::unit_y(), Vec3::unit_z());
    let on_x = |x| Point3::new(x, 0.0, 0.0);
    let (sketch, across) = match at {
        Hole::None => return ball(),
        Hole::OnTheSeam => (sketch_from_axes(on_x(0.1), y, z, tol()), [1.0, 0.0]),
        Hole::Opposite => (sketch_from_axes(on_x(-0.1), z, y, tol()), [0.0, 1.0]),
    };
    let middle = if across[0] > 0.0 {
        [0.1, 0.02]
    } else {
        [0.02, 0.1]
    };
    let round = [-0.1, 0.1].map(|s| {
        let at = Point2::new(middle[0] + s * across[0], middle[1] + s * across[1]);
        (at, 1.0)
    });
    let hole = extruded(sketch, vec![bulge_loop(round.to_vec())], 3.0, tol());
    less("the hole", &ball(), &at_rest(&hole, tol()))
}

/// What `steps` make of [`drilled_ball`], each op's tool a wedge of 30 degrees
/// from the axis over the heights given. The volumes add up at every step.
fn notched_ball(at: Hole, steps: &[(BooleanOp, f64, [f64; 2])]) -> Solid {
    let own = |b: &Solid| topo::test_support::pinned_volume("an operand", b, tol()).volume;
    steps
        .iter()
        .fold(drilled_ball(at), |body, &(op, from, over)| {
            let tool = sector([from, from + 30.0], over, [0.0, 3.0]);
            let common = volume("the common part", BooleanOp::Intersect, &body, &tool);
            let want = match op {
                BooleanOp::Subtract => own(&body) - common,
                _ => own(&body) + own(&tool) - common,
            };
            let what = format!("{at:?}, {op:?} at {from} over {over:?}");
            let made =
                topo::boolean_op_with(op, &body, &tool, topo::SweepStrategy::Realized, tol());
            let Ok(BooleanResult::Body(made)) = made else {
                panic!("{what}: {made:?}");
            };
            let got = own(&made.body);
            assert!((got - want).abs() < 1e-5, "{what}: {got} against {want}");
            made.body
        })
}

/// Check 6 names every sphere face of `solid` that is turned.
fn turned_is_named(what: &str, solid: &Solid) {
    use topo::ValidationError::{CurvedSenseInverted, CurvedSideUnread};
    let sphere = |&face: &_| matches!(solid.face_surface(face), Ok(geom::Surface::Sphere { .. }));
    let spheres: Vec<_> = solid.faces().map(|(face, _)| face).filter(sphere).collect();
    assert!(!spheres.is_empty(), "{what}: no sphere face");
    for at in spheres {
        let turned = solid.flipped_face_sense_for_tests(at, tol()).unwrap();
        let found = topo::validate_geometric(&turned, tol()).unwrap_err();
        let named = found.iter().any(|e| {
            matches!(e, CurvedSenseInverted { face } | CurvedSideUnread { face, .. } if *face == at)
        });
        assert!(named, "{what}: {found:?}");
    }
}

const TOP: [f64; 2] = [0.6, 2.0];
const FOOT: [f64; 2] = [-2.0, -0.6];

/// **A drilled ball notched at one pole or at each is built, and check 6 names
/// its face turned**, wherever the hole is.
///
/// *Breaks if* a turned face is told only by its loops not closing: with a pole
/// inside it and the notch at the other, where the seam ends as well, there are
/// two corners at each and the loops close under either bit.
#[test]
fn a_drilled_ball_notched_at_a_pole_is_told_from_its_turn() {
    use BooleanOp::Subtract;
    for at in [Hole::OnTheSeam, Hole::Opposite] {
        for (what, steps) in [
            ("the upper", &[(Subtract, 60.0, TOP)][..]),
            ("the lower", &[(Subtract, 60.0, FOOT)]),
            ("both", &[(Subtract, 60.0, TOP), (Subtract, 200.0, FOOT)]),
        ] {
            turned_is_named(&format!("{at:?}, {what}"), &notched_ball(at, steps));
        }
    }
}

const TWO_CORNERS: [&[(BooleanOp, f64, [f64; 2])]; 3] = {
    use BooleanOp::{Subtract, Union};
    [
        &[(Subtract, 30.0, TOP), (Union, 150.0, TOP)],
        &[
            (Subtract, 30.0, TOP),
            (Subtract, 30.0, FOOT),
            (Union, 150.0, TOP),
            (Union, 150.0, FOOT),
        ],
        &[
            (Subtract, 30.0, [-2.0, 2.0]),
            (Union, 150.0, TOP),
            (Union, 200.0, FOOT),
        ],
    ]
};

/// What [`TWO_CORNERS`] make of the ball with a hole `at` is built, and check 6
/// names its sphere faces turned.
fn two_corners_at_a_pole_build(at: Hole) {
    for steps in TWO_CORNERS {
        turned_is_named(&format!("{at:?}, {steps:?}"), &notched_ball(at, steps));
    }
}

/// **A ball's face with two corners at a pole builds**, the other pole inside
/// it or with two corners as well, and check 6 names it turned: here with no
/// hole, and in the next two rows with one.
///
/// *Breaks if* the corners at the two poles, alike in number, are taken to leave
/// the side untold.
#[test]
fn a_ball_with_two_corners_at_a_pole_builds() {
    two_corners_at_a_pole_build(Hole::None);
}

/// The hole is a loop of its own.
#[test]
fn a_ball_drilled_clear_of_its_seam_with_two_corners_at_a_pole_builds() {
    two_corners_at_a_pole_build(Hole::Opposite);
}

/// The hole is tied to the rest of the loop by what it leaves of the seam.
#[test]
fn a_ball_drilled_through_its_seam_with_two_corners_at_a_pole_builds() {
    two_corners_at_a_pole_build(Hole::OnTheSeam);
}

/// **A ball's face with three corners at each pole builds**, and with three at
/// the one and two at the other, and check 6 names it turned.
///
/// *Breaks if* a lone loop that passes both poles is read only where it passes
/// neither more than twice.
#[test]
fn a_ball_with_three_corners_at_a_pole_builds() {
    use BooleanOp::Union;
    let fins = [
        (Union, 20.0, [-2.0, 2.0]),
        (Union, 80.0, TOP),
        (Union, 140.0, TOP),
        (Union, 200.0, FOOT),
        (Union, 260.0, FOOT),
    ];
    for steps in [&fins[..4], &fins[..]] {
        let solid = notched_ball(Hole::None, steps);
        turned_is_named(&format!("{} fins", steps.len()), &solid);
    }
}
