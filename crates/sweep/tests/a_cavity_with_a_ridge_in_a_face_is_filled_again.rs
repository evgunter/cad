//! **A cavity whose ridge lies in a face of the block is filled again by its
//! own tool** (`topo::boolean::join`, `lies_in_a_gap`). The block is the cube
//! from 0 to 4 on each axis. A tool is a prism over a plan in `x` and `y`,
//! between two heights inside the cube's, with a corner of the plan on the
//! cube's side: the cavity touches that face along the corner's edge, and the
//! face carries the edge as a slit.
#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Affine3, Band, Point2, Tol, Vec3};
use sweep::test_support::{brick, finished, prism_on, rigid_places, stacked_at, turn_about};
use topo::{AtRestBody, BooleanError, BooleanResult};

type Solid = AtRestBody<f64>;
type Span = (f64, f64);

/// The plan whose corner `(4, 2)` is the ridge.
const TIP: [Span; 3] = [(3.0, 1.0), (4.0, 2.0), (3.0, 3.0)];

fn prism(plan: &[Span], (low, high): Span) -> Solid {
    let plan = plan
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    let foot = stacked_at(&[low]).remove(0);
    let tol = Tol::witness();
    finished("the prism", prism_on(foot, plan, high - low, tol), tol)
}

fn block(x: Span, y: Span, z: Span) -> Solid {
    let tol = Tol::witness();
    finished("the block", brick::<f64>(x, y, z, tol), tol)
}

fn cube() -> Solid {
    block((0.0, 4.0), (0.0, 4.0), (0.0, 4.0))
}

fn built(what: &str, r: Result<BooleanResult<f64>, BooleanError>) -> Solid {
    match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what} builds: {other:?}"),
    }
}

fn less(what: &str, a: &Solid, b: &Solid) -> Solid {
    built(what, topo::subtract(a, b, Tol::witness()))
}

/// The union in either order, held to `want`, with its mesh closed. The one
/// of `a` first is handed back.
fn united(what: &str, a: &Solid, b: &Solid, want: (usize, usize, usize, f64)) -> Solid {
    let tol = Tol::witness();
    let [one, _] = [("", a, b), (", the other first", b, a)].map(|(order, a, b)| {
        let what = format!("{what}{order}");
        let both = built(&what, topo::union(a, b, tol));
        holds(&what, &both, want);
        both
    });
    one
}

