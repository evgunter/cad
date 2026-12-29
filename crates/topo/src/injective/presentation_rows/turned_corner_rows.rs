//! **The plane corners that neither axis of the chart reads, against the
//! face's own points**: each corner that a row beside this one reads over a
//! turned axis, drawn. What is presented there is the face's part of the cell,
//! whole, and nothing else in the rectangle
//! ([`turned::rows::holds_the_faces_points`]): no reading's word is taken for
//! it.

use super::super::turned::rows::{holds_the_faces_points, is_a_turn, leaves_out_no_point};
use super::*;

/// Whether `q` is to the right of the line from `a` toward `b`, `None` on it.
fn right_of(a: [f64; 2], b: [f64; 2], q: [f64; 2]) -> Option<bool> {
    let cross = (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
    (cross.abs() > 1e-9).then_some(cross < 0.0)
}

/// Whether `q` is outside the unit circle, `None` on it.
fn outside([x, y]: [f64; 2]) -> Option<bool> {
    let off = x.hypot(y) - 1.0;
    (off.abs() > 1e-9).then_some(off > 0.0)
}

/// The face of a reflex corner: all but what is right of both its edges.
fn reflex(first: Option<bool>, second: Option<bool>) -> Option<bool> {
    match (first, second) {
        (Some(false), _) | (_, Some(false)) => Some(true),
        (Some(true), Some(true)) => Some(false),
        _ => None,
    }
}

/// [`present_plane`] of `b` in the cell `u × v`, its edge `shared` and vertex 1
/// shared, handed to `read`.
fn at_corner<R>(
    b: &Boundary,
    (u, v): ((f64, f64), (f64, f64)),
    shared: usize,
    read: impl FnOnce(Result<Presentation<'_>, Unpresented>) -> R,
) -> R {
    let s = floor();
    let ball = chart_ball(&s, u, v);
    let local = Local::of(b, ball, band());
    let piece = Piece {
        toward: None,
        face: FaceKey::default(),
        surface: &s,
        whole: false,
        boundary: b,
        u,
        v,
        local: &local,
        ball,
    };
    read(present_plane(&piece, &[shared], &[vertex(1)], band()))
}

/// Why `b`'s corner is not presented in a cell, `None` where it is.
fn unread(b: &Boundary, cell: ((f64, f64), (f64, f64))) -> Option<Unpresented> {
    at_corner(b, cell, 0, |read| read.err())
}

/// What a corner is read in: its chart, the columns along its next edge, or a
/// turned chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    Chart,
    NextEdge,
    Turned,
}

/// `b`'s corner at vertex 1 in the cell `u × v`, its edge `shared` shared:
/// what it is read in, `None` where it is not read; and what is read is held to
/// the face's points.
fn held(
    b: &Boundary,
    cell: ((f64, f64), (f64, f64)),
    shared: usize,
    on_face: impl Fn([f64; 2]) -> Option<bool>,
    what: &str,
) -> Option<By> {
    at_corner(b, cell, shared, |read| match read {
        Ok(Presentation::Of(p)) => {
            let by = match p.map {
                Map::Chart => By::Chart,
                Map::Affine { .. } if is_a_turn(&p) => By::Turned,
                Map::Affine { .. } => By::NextEdge,
            };
            if by == By::NextEdge {
                leaves_out_no_point(&p, cell, |q| q, on_face, what);
            } else {
                holds_the_faces_points(&p, cell, |q| q, on_face, what);
            }
            Some(by)
        }
        Err(_) => None,
        Ok(_) => panic!("{what}: one piece"),
    })
}

/// Whether `b`'s corner is read over a turned axis ([`held`]).
fn drawn(
    b: &Boundary,
    cell: ((f64, f64), (f64, f64)),
    shared: usize,
    on_face: impl Fn([f64; 2]) -> Option<bool>,
    what: &str,
) -> bool {
    held(b, cell, shared, on_face, what) == Some(By::Turned)
}

/// The cell `h` to each side of `(x, y)`.
fn about((x, y): (f64, f64), h: f64) -> ((f64, f64), (f64, f64)) {
    ((x - h, x + h), (y - h, y + h))
}

/// **An arc tangent to its column and a line square to it**, the line
/// reaching `(1, 0)` from `(2, 0)`: read by its arc and by its line.
#[test]
fn a_reflex_corner_of_an_arc_and_a_line_square_to_it_is_read_whole() {
    let b = quarter(segment(20, [3, 1], (2.0, 0.0), (1.0, 0.0)), Vec::new());
    let face = |q| reflex(outside(q), right_of([2.0, 0.0], [1.0, 0.0], q));
    for shared in [0, 1] {
        for h in [0.02, 0.002] {
            let what = format!("edge {shared} shared, a cell {h}");
            assert!(
                drawn(&b, about((1.0, 0.0), h), shared, face, &what),
                "{what}"
            );
        }
    }
}

/// **Its mirror**: the arc from `(0, −1)` up to `(1, 0)`, and the line on to
/// `(2, 0)`.
#[test]
fn the_mirrored_reflex_corner_is_read_whole() {
    let mut b = quarter(segment(20, [1, 3], (1.0, 0.0), (2.0, 0.0)), Vec::new());
    b.edges[0].arc = Some(RunEdge::new(
        Curve3::circle(
            origin(),
            Vec3::new(iv0(0.0), iv0(0.0), iv0(-1.0)),
            geom_core::Size::fixture(iv0(1.0)),
            Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)),
        ),
        (iv0(0.0), iv0(core::f64::consts::FRAC_PI_2)),
    ));
    b.edges[0].uses[0].plus = false;
    b.vertices
        .insert(vertex(2), Point3::new(iv0(0.0), iv0(-1.0), iv0(0.0)));
    let face = |q| reflex(outside(q), right_of([1.0, 0.0], [2.0, 0.0], q));
    assert!(drawn(&b, about((1.0, 0.0), 0.02), 0, face, "the mirror"));
}

