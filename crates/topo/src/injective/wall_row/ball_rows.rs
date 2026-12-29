//! **A ball that a spline wall crosses beside their shared edge is not
//! certified apart from it** ([`super`]).
//!
//! **The pair.** The ball's face is a sphere of radius 1 under `(0, 0, 0)`, its
//! poles along `y`, and the edge `E` is its equator from the top on. The wall
//! `z = y/2·(1 − y/δ) − x²/2` leaves the ball upward across `E`, turns, and is
//! back in the ball from about `y = δ`. Both faces keep `y` above `E`. The wall's
//! image of `E` is a chart line, and stands off `E` by under a fiftieth of ε.
//!
//! Each pair is asked as written and turned off the axes.
//!
//! **Every length is in ε**: a unit is `10⁵ ε` metres, so the pair is one pair
//! at every ε.

use geom_core::spline::{KnotVector, Knots};
use geom_core::{Affine3, Interval, Mat3, Point2, Point3, Vec3};

use super::super::margin_rows::{band, key};
use super::super::quadric::rows::{Height, poses, wall, with};
use super::super::{
    Axis, Boundary, ChartCurve, FaceKey, FacePoses, Iso, Local, Near, Outcome, Piece, Poses,
    Presented, Psi, Rim, Surface, Use, at, certify_pair, chart_ball, implicit_of, present,
    run_edge,
};
use super::departs;

/// ε in units.
const EPS: f64 = 1e-5;

/// How far off the vertex a next edge is stored from.
const OFF: [f64; 5] = [0.0, 1e-11, 0.3 * EPS, 0.6 * EPS, 0.95 * EPS];

/// How long `E` is, in units: the wall's image stands off it by its cube's sixth.
const LONG: f64 = 0.01;

/// Where `E` lies across the wall's chart.
const MID: f64 = 0.5;

/// The cells' part along `E`, off both its ends.
const ALONG: (f64, f64) = (0.004, 0.006);

/// The ball's centre.
const UNDER: [f64; 3] = [0.0, 0.0, -1.0];

/// A unit, in metres.
fn unit() -> f64 {
    band().zero() / EPS
}

/// The point at `(x, y, z)`, `pose` applied.
fn point(pose: &Affine3<f64>, [x, y, z]: [f64; 3]) -> Point3<Interval> {
    let u = unit();
    pose.transform_point(Point3::new(x * u, y * u, z * u))
        .map(at)
}

/// `v` turned with `pose`.
fn turned(pose: &Affine3<f64>, v: Vec3<f64>) -> Vec3<Interval> {
    pose.transform_vec(v).map(at)
}

/// **The wall in a chart turned about `E`'s start**, which lies at `(MID, MID)`:
/// `E` leaves it `lean` radians off the chart's `u`, away from the face. Back in
/// the ball from about `delta` ε off `E`.
#[derive(Clone, Copy, Debug)]
struct Wall {
    delta: f64,
    lean: f64,
    /// The pose of the whole pair.
    pose: Affine3<f64>,
}

impl Wall {
    /// Square to its chart.
    fn square(delta: f64, pose: Affine3<f64>) -> Self {
        Self {
            delta,
            lean: 0.0,
            pose,
        }
    }

    /// The chart point at `(x, y)`.
    fn chart(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let (n, c) = self.lean.sin_cos();
        (MID + c * x + n * y, MID - n * x + c * y)
    }

    fn height(&self, (x, y): (f64, f64)) -> f64 {
        0.5 * y * (1.0 - y / (self.delta * EPS)) - 0.5 * x * x
    }

    fn at(&self, (x, y): (f64, f64)) -> Point3<Interval> {
        point(&self.pose, [x, y, self.height((x, y))])
    }