/// Holds `body` to its count of solids, faces and edges, to its volume, a
/// closed form, and its mesh to a closed one.
fn holds(what: &str, body: &Solid, (solids, faces, edges, want): (usize, usize, usize, f64)) {
    let tol = Tol::witness();
    let counts = (
        body.solids().count(),
        body.faces().count(),
        body.edges().count(),
    );
    assert_eq!(counts, (solids, faces, edges), "{what}");
    let asked = topo::test_support::pinned_resolution(tol);
    let read = topo::mass_properties(body, tol, asked).unwrap().enclosure;
    assert!(
        (read.volume - want).abs() <= read.volume_pad + 1e-12,
        "{what}: {want} for {read:?}"
    );
    let mesh = mesh::tessellate(body, 0.01, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: the mesh: {e:?}"));
}

/// The plain cube.
const WHOLE: (usize, usize, usize, f64) = (1, 6, 12, 64.0);

/// Square and leaning tips, a plan of four corners, and one whose tip is on
/// two faces' edge clear of both others. The cube filled again is an operand
/// as the cube is.
#[test]
fn its_own_tool_fills_it() {
    let leaning = [(1.0, 3.0), (2.5, 3.0), (3.0, 4.0)];
    let kite = [(3.0, 1.0), (4.0, 2.0), (3.0, 3.0), (2.0, 2.0)];
    let astride = [(2.0, 0.0), (4.0, 2.0), (2.0, 3.0), (1.0, 2.0)];
    for (what, plan) in [
        ("a tip", &TIP[..]),
        ("a leaning tip", &leaning[..]),
        ("a kite", &kite[..]),
        ("two ridges on two faces", &astride[..]),
    ] {
        let tool = prism(plan, (1.0, 3.0));
        let hollow = less(what, &cube(), &tool);
        let filled = united(what, &hollow, &tool, WHOLE);
        let again = less(what, &filled, &tool);
        let count = |b: &Solid| (b.faces().count(), b.edges().count());
        assert_eq!(count(&again), count(&hollow), "{what}, cut again");
    }
}

/// **Filled by parts, and by tools longer or shorter than it.** Where a part
/// is back, the slit's middle is a vertex and its other half stays open. A
/// tool longer than the cavity runs along the slit and past its end in the
/// block's own material.
#[test]
fn it_is_filled_by_parts_and_by_longer_tools() {
    let tool = |z| prism(&TIP, z);
    let hollow = less("the cavity", &cube(), &tool((1.0, 3.0)));
    let (low, high) = (tool((1.0, 2.0)), tool((2.0, 3.0)));
    let half = (1, 11, 22, 63.0);
    let below = united("its lower half", &hollow, &low, half);
    united("then its upper", &below, &high, WHOLE);
    // Cut in two halves, so that the slit is two edges long.
    let parted = less("half", &cube(), &low);
    let parted = less("the other half", &parted, &high);
    united("the two at once", &parted, &tool((1.0, 3.0)), WHOLE);
    united("the lower of the two", &parted, &low, half);
    let middle = united("its middle", &hollow, &tool((1.5, 2.5)), (1, 16, 32, 63.0));
    united("then the rest", &middle, &tool((1.0, 3.0)), WHOLE);
    united("a longer one", &hollow, &tool((0.5, 3.5)), WHOLE);
    united("one from side to side", &hollow, &tool((0.0, 4.0)), WHOLE);
    united("one past an end", &hollow, &tool((2.0, 3.5)), half);
}

/// **Two ridges in one face**: of one cavity, of two side by side, and of two
/// on one line, which one tool fills through the material between them.
#[test]
fn two_ridges_in_one_face_are_filled() {
    let z = (1.0, 3.0);
    let twice = [(2.0, 0.5), (4.0, 1.0), (3.0, 2.0), (4.0, 3.0), (2.0, 3.5)];
    let tool = prism(&twice, z);
    let hollow = less("one cavity", &cube(), &tool);
    united("one cavity", &hollow, &tool, WHOLE);

    let tip = |y: f64| [(3.0, y - 0.5), (4.0, y), (3.0, y + 0.5)];
    let (one, two) = (prism(&tip(1.0), z), prism(&tip(3.0), z));
    let hollow = less("two", &less("one of two", &cube(), &one), &two);
    let first = united("one of two", &hollow, &one, (1, 11, 22, 63.0));
    united("then the other", &first, &two, WHOLE);
    let tools = built("both tools", topo::union(&one, &two, Tol::witness()));
    united("both at once", &hollow, &tools, WHOLE);

    let (one, two) = (prism(&TIP, (0.5, 1.5)), prism(&TIP, (2.5, 3.5)));
    let hollow = less("on a line", &less("one on a line", &cube(), &one), &two);
    united("two on one line", &hollow, &prism(&TIP, (0.5, 3.5)), WHOLE);
}

/// **A ridge half a zero off the face is on it, to either side, and one 20
/// zeros off is a tunnel's mouth or stands clear**: filled, the first and the
/// last give the cube, and the mouth's tool stands proud of it by a prism as
/// high as the ridge is off. Between them the cut refuses by its margin. A tool
/// half a zero off the cavity it would fill gives the cube or refuses by its
/// margin, and leaves no sliver.
#[test]
fn a_ridge_beside_the_face_fills_or_refuses() {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    let tool = |zeros: f64| prism(&TIP.map(|(x, y)| (x + zeros * zero, y)), (1.0, 3.0));
    let escalates = |what: &str, r: Result<BooleanResult<f64>, BooleanError>| {
        assert!(
            matches!(r, Err(BooleanError::Escalated(_))),
            "{what}: {r:?}"
        );
    };
    let proud = 20.0 * zero;
    for (zeros, want) in [
        (0.5, WHOLE),
        (-0.5, WHOLE),
        (-20.0, WHOLE),
        (20.0, (1, 10, 21, 64.0 + 2.0 * proud * proud)),
    ] {
        let what = format!("{zeros} zeros off");
        let hollow = less(&what, &cube(), &tool(zeros));
        united(&what, &hollow, &tool(zeros), want);
    }
    for zeros in [1.5, 3.0, -1.5, -3.0] {
        let what = format!("{zeros} zeros off");
        escalates(&what, topo::subtract(&cube(), &tool(zeros), tol));
    }
    let hollow = less("on the face", &cube(), &tool(0.0));
    for zeros in [0.5, -0.5] {
        let what = format!("a tool {zeros} zeros off its cavity");
        for (a, b) in [(&hollow, &tool(zeros)), (&tool(zeros), &hollow)] {
            match topo::union(a, b, tol) {
                Err(BooleanError::Escalated(_)) => {}
                read => holds(&what, &built(&what, read), WHOLE),
            }
        }
    }
}

/// **Two prisms touching along a line, the gap to one side of it filled**: by
/// a tool as long as they are, by a shorter one, and by a block whose side
/// holds the line. Material stands over and under the line, and the gap to the
/// other side stays open.
#[test]
fn a_gap_between_two_prisms_is_filled() {
    let tol = Tol::witness();
    let z = (0.0, 4.0);
    let over = prism(&[(2.0, 2.0), (3.0, 4.0), (1.0, 4.0)], z);
    let under = prism(&[(2.0, 2.0), (1.0, 0.0), (3.0, 0.0)], z);
    let pair = united("the two", &over, &under, (2, 10, 18, 16.0));
    let left = |z| prism(&[(1.0, 0.0), (2.0, 2.0), (1.0, 4.0)], z);
    united("the left gap", &pair, &left(z), (1, 7, 15, 24.0));
    united("part of it", &pair, &left((1.0, 3.0)), (1, 15, 31, 20.0));
    // Half of either prism's end is in the block, from the line out.
    let side = block((2.0, 6.0), (0.0, 4.0), (1.0, 3.0));
    let both = built("a block beside it", topo::union(&pair, &side, tol));
    holds("a block beside it", &both, (1, 15, 35, 16.0 + 32.0 - 4.0));
}

/// **A flat face laid over a leaning cavity's slit**: one whose wall is square
/// to the face, and one that leans clear of the face's normal, each met with a
/// block on the face from outside, as wide as it and narrower, with one from
/// within, and with the whole cube. The slit is read by its ends there, since
/// the way into the cube runs along a wall of the cavity or into its material.
#[test]
fn a_flat_face_over_a_leaning_slit_is_read() {
    let tol = Tol::witness();
    let tilt = turn_about([0.0; 3], [0.3, -0.5, 0.8], 0.73);
    for turn in [None, Some(tilt)] {
        let turned = |plan: &[Span], (low, high): Span| {
            let Some(turn) = turn else {
                return prism(plan, (low, high));
            };
            let up = Affine3::translation(Vec3::new(0.0, 0.0, low));
            let foot = rigid_places(&[turn * up], tol).remove(0);
            let plan = plan.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
            finished(
                "a turned prism",
                prism_on(foot, plan.collect(), high - low, tol),
                tol,
            )
        };
        let boxed = |x: Span, y: Span, z: Span| {
            turned(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], z)
        };
        let far = (0.0, 4.0);
        let cube = boxed(far, far, far);
        for (what, plan) in [
            ("a square wall", [(3.134, 1.5), (4.0, 2.0), (3.0, 2.0)]),
            ("a leaning gap", [(3.0, 2.2), (4.0, 2.0), (3.0, 3.0)]),
        ] {
            let what = format!("{what}, turned: {}", turn.is_some());
            let tool = turned(&plan, (1.0, 3.0));
            let ((ax, ay), (bx, by), (cx, cy)) = (plan[0], plan[1], plan[2]);
            // Half the triangle's cross product, by its height of 2.
            let v = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
            let hollow = less(&what, &cube, &tool);
            for (y, z) in [(far, far), ((1.0, 3.0), (0.5, 3.5))] {
                let slab = boxed((4.0, 6.0), y, z);
                let more = 2.0 * (y.1 - y.0) * (z.1 - z.0);
                let is = if y == far {
                    (1, 11, 21, 64.0 - v + more)
                } else {
                    (1, 16, 33, 64.0 - v + more)
                };
                united(&format!("{what}, a slab"), &hollow, &slab, is);
            }
            let within = boxed((2.0, 4.0), (0.5, 3.5), (0.5, 3.5));
            for (by, from) in [("a block within", &within), ("the cube", &cube)] {
                let what = format!("{what}, {by}");
                let filled = built(&what, topo::union(&hollow, from, tol));
                holds(&what, &filled, WHOLE);
                holds(&what, &less(&what, from, &hollow), (1, 5, 9, v));
                let shared = built(&what, topo::intersect(from, &hollow, tol));
                let own = if by == "the cube" { 64.0 } else { 18.0 };
                holds(&what, &shared, (1, 11, 22, own - v));
            }
        }
    }
}