/// **A hairpin**: the line runs back over the arc's own columns, `30°` from
/// it, so the two are two points to a column over either axis of the chart. Over
/// the axis square to the spike between them each runs on the way the other
/// came, one point to a column, and the face is all but the spike.
#[test]
fn a_hairpin_is_one_point_to_a_column_across_its_spike() {
    let b = quarter(segment(20, [3, 1], (1.3, 0.5), (1.0, 0.0)), Vec::new());
    let face = |q| reflex(outside(q), right_of([1.3, 0.5], [1.0, 0.0], q));
    for h in [0.02, 0.002] {
        assert!(
            drawn(&b, about((1.0, 0.0), h), 0, face, "the hairpin"),
            "{h}"
        );
    }
}

/// **A corner out over both axes of the chart**: the circle's arc from 45°,
/// and a line reaching its start from 0.8 away at 100°. Red if a wide cell types
/// the corner stuck.
#[test]
fn a_corner_out_over_both_axes_is_read_whole() {
    use core::f64::consts::{FRAC_PI_4, PI};
    let (c, sn) = (FRAC_PI_4.cos(), FRAC_PI_4.sin());
    let phi = 100.0 * PI / 180.0;
    let from = (c + 0.8 * phi.cos(), sn + 0.8 * phi.sin());
    let mut b = quarter(segment(20, [3, 1], from, (c, sn)), Vec::new());
    b.edges[0].arc = Some(RunEdge::new(
        Curve3::circle(
            origin(),
            Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
            geom_core::Size::fixture(iv0(1.0)),
            Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)),
        ),
        (iv0(FRAC_PI_4), iv0(3.0 * FRAC_PI_4)),
    ));
    b.vertices
        .insert(vertex(1), Point3::new(iv0(c), iv0(sn), iv0(0.0)));
    b.vertices
        .insert(vertex(2), Point3::new(iv0(-c), iv0(sn), iv0(0.0)));
    let b = b.with_tier_3_read();
    let face = |q| reflex(outside(q), right_of([from.0, from.1], [c, sn], q));
    assert!(drawn(&b, about((c, sn), 0.01), 0, face, "out over both"));
    // A cell too wide for the turned axis too says so of itself, and not of the
    // corner, which a smaller one reads.
    let wide = unread(&b, about((c, sn), 0.1));
    assert_eq!(wide, Some(Unpresented::Local(None)), "a wide cell");
}