    fn surface(&self) -> Surface<Interval> {
        let (n, c) = self.lean.sin_cos();
        // The height's terms in the chart's `a = u − MID` and `b = v − MID`,
        // where `x = c·a − n·b` and `y = n·a + c·b`.
        let bend = -0.5 / (self.delta * EPS);
        let (la, lb) = (0.5 * n, 0.5 * c);
        let aa = bend * n * n - 0.5 * c * c;
        let ab = 2.0 * bend * n * c + n * c;
        let bb = bend * c * c - 0.5 * n * n;
        let zero: Height = [[0.0; 4]; 4];
        let h = with(zero, (0, 0), MID * (MID * (aa + ab + bb) - la - lb));
        let h = with(h, (1, 0), la - MID * (2.0 * aa + ab));
        let h = with(h, (0, 1), lb - MID * (2.0 * bb + ab));
        let h = with(with(with(h, (2, 0), aa), (1, 1), ab), (0, 2), bb);
        let u = unit();
        let turn = [[c * u, n * u, 0.0], [-n * u, c * u, 0.0], [0.0, 0.0, u]];
        let turn = Mat3::from_cols_array(turn);
        let moved = turn * Vec3::new(-MID, -MID, 0.0);
        wall(&h, &(self.pose * Affine3::from_parts(turn, moved)))
    }
}

fn the_ball(pose: &Affine3<f64>) -> Surface<Interval> {
    Surface::Sphere {
        frame: geom::Frame::new(
            point(pose, UNDER),
            turned(pose, Vec3::unit_y()),
            turned(pose, Vec3::unit_z()),
        ),
        radius: geom::Radius::fixture(at(unit()), geom_core::Tol::witness()),
    }
}

/// Edge `n` between the vertices `ends`, on `curve` over `(0, to)`, `used` its
/// use.
fn rim(n: u64, ends: [u64; 2], (curve, to): (geom::Curve3<Interval>, f64), used: Use) -> Rim {
    Rim {
        key: key(n),
        arc: Some(run_edge((curve, (at(0.0), at(to))))),
        ends: ends.map(key),
        uses: vec![used],
        ..Rim::bare()
    }
}

/// `E`, edge 1 from vertex 1 to vertex 2.
fn equator(pose: &Affine3<f64>, used: Use) -> Rim {
    let [y, z] = [Vec3::unit_y(), Vec3::unit_z()].map(|v| turned(pose, v));
    let size = geom_core::Size::fixture(at(unit()));
    let circle = geom::Curve3::circle(point(pose, UNDER), y, size, z);
    rim(1, [1, 2], (circle, LONG), used)
}

/// The boundary of `edges`, each vertex at the first end told of it.
fn boundary(sense: geom_brep::FaceSense, edges: Vec<Rim>, extent: (f64, f64)) -> Boundary {
    let mut vertices = std::collections::BTreeMap::new();
    for e in &edges {
        let (curve, span) = e.over().expect("an arc");
        for (v, t) in [(e.ends[0], span.0), (e.ends[1], span.1)] {
            vertices.entry(v).or_insert_with(|| curve.eval(t));
        }
    }
    Boundary {
        sense,
        edges,
        vertices,
        extent: Some([extent; 2]),
        ..Boundary::default()
    }
    .with_tier_3_read()
}

/// The chord over `(0, to)` between two of `wall`'s chart points, read by its
/// enclosures alone.
fn chord(wall: &Wall, ends: [(f64, f64); 2], to: f64, plus: bool) -> Use {
    let knots = KnotVector::clamped(vec![0.0, 0.0, to, to], 1).unwrap();
    let ends = ends
        .map(|p| wall.chart(p))
        .map(|(u, v)| Point2::new(at(u), at(v)));
    let knots = Knots::from(knots).fixture_at(at);
    let line = geom::NurbsCurve2::new(knots, ends.to_vec(), vec![at(1.0); 2]).unwrap();
    let row = geom_brep::Pcurve::General(std::sync::Arc::new(line));
    Use {
        plus,
        image: None,
        iso: None,
        curve: ChartCurve::of(row, (0.0, to), false),
    }
}

/// Edge `n` of the wall alone, straight in its chart from `p` to `q`, its loop
/// running it backward.
fn own_edge(wall: &Wall, n: u64, ends: [u64; 2], [p, q]: [(f64, f64); 2]) -> Rim {
    let mid = wall.at((f64::midpoint(p.0, q.0), f64::midpoint(p.1, q.1)));
    let (a, b) = (wall.at(p), wall.at(q));
    // The wall is quadratic along a chord, and so is its curve in space.
    let pulled = mid + (mid - (a + (b - a) * at(0.5)));
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let knots = Knots::from(knots).fixture_at(at);
    let curve = geom::NurbsCurve3::new(knots, vec![a, pulled, b], vec![at(1.0); 3]).unwrap();
    let curve = geom::Curve3::Nurbs(std::sync::Arc::new(curve));
    rim(n, ends, (curve, 1.0), chord(wall, [p, q], 1.0, false))
}

