//! **A plane's corner over a turned axis** ([`super`]): the plane `z = 0`
//! with a corner at the origin, a straight spline edge coming in up the
//! chart's second axis and a line going out along its first, and the face
//! round the outside of them.

use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real as _, Vec3};

use super::super::margin_rows::{band, key};
use super::super::{
    Axis, Boundary, Curved, FaceKey, IMAGES_DERIVED, Local, Map, Piece, Presentation, Presented,
    Rim, Surface, Unpresented, Use, Zero, at, chart_ball, mid, present_plane, run_edge,
};
use super::{Turn, over};

/// The plane `z = 0`, its chart's first axis at `turn` from `x`.
fn floor(turn: f64) -> Surface<Interval> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(at(0.0), at(0.0), at(1.0)),
            Vec3::new(at(turn.cos()), at(turn.sin()), at(0.0)),
        ),
    }
}

fn point([x, y]: [f64; 2]) -> Point3<Interval> {
    Point3::new(at(x), at(y), at(0.0))
}

/// The straight edge `n` from `p` to `q`, a line or a cubic net.
fn straight(n: u64, ends: [u64; 2], [p, q]: [[f64; 2]; 2], spline: bool) -> Rim {
    let along = |t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
    let carrier = if spline {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let points = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].map(|t| point(along(t)));
        geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                Knots::from(knots).fixture_at(Interval::from_f64),
                points.to_vec(),
                vec![at(1.0); 4],
            )
            .unwrap(),
        ))
    } else {
        geom::Curve3::Line(geom::Line::chord(point(p), point(q)).0)
    };
    let length = (q[0] - p[0]).hypot(q[1] - p[1]);
    let end = if spline { 1.0 } else { length };
    Rim {
        key: key(n),
        arc: Some(run_edge((carrier, (at(0.0), at(end))))),
        ends: ends.map(key),
        uses: vec![Use {
            plus: true,
            image: None,
            iso: None,
            curve: None,
        }],
        ..Rim::bare()
    }
}

/// The corner's face: its spline edge 1 from vertex 2 up to vertex 1, its
/// line edge 2 on from there to vertex 3, and `more` edges.
fn corner(more: Vec<Rim>) -> Boundary {
    let mut edges = vec![
        straight(1, [2, 1], [[0.0, -1.0], [0.0, 0.0]], true),
        straight(2, [1, 3], [[0.0, 0.0], [1.0, 0.0]], false),
    ];
    edges.extend(more);
    let vertices = edges
        .iter()
        .flat_map(|e| {
            let (c, span) = e.over().unwrap();
            [(e.ends[0], c.eval(span.0)), (e.ends[1], c.eval(span.1))]
        })
        .collect();
    Boundary {
        sense: geom_brep::FaceSense::ALONG,
        edges,
        vertices,
        ..Boundary::default()
    }
    .with_tier_3_read()
}

/// A chart rectangle.
type Cell = ((f64, f64), (f64, f64));

/// A cell about the corner, reaching no two ways from it as far.
const ABOUT: Cell = ((-0.1, 0.06), (-0.08, 0.12));

