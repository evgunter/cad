//! **A pair beside a shared edge that one plane or one chart axis alone does
//! not read**: a straight edge stored as a spline, about which the plane is
//! chosen by the faces ([`straight_net`]), and a curve steep over the cell's
//! columns, read over the other axis too ([`across_the_columns`]).

use super::*;

test_utils::gated_to![
    "crates/topo/src/injective.rs",
    "crates/topo/src/injective/presentation_rows/second_axis_rows.rs",
];

/// Whether faces `x` and `y`, sharing edge 1 inside both cells, are certified,
/// the same either way round.
fn parted(x: &Piece<'_>, y: &Piece<'_>) -> bool {
    let near = Near {
        edges: vec![(0, 0)],
        vertices: Vec::new(),
    };
    let none = FacePoses::default();
    let [a, b] = [(x, y), (y, x)].map(|(p, q)| {
        matches!(
            departure(p, q, &near, band(), true, (&none, &none)),
            Outcome::Certified { .. }
        )
    });
    assert_eq!(a, b, "either face first");
    a
}

/// Whether the planes about the shared edge alone part `x` and `y`: a graph
/// over it holds a side on it by membership, and reads no distance.
fn parted_by_a_plane(x: &Piece<'_>, y: &Piece<'_>) -> bool {
    let near = Near {
        edges: vec![(0, 0)],
        vertices: Vec::new(),
    };
    let poses = FacePoses::default();
    let poses = Poses::none(&poses);
    let read = |p| present(p, &[0], &[], band(), &poses).expect("read");
    let (px, py) = (read(x), read(y));
    let (px, py) = (px.pieces(), py.pieces());
    let (&[px], &[py]) = (px.as_slice(), py.as_slice()) else {
        panic!("one piece each")
    };
    planes_in_turn(x, y, &near, px, py).any(|sep| read_apart(px, py, sep, band()))
}

/// Edge 0 of a face in reach, and no vertex.
fn on_the_edge() -> Local {
    Local {
        edges: vec![0],
        vertices: Vec::new(),
    }
}

/// The spline through `points`, of the degree their number gives it.
fn net(points: &[[f64; 3]]) -> geom::NurbsCurve3<f64> {
    let degree = points.len() - 1;
    let ends = |x: f64| vec![x; degree + 1];
    geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped([ends(0.0), ends(1.0)].concat(), degree)
            .expect("knots"),
        points
            .iter()
            .map(|&[x, y, z]| Point3::new(x, y, z))
            .collect(),
        vec![1.0; points.len()],
    )
    .expect("the curve")
}

/// One of the two halves of the plane `z = 0` beside `x = 0`, the left or the
/// right, a spline wall over the unit square that reaches `over` past it, its
/// rim there the spline `along`.
fn half(right: bool, over: f64, along: &geom::NurbsCurve3<f64>) -> (Surface<Interval>, Boundary) {
    let carrier =
        Curve3::Nurbs(std::sync::Arc::new(along.clone())).fixture_at(geom_core::lift::Embed);
    let line = |x: f64| vec![[x, 0.0, 0.0], [x, 1.0, 0.0]];
    let (rows, at, from, to) = if right {
        ([line(-over), line(1.0)], 0.0, 1.0, 0.0)
    } else {
        ([line(-1.0), line(over)], 1.0, 0.0, 1.0)
    };
    let mut edge = rim(1, [1, 2], Axis::U, at, (at, from), (at, to));
    edge.arc = Some(RunEdge::new(carrier, (iv0(0.0), iv0(1.0))));
    let ends = [(1, 0.0), (2, 1.0)];
    let ends = ends.map(|(n, y)| (n, Point3::new(iv0(0.0), iv0(y), iv0(0.0))));
    let mut b = walled(vec![edge], &ends, geom_brep::FaceSense::ALONG);
    b.extent = Some([(0.0, 1.0); 2]);
    (patch(&rows), b)
}