/// `E` on the wall, and then `more` of its edges.
fn on_the_wall(wall: &Wall, more: Vec<Rim>) -> Boundary {
    let e = equator(
        &wall.pose,
        chord(wall, [(0.0, 0.0), (LONG, 0.0)], LONG, true),
    );
    let edges = core::iter::once(e).chain(more).collect();
    boundary(geom_brep::FaceSense::ALONG, edges, (0.0, 1.0))
}

/// A stretch of the ball's equator (`held` `V`) or of the meridian through `E`'s
/// start, as a coordinate line of its chart.
fn iso(held: Axis, plus: bool) -> Use {
    let far = match held {
        Axis::V => (LONG, 0.0),
        Axis::U => (0.0, LONG),
    };
    Use {
        plus,
        image: Some([(0.0, 0.0), far].map(|(u, v)| Point2::new(at(u), at(v)))),
        iso: Some(Iso {
            held,
            at: at(0.0),
            full: false,
        }),
        curve: None,
    }
}

/// `E` on the ball, and with `corner` the meridian up from `E`'s start, edge 3 to
/// vertex 3: the ball's face is then the quarter between the two.
fn on_the_ball(pose: &Affine3<f64>, corner: bool) -> Boundary {
    let mut edges = vec![equator(pose, iso(Axis::V, false))];
    if corner {
        let [x, z] = [-Vec3::unit_x(), Vec3::unit_z()].map(|v| turned(pose, v));
        let size = geom_core::Size::fixture(at(unit()));
        let up = geom::Curve3::circle(point(pose, UNDER), x, size, z);
        edges.push(rim(3, [1, 3], (up, LONG), iso(Axis::U, true)));
    }
    boundary(geom_brep::FaceSense::AGAINST, edges, (-1.0, 1.0))
}