/// **A third solid's ridge on the slit**: a prism outside the cube whose ridge
/// touches it, as long as the cavity, longer, tilted off the face's normal,
/// and ending at its middle; and one inside the cavity. The cube still reads
/// what it has over the two, what it shares with them, and what all are.
#[test]
fn a_prism_that_touches_the_slit_leaves_it_readable() {
    let tol = Tol::witness();
    let hollow = less("the cavity", &cube(), &prism(&TIP, (1.0, 3.0)));
    let over = [(4.0, 2.0), (5.0, 1.0), (5.0, 3.0)];
    let tilted = [(4.0, 2.0), (5.0, 1.0), (5.0, 1.5)];
    for (what, plan, area, z) in [
        ("as long", over, 1.0, (1.0, 3.0)),
        ("longer", over, 1.0, (0.0, 4.0)),
        ("tilted", tilted, 0.25, (1.0, 3.0)),
        ("from the middle on", over, 1.0, (2.0, 5.0)),
    ] {
        let both = built(what, topo::union(&hollow, &prism(&plan, z), tol));
        holds(what, &less(what, &cube(), &both), (1, 5, 9, 2.0));
        let shared = built(what, topo::intersect(&cube(), &both, tol));
        holds(what, &shared, (1, 11, 22, 62.0));
        let all = built(what, topo::union(&both, &cube(), tol));
        holds(what, &all, (2, 11, 21, 64.0 + area * (z.1 - z.0)));
    }
    let within = prism(&[(3.5, 1.8), (4.0, 2.0), (3.5, 2.2)], (1.0, 3.0));
    let both = built("one within", topo::union(&hollow, &within, tol));
    let shared = built("one within", topo::intersect(&cube(), &both, tol));
    holds("one within", &shared, (1, 14, 31, 62.2));
}

/// *Not yet*: **a ridge that is an arc or a whole ring in a plane face refuses
/// the refill** where the tool's arc meets the slit's, before any loop is read
/// (`work/sectarms/a-cavity-whose-ridge-is-an-arc-in-a-flat-face-refuses-to-be-filled.md`).
#[test]
fn a_ring_ridge_in_a_flat_face_refuses_by_name() {
    let tol = Tol::witness();
    let block = block((-4.0, 4.0), (-2.0, 2.0), (-4.0, 4.0));
    for turn in [
        sweep::Revolution::Full,
        sweep::Revolution::Partial(std::f64::consts::FRAC_PI_2),
    ] {
        let tip = [(1.0, 0.0), (3.0, 0.0), (2.0, 2.0)];
        let tip = tip.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
        let tool = sweep::test_support::revolved_about_y(tip, turn, tol);
        let tool = finished("the ring", tool, tol);
        let hollow = less("the ring's cavity", &block, &tool);
        for (a, b) in [(&hollow, &tool), (&tool, &hollow)] {
            let read = topo::union(a, b, tol);
            assert!(
                matches!(read, Err(BooleanError::CurvedPierceUnsupported { .. })),
                "{read:?}"
            );
        }
    }
}