/// **Two walls of one tangent plane are parted across a straight edge stored
/// as a spline** ([`straight_net`]), each reaching `over` past it: the plane is
/// built about the line its control points are on, across the two faces, and
/// how far each side stands past it is read off it, the two within ε together.
/// So 0.4 ε each is read and 0.6 ε each is not. A spline whose points are on a
/// line and turn back along it is in that plane too. One that bows is not
/// straight at any height: its own plane, here the faces', parts nothing, at
/// 0.6 ε with a side as far over, and at 1.5 ε with none.
///
/// This is the plane's sum and not yet the pair's: a graph over the edge takes a
/// side that is the edge by membership and reads no distance, so [`departure`]
/// certifies 0.95 ε each on the straight net
/// (`work/embedgate/each-face-of-a-pair-concedes-the-shared-cells-error-for-itself.md`).
///
/// Red if a straight spline gets no plane, if the two sides are each held
/// within ε, or if a bow within the band is read as a line.
#[test]
fn a_straight_spline_edge_parts_two_tangent_faces_by_one_distance() {
    let zero = band().zero();
    let straight = net(&[[0.0; 3], [0.0, 1.0, 0.0]]);
    let back = net(&[[0.0; 3], [0.0, 1.5, 0.0], [0.0, 1.0, 0.0]]);
    let bowed = |by: f64| net(&[[0.0; 3], [2.0 * by, 0.5, 0.0], [0.0, 1.0, 0.0]]);
    let local = on_the_edge();
    for (what, along, on_a_line, over, reads) in [
        ("straight", &straight, true, 0.0, true),
        ("0.4 ε each", &straight, true, 0.4 * zero, true),
        ("0.6 ε each", &straight, true, 0.6 * zero, false),
        ("turning back", &back, true, 0.0, true),
        (
            "bowed 0.6 ε, 0.3 ε each",
            &bowed(0.6 * zero),
            false,
            0.3 * zero,
            false,
        ),
        ("bowed 1.5 ε", &bowed(1.5 * zero), false, 0.0, false),
    ] {
        let lifted = along.clone().fixture_at(at);
        assert_eq!(straight_net(&lifted).is_some(), on_a_line, "{what}");
        let (left, right) = (half(false, over, along), half(true, over, along));
        let v = (0.4, 0.5);
        let x = cell_keyed(1, &left, &local, (0.9, 1.0), v);
        let y = cell_keyed(2, &right, &local, (0.0, 0.1), v);
        assert_eq!(parted_by_a_plane(&x, &y), reads, "{what}");
    }
}

/// How much steeper than its columns the shared edge of [`dipping`] runs.
const STEEP: f64 = 32.0;

/// A face over the unit square, `(u, v, s·(s − c))` for a wall that dips by
/// `c`, or the plane `z = 0` for none, beside the line `s = 0`, `s` being
/// `u − ½ − (v − ½)/STEEP`. The line is edge 1, and the face is on `s > 0`, or with
/// `plus` on `s < 0`. A wall whose `c` is on the face's side leaves the plane
/// downward there and comes back up through it at `s = c`.
fn dipping(dip: Option<f64>, plus: bool) -> (Surface<Interval>, Boundary) {
    let ends = [(0.5 - 0.5 / STEEP, 0.0), (0.5 + 0.5 / STEEP, 1.0)];
    let points = [ends[0], (0.5, 0.5), ends[1]];
    let along = net(&points.map(|(x, y)| [x, y, 0.0]));
    let carrier = Curve3::Nurbs(std::sync::Arc::new(along)).fixture_at(geom_core::lift::Embed);
    let edge = Rim {
        key: edge(1),
        arc: Some(RunEdge::new(carrier, (iv0(0.0), iv0(1.0)))),
        ends: [vertex(1), vertex(2)],
        uses: vec![Use {
            plus,
            image: dip.map(|_| ends.map(|(u, v)| Point2::new(iv0(u), iv0(v)))),
            iso: None,
            curve: dip.map(|_| {
                let row = super::super::general_net(&points, (0.0, 1.0)).0;
                ChartCurve::of(row, (0.0, 1.0), false).expect("a chart curve")
            }),
        }],
        stated: None,
        ..Rim::bare()
    };
    let at_ends =
        [(1, ends[0]), (2, ends[1])].map(|(n, (x, y))| (n, Point3::new(iv0(x), iv0(y), iv0(0.0))));
    let mut b = walled(vec![edge], &at_ends, geom_brep::FaceSense::ALONG);
    let Some(c) = dip else {
        return (floor(), b);
    };
    b.extent = Some([(0.0, 1.0); 2]);
    // `s = u + m·v + d`, and its Bernstein coefficients in degree two, and those of
    // its square.
    let (m, d) = (-1.0 / STEEP, 0.5 / STEEP - 0.5);
    let (first, second) = ([0.0, 0.5, 1.0], [0.0, 0.0, 1.0]);
    let point = |i: usize, j: usize| {
        let s = first[i] + m * first[j] + d;
        let squared = second[i]
            + m * m * second[j]
            + 2.0 * m * first[i] * first[j]
            + 2.0 * d * (first[i] + m * first[j])
            + d * d;
        [first[i], first[j], squared - c * s]
    };
    let rows = [0, 1, 2].map(|i| [0, 1, 2].map(|j| point(i, j)).to_vec());
    (patch(&rows), b)
}