/// **A spline edge with no form past its vertex, and a line turning back
/// beside it**: [`SPLINE`]'s corner with the line from `(0.9, 1)`.
#[test]
fn a_spline_edges_reflex_corner_turning_back_is_read_whole() {
    let b = spline_corner(
        &SPLINE,
        segment(20, [3, 1], (0.9, 1.0), (1.0, 0.0)),
        Vec::new(),
    );
    let at = |t: f64| {
        let w = [(1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t];
        let sum = |f: fn((f64, f64)) -> f64| (0..3).map(|i| w[i] * f(SPLINE[i])).sum::<f64>();
        [sum(|p| p.0), sum(|p| p.1)]
    };
    let step = 1.0 / 4096.0;
    let on: Vec<[f64; 2]> = (0..=1024).map(|k| at(f64::from(k) * step)).collect();
    // Right of the curve: of the chord nearest `q`, the first of them on
    // back past the vertex.
    let right_of_curve = |q: [f64; 2]| {
        let off = |p: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
        let k = (0..1024)
            .min_by(|&i, &j| off(on[i]).total_cmp(&off(on[j])))
            .unwrap();
        let (a, b) = (on[k], on[k + 1]);
        let cross = (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
        // The curve stands off its chord by less than this.
        (cross.abs() > 1e-6 * step).then_some(cross < 0.0)
    };
    let face = |q| reflex(right_of_curve(q), right_of([0.9, 1.0], [1.0, 0.0], q));
    assert!(drawn(&b, about((1.0, 0.0), 0.02), 0, face, "the spline"));
}

/// The spline of [`square_corner`], the Bézier on `(1, 0)`, `(1, 0.6)`,
/// `(0, 1)`: `u = 1 − t²` where `v = 1.2·t − 0.2·t²`, `v` rising with `t`. How
/// far right of it `(u, v)` is, `v` from 0 to 1.
fn right_of_square([u, v]: [f64; 2]) -> f64 {
    let t = 3.0 - (9.0 - 5.0 * v).sqrt();
    u - (1.0 - t * t)
}

/// The corner at `(1, 0)` of a spline leaving it straight up and a cubic
/// reaching it along `v = 0` or nearly, on `ctrl`.
fn square_corner(ctrl: [(f64, f64); 4]) -> Boundary {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let net = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(knots, 3).expect("knots"),
        ctrl.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec(),
        vec![1.0; 4],
    )
    .expect("the next edge");
    let net = Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Embed);
    let mut next = segment(20, [3, 1], ctrl[0], ctrl[3]);
    next.arc = Some(RunEdge::new(net, (iv0(0.0), iv0(1.0))));
    spline_corner(&[(1.0, 0.0), (1.0, 0.6), (0.0, 1.0)], next, Vec::new())
}

/// **Two splines square to each other and to the chart, the corner reflex**:
/// the next edge reaches `(1, 0)` from `(2, 0)`, and the face is the three
/// quarters about it. Over either axis of the chart one of the two edges holds
/// its own column. In the cell `h` about it, its edge `shared` shared.
fn reflex_square_corner_is_read(shared: usize, h: f64) {
    let b = square_corner([(2.0, 0.0), (5.0 / 3.0, 0.0), (4.0 / 3.0, 0.0), (1.0, 0.0)]);
    let face = |q: [f64; 2]| {
        if q[1].abs() < 1e-9 || (q[1] > 0.0 && right_of_square(q).abs() < 1e-9) {
            return None;
        }
        Some(q[1] < 0.0 || right_of_square(q) < 0.0)
    };
    let what = format!("edge {shared} shared, a cell {h}");
    assert!(
        drawn(&b, about((1.0, 0.0), h), shared, face, &what),
        "{what}"
    );
}

