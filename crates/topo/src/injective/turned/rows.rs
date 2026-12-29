//! **A plane's corner over a turned axis** ([`super`]): the plane `z = 0`
//! with a corner at the origin, a straight spline edge coming in up the
//! chart's second axis and a line going out along its first, and the face
//! round the outside of them.

use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real as _, Vec3};

use super::super::margin_rows::{band, key};
use super::super::{
    Axis, Boundary, Curved, FaceKey, Local, Map, Piece, Presentation, Presented, Rim, Surface,
    Unpresented, Use, Zero, at, chart_ball, mid, present_plane, run_edge,
};
use super::{Shares, Stuck, Turn, Turned, over, plane_frame};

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

/// `p`'s map onto the stored chart: the image of its zero, and its two axes.
fn axes(p: &Presented<'_>) -> ([Interval; 2], [Interval; 2], [Interval; 2]) {
    match p.map {
        Map::Chart => ([at(0.0); 2], [at(1.0), at(0.0)], [at(0.0), at(1.0)]),
        Map::Affine { o, a, b } => (o, a, b),
    }
}

/// Whether the stored chart's point `(x, y)` is in `p`'s rectangle.
fn within(p: &Presented<'_>, [x, y]: [f64; 2]) -> bool {
    let (o, a, b) = axes(p);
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
    assert!(p.corner, "{what}, read through a corner");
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
    let frame = plane_frame(&surface).expect("a plane");
    let mut read = Vec::new();
    for degrees in (0..360).step_by(4) {
        let angle = f64::from(degrees).to_radians();
        let turned = Turned::by(frame, &b, Turn::along(angle.cos(), angle.sin()));
        let shares = Shares {
            edges: &[0],
            vertices: &[key(1)],
        };
        let got = over(&piece, &turned, shares, band());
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

/// **`p`, read over any axis, against the face's own points**. `on_face`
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
    let (o, a, b) = axes(p);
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
/// comes in to the vertex and a line goes on from it, the face on their left over
/// 270° to 330°, on charts that neither of whose own axes reads it: each is read
/// over a turned one. Along every column of the rectangle, walked inward from the
/// side that holds the corner's edges, the points are off the face and then on
/// it, one change and no more; and every point of the face in the cell is in the
/// rectangle. Red if the face's side, the graph or the map back is wrong at any
/// of them, or one is not read.
#[test]
fn a_turned_reading_holds_the_faces_own_points_at_every_angle() {
    let cell = ((-0.02, 0.02), (-0.02, 0.02));
    for (bend, interior, degrees) in [
        (1.0, 290.0, 90.0),
        (1.0, 310.0, 165.0),
        (1.0, 330.0, 0.0),
        (1.0, 330.0, 120.0),
        (-1.0, 270.0, 270.0),
        (-1.0, 290.0, 345.0),
        (-1.0, 310.0, 60.0),
        (-1.0, 310.0, 180.0),
        (-1.0, 330.0, 75.0),
        (-1.0, 330.0, 255.0),
    ] {
        // The line leaves to the right of the arc's way in by the angle past a
        // half turn.
        let way = (270.0_f64 - interior).to_radians();
        let line = [way.cos(), way.sin()];
        let b = bounded(vec![
            arriving(bend),
            straight(2, [1, 3], [[0.0, 0.0], line], false),
        ]);
        // The face is all but the wedge to the right of both.
        let on_face = |[x, y]: [f64; 2]| {
            let inside = (x + bend).hypot(y) < 1.0;
            let right_of_arc = inside != (bend > 0.0);
            let right_of_line = line[0] * y - line[1] * x < 0.0;
            Some(!(right_of_arc && right_of_line))
        };
        let (sn, c) = f64::to_radians(degrees).sin_cos();
        // The chart's point on the plane.
        let placed = |[u, v]: [f64; 2]| [u * c - v * sn, u * sn + v * c];
        let what = format!("bend {bend}, {interior}°, chart at {degrees}°");
        presented(&b, degrees.to_radians(), cell, |read| {
            let p = read.expect(&what);
            assert!(matches!(p.map, Map::Affine { .. }), "{what}: turned");
            holds_the_faces_points(p, cell, placed, on_face, &what);
        });
    }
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

/// An arc of radius 1 of edge 2, half a radian on from the vertex at the origin
/// to vertex 3, leaving along `−y` turned `apart` toward `+x`, its centre on
/// that side.
fn leaving(apart: f64) -> Rim {
    let (s, c) = apart.sin_cos();
    let circle = geom::Curve3::circle(
        point([c, s]),
        Vec3::new(at(0.0), at(0.0), at(1.0)),
        geom_core::Size::fixture(at(1.0)),
        Vec3::new(at(-c), at(-s), at(0.0)),
    );
    Rim {
        arc: Some(run_edge((circle, (at(0.0), at(0.5))))),
        ..straight(2, [1, 3], [[0.0, 0.0], [0.0, -1.0]], false)
    }
}

/// A face bounded by `edges`, and by the vertices at their ends.
fn bounded(edges: Vec<Rim>) -> Boundary {
    let vertices = edges
        .iter()
        .flat_map(|e| {
            let (c, span) = e.over().unwrap();
            [(e.ends[0], c.eval(span.0)), (e.ends[1], c.eval(span.1))]
        })
        .collect();
    Boundary {
        edges,
        vertices,
        ..corner(Vec::new())
    }
    .with_tier_3_read()
}

/// **A spike too narrow for its edges' pieces is stuck at once.** Two unit arcs
/// leave the vertex `apart` radians from each other, bending away from each
/// other, and the face is all but the spike between them. A chart's axis 37° off
/// the spike has both arcs run back over its columns, so the stored chart is
/// stuck there at any depth. Over the turned axis an arc that bends more over
/// the piece at the vertex than it leaves the spike's middle by turns back
/// within the piece, and [`Turned::of`] asks that piece whatever the cell. So
/// the stored chart's answer stands, in a wide cell and in a small one alike. A
/// wider spike is read over the turned axis in a cell small enough, and a cell
/// too wide for it is `Local`.
///
/// Red if the wider spike's wide cell is typed stuck, or a narrow one is left to
/// be split.
#[test]
fn a_spike_too_narrow_for_its_edges_pieces_is_stuck_at_once() {
    let turn = -127_f64.to_radians();
    let about = |h: f64| ((-h, h), (-h, h));
    let unread = |apart: f64, h: f64| {
        let b = bounded(vec![arriving(1.0), leaving(apart)]);
        presented(&b, turn, about(h), |read| read.err().cloned())
    };
    for apart in [1e-8, 0.02] {
        for h in [0.02, 1e-5] {
            assert_eq!(
                unread(apart, h),
                Some(Unpresented::Structural(Stuck::at(key(1)))),
                "{apart} apart, a cell {h}"
            );
        }
    }
    assert_eq!(unread(0.1, 0.02), Some(Unpresented::Local(None)));
    let h = 5e-4;
    let (c, s) = (turn.cos(), turn.sin());
    let placed = |[u, v]: [f64; 2]| [u * c - v * s, u * s + v * c];
    let on_face = |[x, y]: [f64; 2]| {
        let in_left = (x + 1.0).hypot(y) < 1.0;
        let in_right = (x - 0.1_f64.cos()).hypot(y - 0.1_f64.sin()) < 1.0;
        Some(y > 0.0 || in_left || in_right)
    };
    let b = bounded(vec![arriving(1.0), leaving(0.1)]);
    presented(&b, turn, about(h), |read| {
        let p = read.expect("a wider spike");
        assert!(matches!(p.map, Map::Affine { .. }), "over a turned axis");
        holds_the_faces_points(p, about(h), placed, on_face, "a wider spike");
    });
}

/// **A vertex that only the turned rectangle reaches is not missed**: the cell
/// of [`an_edge_the_turned_rectangle_reaches_is_not_missed`], and a vertex of no
/// edge where that row has one. Red if the rectangle's own vertices in reach are
/// not read.
#[test]
fn a_vertex_the_turned_rectangle_reaches_is_not_missed() {
    let cell = ((-0.02, 0.1), (-0.1, 0.02));
    let past = [-0.07, -0.04];
    let mut b = corner(Vec::new());
    b.vertices.insert(key(9), point(past));
    presented(&b, 0.0, cell, |read| {
        assert!(
            read.is_err() || !within(read.unwrap(), past),
            "the rectangle holds a vertex it was not read against"
        );
    });
}

/// **A corner that no axis reads stays stuck.** The corner of
/// [`a_corner_along_both_axes_is_read_over_a_turned_one`], both its edges shared:
/// it has a turn, and no chart reads two shared edges at such a corner, so the
/// chart turned for it is stuck there too and the stored chart's answer stands.
/// Red if a turn alone takes *stuck* back.
#[test]
fn a_corner_stuck_in_the_turned_chart_too_stays_stuck() {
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
    let shares = Shares {
        edges: &[0, 1],
        vertices: &[key(1)],
    };
    let frame = plane_frame(&surface).expect("a plane");
    let turned = Turned::of(frame, &b, &[0, 1], key(1), shares, band());
    assert!(turned.is_some(), "the corner has a turn");
    assert_eq!(
        present_plane(&piece, shares.edges, shares.vertices, band()).err(),
        Some(Unpresented::Structural(Stuck::at(key(1))))
    );
}

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        self.of(a.ln(), b.ln()).exp()
    }
}

/// A cubic from the vertex: its control points, `len` long, leaving along `dir`,
/// bent sideways.
fn cubic(dir: f64, len: f64, bend: [f64; 2]) -> [[f64; 2]; 4] {
    let (c, s) = (dir.cos(), dir.sin());
    let p = |k: f64, w: f64| [len * (k * c - w * s), len * (k * s + w * c)];
    [p(0.0, 0.0), p(1.0 / 3.0, 0.0), p(2.0 / 3.0, bend[0]), p(1.0, bend[1])]
}

fn on_cubic(c: &[[f64; 2]; 4], t: f64) -> [f64; 2] {
    let s = 1.0 - t;
    let w = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
    [0, 1].map(|i| (0..4).map(|k| w[k] * c[k][i]).sum())
}

fn spline_edge(n: u64, ends: [u64; 2], c: &[[f64; 2]; 4]) -> Rim {
    let net = geom::NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).expect("knots"),
        c.iter().map(|q| Point3::new(q[0], q[1], 0.0)).collect(),
        vec![1.0; 4],
    )
    .expect("a cubic");
    let net = geom::Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Embed);
    Rim {
        arc: Some(run_edge((net, (at(0.0), at(1.0))))),
        ..straight(n, ends, [c[0], c[3]], false)
    }
}