/// **A reading over the other axis is a reading of the whole cell**
/// ([`across_the_columns`]). A wall leaves a plane face downward along an edge
/// that runs steeply across the cell's columns, and comes back up through it
/// inside the wall, [`dipping`]. Beside the edge a leaning separator parts
/// the two, up to where the wall turns.
///
/// - In a cell a fifth as wide as the dip the first reading's region, many cells
///   tall, reaches past the turn, and nothing parts it. The second's does not,
///   and the pair is certified by it alone.
/// - In a cell that holds the wall's way back through the face, the second region
///   holds it too, and the pair is refused.
///
/// That last region cut to the edge and a strip a tenth of the dip wide beside it is
/// parted: so a second reading that dropped what lies further off than that would
/// hide the crossing, and this row would be red. One cut to half its width is parted
/// no more than the whole, and the row does not see it. It is red too with no
/// second reading.
#[test]
fn a_curve_read_over_its_other_axis_hides_no_crossing() {
    let dip = 0.01;
    let local = on_the_edge();
    let near = Near {
        edges: vec![(0, 0)],
        vertices: Vec::new(),
    };
    let poses = FacePoses::default();
    let poses = Poses::none(&poses);
    for plus in [false, true] {
        let away = if plus { -1.0 } else { 1.0 };
        let (wall, flat) = (dipping(Some(away * dip), plus), dipping(None, plus));
        for (half, reads) in [(0.2 * dip, true), (1.2 * dip, false)] {
            let cell = (0.5 - half, 0.5 + half);
            let x = cell_keyed(1, &wall, &local, cell, cell);
            let y = cell_keyed(2, &flat, &local, cell, cell);
            let read = |p| present(p, &[0], &[], band(), &poses).expect("read");
            let (first, other) = (read(&x), read(&y));
            let again = || {
                let second = second_reading(&x, &first, &[0], &[], band());
                let Presentation::Of(q) = second.expect("and over the other axis") else {
                    panic!("one piece")
                };
                q
            };
            let (second, mut strip) = (again(), again());
            let (Presentation::Of(first), Presentation::Of(other)) = (&first, &other) else {
                panic!("one piece each")
            };
            let apart =
                |q: &Presented<'_>| pieces_parted(&x, &y, &near, q, other, band()) == Depth::Within;
            let tall = |q: &Presented<'_>| (q.y.1 - q.y.0) / (2.0 * half);
            assert!(tall(first) > 7.0, "{}", tall(first));
            assert!(tall(&second) < 1.1, "{}", tall(&second));
            assert!(!apart(first), "{half}: the first reading alone");
            assert_eq!(apart(&second), reads, "{half}: the second");
            assert_eq!(parted(&x, &y), reads, "{half}: the pair");
            if !reads {
                // The edge's own run across the cell, a little over it, and the strip.
                let run = 1.01 * half / STEEP;
                let far = run + 0.1 * dip;
                strip.x = if plus {
                    (0.5 - far, 0.5 + run)
                } else {
                    (0.5 - run, 0.5 + far)
                };
                assert!(apart(&strip), "{half}: the strip beside the edge");
            }
        }
    }
}