/// [`reflex_square_corner_is_read`] by the edge that leaves it. Red if no turned
/// axis is asked.
#[test]
fn a_reflex_square_corner_of_two_splines_is_read_whole() {
    reflex_square_corner_is_read(0, 0.002);
}

/// [`reflex_square_corner_is_read`] by the edge that comes to it. Red if no
/// turned axis is asked.
#[test]
fn a_reflex_square_corner_of_two_splines_is_read_whole_by_its_next_edge() {
    reflex_square_corner_is_read(1, 0.02);
}

/// **The convex one whose next edge bows past the vertex's column**: it
/// reaches `(1, 0)` from the origin along `v = 3u²(1 − u)·lift`, `lift` below
/// zero, so the face runs below the spline's own end by more than ε and no fold at
/// that end's column holds it. Read by the spline it is read in columns along the
/// next edge ([`along_the_next_edge`]), before any turned axis is asked; read by
/// the next edge, over the chart's, folded back at the spline's own column, which
/// the spline stays behind. Red if the columns along the next edge are not asked.
#[test]
fn a_square_corner_whose_next_edge_bows_past_the_column_is_read_whole() {
    let lift = -0.004;
    let b = square_corner([(0.0, 0.0), (1.0 / 3.0, 0.0), (2.0 / 3.0, lift), (1.0, 0.0)]);
    let face = |q: [f64; 2]| {
        let over_next = q[1] - 3.0 * q[0] * q[0] * (1.0 - q[0]) * lift;
        // Right of the vertex's column the face has no point: the spline falls
        // away from it to the left, and the next edge ends at it.
        let right = if q[1] > 0.0 {
            right_of_square(q)
        } else {
            q[0] - 1.0
        };
        if right.abs() < 1e-9 || (right < 0.0 && over_next.abs() < 1e-9) {
            return None;
        }
        Some(right < 0.0 && over_next > 0.0)
    };
    for (shared, h, by) in [(0, 0.002, By::NextEdge), (1, 0.02, By::Chart)] {
        let what = format!("edge {shared} shared, a cell {h}");
        let read = held(&b, about((1.0, 0.0), h), shared, face, &what);
        assert_eq!(read, Some(by), "{what}");
    }
}

/// **A wall across the line past the vertex is never in what is read**: the
/// arc's corner with a line on to `(1.5, −0.05)`, crossed at `x = w`, `w` a
/// hundredth or a twentieth past the vertex, in cells from a thousandth to a
/// fiftieth. What is read holds no point past the wall, and a cell the wall
/// comes into is not read. Red if the edges in the turned rectangle's reach are
/// not asked.
#[test]
fn a_wall_across_the_run_is_never_in_what_is_read() {
    let (mut read, mut refused) = (0, 0);
    for w in [0.01, 0.05] {
        let across = segment(21, [5, 6], (1.0 + w, -0.05), (1.0 + w, 0.05));
        let b = quarter(segment(20, [3, 1], (1.5, -0.05), (1.0, 0.0)), vec![across]);
        let corner = |q| reflex(outside(q), right_of([1.5, -0.05], [1.0, 0.0], q));
        let face = |q: [f64; 2]| {
            if q[0] > 1.0 + w && q[1].abs() < 0.05 {
                Some(false)
            } else {
                corner(q)
            }
        };
        for h in [0.001, 0.005, 0.02] {
            let what = format!("a wall {w} past the vertex, a cell {h}");
            if drawn(&b, about((1.0, 0.0), h), 0, face, &what) {
                assert!(h < w, "{what}: read with the wall in the cell");
                read += 1;
            } else {
                refused += 1;
            }
        }
    }
    assert!(read >= 2 && refused >= 2, "{read} read, {refused} not");
}