fn seg_dist(q: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let w = [q[0] - a[0], q[1] - a[1]];
    let l = d[0] * d[0] + d[1] * d[1];
    let t = if l > 0.0 { ((w[0] * d[0] + w[1] * d[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
    (w[0] - t * d[0]).hypot(w[1] - t * d[1])
}

/// **Scratch, not for main: which points of the face a presentation leaves out**,
/// and how deep, in ε. A corner of a long edge (shared) and a short one of 5 to
/// 300 ε, the vertex on or beside the cell's edge. The face is told by a polygon
/// drawn from the control points, and by nothing the reader says. A hole is a point of
/// it in the cell, more than 1.5 ε off its boundary and off the rectangle read.
///
/// - `production`: `present_plane`, over the chart's own axes or a turned one;
/// - `its-axis`: the axis `Turned::of` picks, asked where the chart's own read too;
/// - `any-axis`: an axis at random.
///
/// `PN` draws, `PSEED` the seed, `PAIM` set for angles of 90° to 180° alone (else 3° to
/// 357°), `CAD_TOLERANCE_EPS` the ε. It prints the first three holes of each kind,
/// and the counts, and asserts nothing.
#[test]
fn probe_fold() {
    use std::collections::BTreeMap;
    let eps = band().zero();
    let get = |k: &str, d: u64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (n, seed) = (get("PN", 2000), get("PSEED", 1));
    let aim = std::env::var_os("PAIM").is_some();
    let mut g = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut count = BTreeMap::<String, (u64, f64)>::new();
    let mut said = BTreeMap::<String, u32>::new();
    for _ in 0..n {
        let beta = g.of(0.0, core::f64::consts::TAU);
        let alpha = if aim { g.of(90.0, 180.0) } else { g.of(3.0, 357.0) }.to_radians();
        let short = g.log(5.0, 300.0) * eps;
        let h = g.log(1.5, 150.0) * eps;
        let long = if g.unit() < 0.5 { 1.0 } else { g.log(3.0 * h, 1.0) };
        let mut bends = || {
            let k = if g.unit() < 0.3 { 0.0 } else { g.log(1e-3, 0.6) };
            [g.of(-k, k), g.of(-k, k)]
        };
        let (bs, bl) = (bends(), bends());
        // Whether the short edge leaves the vertex or comes to it.
        let leaves = g.unit() < 0.5;
        let (ds, dl) = if leaves { (beta, beta + alpha) } else { (beta + alpha, beta) };
        let (cs, cl) = (cubic(ds, short, bs), cubic(dl, long, bl));
        let on = |c: &[[f64; 2]; 4], dir: f64, turn: f64| {
            let (e, d) = (c[3], dir + turn);
            [e[0] + 3.0 * d.cos(), e[1] + 3.0 * d.sin()]
        };
        let (ws, wl) = (on(&cs, ds, g.of(-1.0, 1.0)), on(&cl, dl, 0.0));
        // Counter-clockwise: out along `beta`'s, round, and back along the other.
        let path = |c: &[[f64; 2]; 4], w: [f64; 2]| {
            let mut v: Vec<[f64; 2]> = vec![[0.0; 2]];
            // Dense near the vertex, whatever the edge's length.
            let m = 160;
            let first = (0.05 * eps / (c[3][0].hypot(c[3][1]))).min(0.01);
            for k in 0..=m {
                v.push(on_cubic(c, (first.ln() * (1.0 - f64::from(k) / f64::from(m))).exp()));
            }
            v.push(w);
            v
        };
        let (out, back) = if leaves { (path(&cs, ws), path(&cl, wl)) } else { (path(&cl, wl), path(&cs, ws)) };
        let ang = |p: &[f64; 2]| p[1].atan2(p[0]);
        let (a0, mut a1) = (ang(&out[out.len() - 1]), ang(&back[back.len() - 1]));
        while a1 < a0 { a1 += core::f64::consts::TAU; }
        if (a1 - a0 - alpha).abs() > 1.3 { continue; }
        let mut poly = out.clone();
        for k in 0..=24 {
            let t = a0 + (a1 - a0) * f64::from(k) / 24.0;
            poly.push([5.0 * t.cos(), 5.0 * t.sin()]);
        }
        poly.extend(back.iter().skip(1).rev());
        // The two edges and their next cross nowhere.
        let cross = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
        let meet = out.windows(2).skip(1).any(|p| back.windows(2).skip(1).any(|q| {
            cross(p[0], p[1], q[0]) * cross(p[0], p[1], q[1]) < 0.0 && cross(q[0], q[1], p[0]) * cross(q[0], q[1], p[1]) < 0.0
        }));
        if meet { continue; }
        let inside = |q: [f64; 2]| {
            let mut odd = false;
            for i in 0..poly.len() {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (b[0] - a[0]) * (q[1] - a[1]) / (b[1] - a[1]) { odd = !odd; }
            }
            odd
        };
        let dist = |q: [f64; 2]| (0..poly.len()).map(|i| seg_dist(q, poly[i], poly[(i + 1) % poly.len()])).fold(f64::MAX, f64::min);
        let rev = |c: &[[f64; 2]; 4]| [c[3], c[2], c[1], c[0]];
        let edges = if leaves {
            vec![spline_edge(1, [2, 1], &rev(&cl)), spline_edge(2, [1, 3], &cs), straight(3, [3, 4], [cs[3], ws], false), straight(4, [5, 2], [wl, cl[3]], false)]
        } else {
            vec![spline_edge(1, [1, 2], &cl), spline_edge(2, [3, 1], &rev(&cs)), straight(3, [4, 3], [ws, cs[3]], false), straight(4, [2, 5], [cl[3], wl], false)]
        };
        let b = bounded(edges);
        let mut side = |h: f64| match (g.unit() * 5.0) as u32 { 0 | 1 => 0.0, 2 => g.of(0.0, 0.3) * eps, 3 => g.of(0.0, 0.05) * h, _ => g.of(0.0, 1.0) * h };
        let (s0, s1) = (side(h), side(h));
        let (hu, hv) = (h * g.log(0.3, 1.0), h * g.log(0.3, 1.0));
        let u = if g.unit() < 0.5 { (-hu, s0) } else { (-s0, hu) };
        let v = if g.unit() < 0.5 { (-hv, s1) } else { (-s1, hv) };
        let surface = floor(0.0);
        let ball = chart_ball(&surface, u, v);
        let local = Local::of(&b, ball, band());
        let piece = Piece { toward: None, face: FaceKey::default(), surface: &surface, whole: false, boundary: &b, u, v, local: &local, ball };
        let Some(shared) = b.edges.iter().position(|r| r.key == key(1)) else { continue };
        let Some(next) = b.edges.iter().position(|r| r.key == key(2)) else { continue };
        let (shared_e, shared_v) = ([shared], [key(1)]);
        let shares = Shares { edges: &shared_e, vertices: &shared_v };
        let frame = plane_frame(&surface).expect("a plane");
        let any = g.of(0.0, core::f64::consts::TAU);
        let mut tell = |mode: &str, got: Result<Presentation<'_>, Unpresented>| {
            let pieces = match &got { Ok(p) => p.pieces(), Err(_) => { count.entry(format!("{mode} refused")).or_default().0 += 1; return; } };
            let (mut deep, mut worst) = (0.0f64, [0.0; 2]);
            for i in 0..=16 { for j in 0..=16 {
                let q = [u.0 + (u.1 - u.0) * f64::from(i) / 16.0, v.0 + (v.1 - v.0) * f64::from(j) / 16.0];
                if !inside(q) || pieces.iter().any(|p| within(p, q)) { continue; }
                let off = pieces.iter().map(|p| {
                    let (o, a, b) = axes(p);
                    let w = [q[0] - mid(o[0]), q[1] - mid(o[1])];
                    let x = w[0] * mid(a[0]) + w[1] * mid(a[1]);
                    let y = w[0] * mid(b[0]) + w[1] * mid(b[1]);
                    (p.x.0 - x).max(x - p.x.1).max(0.0).hypot((p.y.0 - y).max(y - p.y.1).max(0.0))
                }).fold(f64::MAX, f64::min);
                let d = off.min(dist(q)) / eps;
                if d > deep { deep = d; worst = q; }
            } }
            let p = pieces[0];
            let kind = match &p.zero {
                Zero::Curve(_, c) if c.run.is_none() && c.past.is_none() => "fold",
                Zero::Curve(_, c) if c.run.is_some() => "run",
                Zero::Curve(..) => "curve",
                _ => "other",
            };
            let turned = matches!(p.map, Map::Affine { .. });
            let k = format!("{mode} {} {kind}", if turned { "turned" } else { "chart" });
            let e = count.entry(k.clone()).or_default();
            e.0 += 1; e.1 = e.1.max(deep);
            if deep > 1.5 {
                count.entry(format!("{k} HOLE")).or_default().0 += 1;
                let s = said.entry(k.clone()).or_default();
                *s += 1;
                if *s <= 3 { eprintln!("HIT {k} depth={deep:.1} alpha={:.2} short={:.1} long={:.1} h={:.1} bs={bs:.3?} at {:.1?}", alpha.to_degrees(), short / eps, long / eps, h / eps, worst.map(|x| x / eps)); }
            }
        };
        tell("production", present_plane(&piece, &shared_e, &shared_v, band()));
        if let Some(t) = Turned::of(frame, &b, &[shared, next], key(1), shares, band()) {
            tell("its-axis", over(&piece, &t, shares, band()));
        }
        let t = Turned::by(frame, &b, Turn::along(any.cos(), any.sin()));
        tell("any-axis", over(&piece, &t, shares, band()));
    }
    for (k, (c, d)) in &count { eprintln!("COUNT {k}: {c} deepest {d:.2}"); }
}
