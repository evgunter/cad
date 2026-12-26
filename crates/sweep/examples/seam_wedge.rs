//! REVIEW probe (PR 11263 with PR 11206): a drilled round wall less a wedge
//! with a side on the wall's seam, each operation in every turn of the join's
//! list, against the volume with the seam clear.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs, dead_code)]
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
    let made = topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol());
    let body = match made {
        Ok(BooleanResult::Body(out)) => out.body,
        Ok(BooleanResult::Empty) => panic!("{what}: empty"),
        Err(refused) => panic!("{what}: {refused}"),
    };
    let found = topo::validate_geometric(&body, tol());
    assert!(found.is_ok(), "{what}: {found:?}");
    topo::test_support::pinned_volume(what, &body, tol()).volume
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
    let (s, c) = turn.to_radians().sin_cos();
    let across = Vec3::new(s, 0.0, c);
    let plane = topo::test_support::split_plane(Point3::origin(), across, tol());
    let halves = topo::split(&wall, &plane, tol()).unwrap_or_else(|e| panic!("{what}: {e}"));
    [halves.above, halves.below].map(|half| {
        let topo::SplitPart::Body(half) = half else {
            panic!("{what}: an empty half");
        };
        topo::validate_geometric(&half, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        topo::test_support::pinned_volume(&what, &half, tol()).volume
    })
}
fn say(r: std::thread::Result<Result<BooleanResult<f64>, topo::BooleanError>>) -> String {
    match r {
        Err(_) => "PANIC".into(),
        Ok(Err(e)) => format!("ERR {}", format!("{e:?}").chars().take(95).collect::<String>()),
        Ok(Ok(BooleanResult::Empty)) => "empty".into(),
        Ok(Ok(BooleanResult::Body(b))) => {
            let sound = topo::validate_geometric(&b.body, tol()).is_ok();
            let v = topo::test_support::pinned_volume("v", &b.body, tol()).volume;
            format!("V{v:.6} f{} r{} sound {sound}", b.body.faces().count(), b.body.faces().map(|f| f.1.rings.len()).sum::<usize>())
        }
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let every = std::env::args().nth(1).is_some();
    let holes = [("side", [127.0, 147.0]), ("near", [30.0, 50.0]), ("in", [5.0, 15.0])];
    for (hw, az) in holes {
        for cut in [[-2.0, 2.0], [-0.3, 0.3]] {
            for turn in [60.0, 0.0, -20.0] {
                let ball = ball();
                let hole = sector([az[0] + turn, az[1] + turn], [-0.1, 0.1], [0.3, 1.5]);
                let Ok(Ok(BooleanResult::Body(holed))) = std::panic::catch_unwind(|| topo::subtract(&ball, &hole, tol())) else { println!("{hw} {turn}: no holed ball"); continue };
                let holed = holed.body;
                let wedge = sector([turn, 20.0 + turn], cut, [0.0, 3.0]);
                for (name, op, a, b) in [
                    ("ball-wedge", BooleanOp::Subtract, &holed, &wedge),
                    ("wedge-ball", BooleanOp::Subtract, &wedge, &holed),
                    ("ball&wedge", BooleanOp::Intersect, &holed, &wedge),
                    ("wedge&ball", BooleanOp::Intersect, &wedge, &holed),
                    ("ball+wedge", BooleanOp::Union, &holed, &wedge),
                    ("wedge+ball", BooleanOp::Union, &wedge, &holed),
                ] {
                    let run = || say(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()))));
                    println!("{hw} cut {cut:?} turn {turn} {name}: {}", run());
                    if every && let Ok(Some((_, sites))) = topo::test_support::boolean_segment_sites(op, a, b, tol()) {
                        let n = sites.len();
                        let mut seen = std::collections::BTreeMap::<String, usize>::new();
                        for k in 0..n {
                            let f: Vec<usize> = (0..n).map(|i| (i + k) % n).collect();
                            let r = f.iter().rev().copied().collect::<Vec<_>>();
                            for order in [f, r] {
                                topo::join_segments_in_order(Some(order));
                                *seen.entry(run()).or_default() += 1;
                                topo::join_segments_in_order(None);
                            }
                        }
                        println!("    orders {seen:?}");
                    }
                }
            }
        }
    }
}