/// The face's part of the cell `(u, v)`, on a chart turned by `turn`, the
/// spline edge shared; handed to `read`.
fn presented<R>(
    b: &Boundary,
    turn: f64,
    (u, v): Cell,
    read: impl FnOnce(Result<&Presented<'_>, &Unpresented>) -> R,
) -> R {
    let surface = floor(turn);
    let ball = chart_ball(&surface, u, v);
    let local = Local::of(b, ball, band());
    let piece = Piece {
        toward: None,
        face: FaceKey::default(),
        surface: &surface,
        whole: false,
        boundary: b,
        u,
        v,
        local: &local,
        ball,
    };
    match &present_plane(&piece, &[0], &[key(1)], band()) {
        Ok(Presentation::Of(p)) => read(Ok(p)),
        Ok(_) => panic!("one piece"),
        Err(e) => read(Err(e)),
    }
}

/// The plane's point `(x, y)` in `p`'s coordinates.
fn within(p: &Presented<'_>, [x, y]: [f64; 2]) -> bool {
    let Map::Affine { o, a, b } = p.map else {
        panic!("over a turned axis");
    };
    let (o, a, b) = (o.map(mid), a.map(mid), b.map(mid));
    let det = a[0] * b[1] - a[1] * b[0];
    let w = [x - o[0], y - o[1]];
    let at = [
        (w[0] * b[1] - w[1] * b[0]) / det,
        (a[0] * w[1] - a[1] * w[0]) / det,
    ];
    let slack = 1e-12;
    (p.x.0 - slack..=p.x.1 + slack).contains(&at[0])
        && (p.y.0 - slack..=p.y.1 + slack).contains(&at[1])
}

/// **`p` is the corner's part of [`ABOUT`]**: along the shared edge and on
/// along the line, the whole cell in its rectangle, and the face above their
/// graph, which stands `−|x|` over the axis between the edges.
fn is_the_corner(p: &Presented<'_>, what: &str) {
    let Zero::Curve(side, c) = &p.zero else {
        panic!("{what}, a curved side: {:?}", p.zero);
    };
    assert_eq!(c.along.edges, vec![key(1)], "{what}, along the shared edge");
    assert_eq!(
        c.run.map(|r| r.edge),
        Some(key(2)),
        "{what}, on along the line"
    );
    let ((u0, u1), (v0, v1)) = ABOUT;
    for x in [u0, 0.0, u1] {
        for y in [v0, 0.0, v1] {
            assert!(within(p, [x, y]), "{what}, the cell's ({x}, {y})");
        }
    }
    // The way across the side into the rectangle, on the plane: into the
    // face, whose middle direction is up and to the left.
    let Map::Affine { a, b, .. } = p.map else {
        panic!("{what}, over a turned axis");
    };
    let across = match side.axis() {
        Axis::U => a,
        Axis::V => b,
    };
    let into: f64 = (*side).into();
    let [x, y] = across.map(|w| mid(w) * into);
    assert!(y - x > 0.0, "{what}, the face's side: ({x}, {y})");
}

/// The curve `p`'s zero is.
fn curve<'p>(p: &'p Presented<'_>) -> &'p Curved {
    let Zero::Curve(_, c) = &p.zero else {
        panic!("a curved side: {:?}", p.zero);
    };
    c
}

/// **A corner square to the chart is read over an axis between its edges**:
/// the shared edge its zero, run on along the line, the whole cell in the
/// rectangle, and the face on its own side. Red if the turned chart is not
/// asked, its rectangle is not mapped back, or the face's side is lost.
#[test]
fn a_corner_along_both_axes_is_read_over_a_turned_one() {
    presented(&corner(Vec::new()), 0.0, ABOUT, |read| {
        is_the_corner(read.expect("presented"), "the corner");
    });
}

/// **A corner a chart axis reads is read as before**: the chart at 0.3 from
/// the edges, over which both advance along one axis. Red if the turned
/// chart is asked first.
#[test]
fn a_corner_the_chart_reads_is_not_turned() {
    presented(&corner(Vec::new()), 0.3, ABOUT, |read| {
        let p = read.expect("presented");
        assert!(matches!(p.map, Map::Chart), "in the stored chart");
        assert!(curve(p).run.is_some(), "as one run");
    });
}

/// **The turned rectangle's own boundary is read, and not the cell's**: a
/// cell down and to the right of the corner, whose turned rectangle reaches
/// farther to the left, and an edge at `x = −0.06` that only the rectangle
/// reaches. With no such edge the corner is read; with it nothing is
/// presented that holds a point past it. Red if the cell's edges in reach are
/// taken for the rectangle's.
#[test]
fn an_edge_the_turned_rectangle_reaches_is_not_missed() {
    let cell = ((-0.02, 0.1), (-0.1, 0.02));
    let past = [-0.07, -0.04];
    presented(&corner(Vec::new()), 0.0, cell, |read| {
        assert!(within(read.expect("presented"), past), "the control");
    });
    let edge = straight(4, [4, 5], [[-0.06, 1.0], [-0.06, -1.0]], false);
    presented(&corner(vec![edge]), 0.0, cell, |read| {
        assert!(
            read.is_err() || !within(read.unwrap(), past),
            "the rectangle holds a point past an edge it was not read against"
        );
    });
}

/// **The body's readings of an edge's ends in the stored chart are not taken
/// for the turned one's** ([`Rim::pair_chart`]): with them held, the corner
/// is read as without. Red if they are carried into the turned chart, where
/// they name other points.
#[test]
fn the_stored_charts_readings_do_not_carry_into_the_turned_one() {
    let mut b = corner(Vec::new());
    b.edges[1].pair_chart = [
        [Some(at(0.0)), Some(at(0.0))],
        [Some(at(1.0)), Some(at(0.0))],
    ];
    presented(&b, 0.0, ABOUT, |read| {
        let p = read.expect("presented");
        assert_eq!(curve(p).run.map(|r| r.edge), Some(key(2)));
    });
}

/// **Any axis reads the corner right or not at all**: the turned chart at
/// every fourth degree of the circle, wherever the choice of axis would put
/// it. Where it is read, it is the shared edge run on along the line, and the
/// rectangle holds the whole cell; no axis of the chart's own reads
/// it, and the one chosen does. Red if the reading trusts the axis it is
/// handed, or maps back by another.
#[test]
fn any_axis_reads_the_corner_right_or_not_at_all() {
    let b = corner(Vec::new());
    let surface = floor(0.0);
    let (u, v) = ABOUT;
    let ball = chart_ball(&surface, u, v);
    let local = Local::of(&b, ball, band());
    let piece = Piece {
        toward: None,
        face: FaceKey::default(),
        surface: &surface,
        whole: false,
        boundary: &b,
        u,
        v,
        local: &local,
        ball,
    };
    let mut read = Vec::new();
    for degrees in (0..360).step_by(4) {
        let angle = f64::from(degrees).to_radians();
        // A corner's images are kept for one chart: each turn asks its own.
        let fresh = b.clone();
        let piece = Piece {
            boundary: &fresh,
            ..piece
        };
        let turn = Turn::along(angle.cos(), angle.sin());
        let got = over(&piece, (key(1), turn), &[0], &[key(1)], band());
        let Ok(Presentation::Of(p)) = got else {
            assert!(got.is_err(), "one piece");
            continue;
        };
        read.push(degrees);
        is_the_corner(&p, &format!("at {degrees}°"));
    }
    assert!(read.contains(&44), "the axis between the edges: {read:?}");
    assert!(
        read.iter().all(|d| d % 90 != 0),
        "an axis of the chart's own: {read:?}"
    );
}

/// **`p`, read over a turned axis, against the face's own points**. `on_face`
/// says of a point of the plane whether it is the face's, `None` too near an
/// edge to say, and `placed` puts the chart's points on the plane. Along every
/// column of the rectangle, walked inward from the side its zero is on, the
/// points are off the face and then on it, one change and no more; and every
/// point of the face in `cell` is in the rectangle.
pub(in crate::injective) fn holds_the_faces_points(
    p: &Presented<'_>,
    (u, v): Cell,
    placed: impl Fn([f64; 2]) -> [f64; 2],
    on_face: impl Fn([f64; 2]) -> Option<bool>,
    what: &str,
) {
    const STEPS: u32 = 24;
    let Map::Affine { o, a, b } = p.map else {
        panic!("{what}: over a turned axis");
    };
    let Zero::Curve(side, _) = &p.zero else {
        panic!("{what}: {:?}", p.zero);
    };
    let share = |(lo, hi): (f64, f64), k: u32| lo + (hi - lo) * f64::from(k) / f64::from(STEPS);
    let into: f64 = (*side).into();
    for i in 0..=STEPS {
        let mut was = false;
        for j in 0..=STEPS {
            let j = if into > 0.0 { j } else { STEPS - j };
            let [x, y] = match side.axis() {
                Axis::U => [share(p.x, j), share(p.y, i)],
                Axis::V => [share(p.x, i), share(p.y, j)],
            };
            let chart = [0, 1].map(|k| mid(o[k]) + mid(a[k]) * x + mid(b[k]) * y);
            let Some(now) = on_face(placed(chart)) else {
                continue;
            };
            assert!(now || !was, "{what}: off the face again at {chart:?}");
            was = now;
        }
    }
    for i in 0..=STEPS {
        for j in 0..=STEPS {
            let at = [share(u, i), share(v, j)];
            assert!(
                on_face(placed(at)) != Some(true) || within(p, at),
                "{what}: the face's point {at:?} is left out"
            );
        }
    }
}

/// An arc of radius 1 of edge 1, from vertex 2 half a radian on to vertex 1 at
/// the origin, arriving along `+y`, its centre to its left (`bend = 1`) or its
/// right (`bend = −1`).
fn arriving(bend: f64) -> Rim {
    let start = 0.5_f64;
    let circle = geom::Curve3::circle(
        point([-bend, 0.0]),
        Vec3::new(at(0.0), at(0.0), at(bend)),
        geom_core::Size::fixture(at(1.0)),
        Vec3::new(at(bend * start.cos()), at(-start.sin()), at(0.0)),
    );
    Rim {
        arc: Some(run_edge((circle, (at(0.0), at(start))))),
        ..straight(1, [2, 1], [[0.0, -1.0], [0.0, 0.0]], false)
    }
}

/// **Whatever the corner's angle, a turned reading holds the face and
/// nothing else**, against the face's own points. An arc bending either way
/// comes in to the vertex and a line goes on from it, the face on their left
/// at every 20° from 190° to 350°, each in six charts 60° apart, which start 15°
/// on from the last case's. Along every column of the rectangle, walked inward
/// from the side that holds the corner's edges, the points are off the face and
/// then on it, one change and no more; and every point of the face in the cell
/// is in the rectangle. Red if the face's side, the graph or the map back is
/// wrong at any of them.
#[test]
fn a_turned_reading_holds_the_faces_own_points_at_every_angle() {
    let cell = |c: f64| (c - 0.02, c + 0.02);
    let (mut turned, mut first) = (0, 0);
    for bend in [1.0, -1.0] {
        for interior in (190..=350).step_by(20) {
            first = (first + 15) % 60;
            // The line leaves to the right of the arc's way in by the angle
            // past a half turn.
            let way = (90.0 - (f64::from(interior) - 180.0)).to_radians();
            let line = [way.cos(), way.sin()];
            let mut b = corner(Vec::new());
            b.edges = vec![
                arriving(bend),
                straight(2, [1, 3], [[0.0, 0.0], line], false),
            ];
            b.vertices = b
                .edges
                .iter()
                .flat_map(|e| {
                    let (c, span) = e.over().unwrap();
                    [(e.ends[0], c.eval(span.0)), (e.ends[1], c.eval(span.1))]
                })
                .collect();
            let b = b.with_tier_3_read();
            // The face is all but the wedge to the right of both.
            let on_face = |[x, y]: [f64; 2]| {
                let inside = (x + bend).hypot(y) < 1.0;
                let right_of_arc = inside != (bend > 0.0);
                let right_of_line = line[0] * y - line[1] * x < 0.0;
                Some(!(right_of_arc && right_of_line))
            };
            for degrees in (first..360).step_by(60) {
                let angle = f64::from(degrees).to_radians();
                let (c, sn) = (angle.cos(), angle.sin());
                // The chart's point on the plane.
                let placed = |[u, v]: [f64; 2]| [u * c - v * sn, u * sn + v * c];
                let what = format!("bend {bend}, {interior}°, chart at {degrees}°");
                presented(&b, angle, (cell(0.0), cell(0.0)), |read| {
                    let Ok(p) = read else {
                        return;
                    };
                    if !matches!(p.map, Map::Affine { .. }) {
                        return;
                    }
                    turned += 1;
                    holds_the_faces_points(p, (cell(0.0), cell(0.0)), placed, on_face, &what);
                });
            }
        }
    }
    println!("{turned} read over a turned axis");
    assert!(turned > 15, "read over a turned axis: {turned}");
}

/// **The turn's rounding is in the enclosures**: a point taken into the
/// turned chart and back is held by what comes back, near the plane's origin
/// and `10⁵` off it, as are the turned axes themselves. Red if the
/// turned axes are taken for the numbers nearest them.
#[test]
fn a_point_turned_and_back_is_enclosed() {
    let turn = Turn::along(0.3, 0.7);
    for axis in [turn.c, turn.s] {
        assert!(axis.lo() < axis.hi(), "the axis is enclosed, not rounded");
    }
    for far in [1.0, 1e5] {
        for w in [[0.1 * far, -0.7 * far], [far / 3.0, far / 7.0]] {
            let back = turn.back(turn.onto(w.map(at)));
            for (x, held) in w.into_iter().zip(back) {
                let (lo, hi) = (held.lo(), held.hi());
                assert!(lo <= x && x <= hi, "{x} in [{lo}, {hi}]");
            }
        }
    }
}

/// **A corner the turn's rounding would decide is not read**: `10⁵` metres
/// from the plane's origin the turned chart places the vertex only to within
/// some `10⁻¹¹`, past the least `ε`, where the corner refuses; at a coarser
/// `ε` it is read. Red if the turn is granted a rounding of its own.
#[test]
fn a_corner_the_turns_rounding_would_decide_is_not_read() {
    let far = 1e5;
    let shift = |[x, y]: [f64; 2]| [x + far, y + far];
    let mut b = Boundary {
        sense: geom_brep::FaceSense::ALONG,
        ..Boundary::default()
    };
    b.edges = vec![
        straight(1, [2, 1], [shift([0.0, -1.0]), shift([0.0, 0.0])], true),
        straight(2, [1, 3], [shift([0.0, 0.0]), shift([1.0, 0.0])], false),
    ];
    b.vertices = [(2, [0.0, -1.0]), (1, [0.0, 0.0]), (3, [1.0, 0.0])]
        .into_iter()
        .map(|(n, p)| (key(n), point(shift(p))))
        .collect();
    let b = b.with_tier_3_read();
    let surface = floor(0.0);
    let (u, v) = ((far - 0.1, far + 0.1), (far - 0.1, far + 0.1));
    let ball = chart_ball(&surface, u, v);
    let local = Local::of(&b, ball, band());
    let piece = Piece {
        toward: None,
        face: FaceKey::default(),
        surface: &surface,
        whole: false,
        boundary: &b,
        u,
        v,
        local: &local,
        ball,
    };
    let read = present_plane(&piece, &[0], &[key(1)], band()).is_ok();
    assert_eq!(read, band().zero() > 1e-10, "at ε = {:e}", band().zero());
}

/// **An edge's image in the turned chart is derived once for its corner**,
/// however many cells ask, and beside its image in the stored chart. Red if
/// each cell derives its own.
#[test]
fn a_corners_turned_images_are_derived_once() {
    let b = corner(Vec::new());
    let before = IMAGES_DERIVED.get();
    for _ in 0..3 {
        presented(&b, 0.0, ABOUT, |read| assert!(read.is_ok()));
    }
    assert_eq!(IMAGES_DERIVED.get() - before, 2, "one a chart");
}