/// `f` of the piece of face `n` over `u × v`.
fn with_piece<T>(
    (surface, boundary): (&Surface<Interval>, &Boundary),
    n: u64,
    (u, v): ((f64, f64), (f64, f64)),
    f: impl FnOnce(&Piece<'_>) -> T,
) -> T {
    let ball = chart_ball(surface, u, v);
    let local = Local::of(boundary, ball, band());
    let face: FaceKey = key(n);
    f(&Piece {
        toward: None,
        face,
        surface,
        whole: false,
        boundary,
        u,
        v,
        local: &local,
        ball,
    })
}

/// What `wall`, with the edges `more`, comes to against the ball in the two cells:
/// whether it is read leaving the ball's carrier, and whether the pair is
/// certified, each way round. `None` for the first where the wall is not presented.
fn asked(
    (wall, more): (&Wall, Vec<Rim>),
    ours: ((f64, f64), (f64, f64)),
    theirs: ((f64, f64), (f64, f64)),
    vertices: &[u64],
) -> (Option<bool>, [bool; 2]) {
    let corner = !vertices.is_empty();
    let (surface, ball) = (wall.surface(), the_ball(&wall.pose));
    let (b, c) = (on_the_wall(wall, more), on_the_ball(&wall.pose, corner));
    let near = Near {
        edges: vec![(0, 0)],
        vertices: vertices.iter().map(|v| key(*v)).collect(),
    };
    with_piece((&surface, &b), 1, ours, |x| {
        with_piece((&ball, &c), 2, theirs, |y| {
            let psi = Psi::Carrier(implicit_of(y, band()).expect("a sphere's carrier"));
            let unposed = FacePoses::default();
            let poses = Poses::none(&unposed);
            let read = present(x, &[0], &near.vertices, band(), &poses)
                .ok()
                .map(|px| {
                    let pieces = px.pieces();
                    assert!(!pieces.is_empty(), "the wall is in its cell");
                    let read = |p: &&Presented<'_>| departs(&psi, p, &b, band()).is_some();
                    pieces.iter().all(read)
                });
            let holds =
                |a, b| matches!(certify_pair(a, b, &near, band()), Outcome::Certified { .. });
            (read, [holds(x, y), holds(y, x)])
        })
    })
}

/// Both cells `reach` ε across from `E`, off its ends, the wall turning back at
/// `delta` ε.
fn off_the_ends(pose: Affine3<f64>, delta: f64, reach: f64) -> (Option<bool>, [bool; 2]) {
    let h = reach * EPS;
    let along = (MID + ALONG.0, MID + ALONG.1);
    let wall = Wall::square(delta, pose);
    asked(
        (&wall, Vec::new()),
        (along, (MID, MID + h)),
        (ALONG, (0.0, h)),
        &[],
    )
}

/// How far the wall stands above the ball at `(x, y)`, in ε.
fn above(wall: &Wall, (x, y): (f64, f64)) -> f64 {
    let z = wall.height((x, y));
    ((x * x + y * y + (z + 1.0) * (z + 1.0)).sqrt() - 1.0) / EPS
}

/// **A ball the wall crosses past ε beside their edge is certified by neither
/// order**, and the wall is not read leaving its carrier. Over the part of the
/// same cells short of where the wall turns, both are. Red if the wall's rate
/// across is read at the edge and not over the cell.
#[test]
fn a_ball_the_wall_crosses_beside_their_edge_is_not_certified() {
    for delta in [3.0, 10.0, 100.0, 1000.0] {
        let x = f64::midpoint(ALONG.0, ALONG.1);
        let over = |y: f64| above(&Wall::square(delta, poses()[0]), (x, y * delta * EPS));
        assert!(
            over(0.5) > 0.1 * delta && -over(2.0) > 0.9 * delta,
            "turning back at {delta} ε, the wall is {:.1} ε into the ball",
            -over(2.0)
        );
        for pose in poses() {
            assert_eq!(
                off_the_ends(pose, delta, 2.0 * delta),
                (Some(false), [false; 2]),
                "crossed {delta} ε off the edge, {pose:?}"
            );
            assert_eq!(
                off_the_ends(pose, delta, 0.25 * delta),
                (Some(true), [true; 2]),
                "short of the crossing, {delta} ε off the edge, {pose:?}"
            );
        }
    }
}

/// **Nor is one it crosses where the wall's cell would be folded back past its
/// next edge** ([`super::super::graph_read`]). The wall's next edge runs a degree
/// short of `E` continued and leaves the cell by the side the vertex is on, so
/// all of the cell is face, and the ball crosses it there. It is stored from the
/// vertex, and from a rounding and up to 0.95 ε off it, eight ways round: from
/// outside the cell it may meet the cell nowhere.
///
/// Red if the fold-back does not ask that the next edge is off the cell's near
/// side: the wall is then read leaving the ball along the little that is left. Of
/// the 40 as written, 12 are not presented with that asked or not.
#[test]
fn a_ball_the_wall_crosses_past_a_next_edge_off_the_vertex_is_not_certified() {
    let h = 36.0 * EPS;
    let wall = Wall {
        delta: 20.0,
        lean: -77.0_f64.to_radians(),
        pose: poses()[0],
    };
    // Both faces run over this point, clear of their edges and of the cells'
    // sides, and the wall is in the ball there.
    let met = (4.0 * EPS, 27.0 * EPS);
    let (u, v) = wall.chart(met);
    let cell = ((MID - h, MID), (MID, MID + 0.8 * h));
    let deep = -above(&wall, met);
    assert!(deep > 4.0, "the wall is {deep:.1} ε into the ball");
    assert!(MID - u > 3.0 * EPS && u - cell.0.0 > 3.0 * EPS, "at {u}");
    assert!(v - MID > 3.0 * EPS && cell.1.1 - v > 3.0 * EPS, "at {v}");
    let (n, c) = 1.0_f64.to_radians().sin_cos();
    let on = |t: f64| (-c * t, n * t);
    let (near, far) = (on(60.0 * EPS), on(0.1));
    let mut wrong = Vec::new();
    for (pose, off) in poses()
        .into_iter()
        .flat_map(|pose| OFF.map(|off| (pose, off)))
    {
        let wall = Wall { pose, ..wall };
        for turn in 0..8 {
            let (n, c) = (f64::from(turn) * core::f64::consts::FRAC_PI_4).sin_cos();
            let more = vec![
                own_edge(&wall, 11, [1, 11], [(off * c, off * n), near]),
                own_edge(&wall, 12, [11, 12], [near, far]),
            ];
            let got = asked((&wall, more), cell, ((-h, h), (-h, h)), &[1]);
            if got.0 == Some(true) || got.1 != [false; 2] {
                wrong.push((pose, off / EPS, turn, got));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of 80: {wrong:?}", wrong.len());
}
