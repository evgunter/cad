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
/// Red if a straight spline gets no plane, if the two sides are each held
/// within ε, or if a bow within the band is read as a line.
#[test]
fn a_straight_spline_edge_parts_two_tangent_faces_by_one_distance() {
    let zero = band().zero();
    let straight = net(&[[0.0; 3], [0.0, 1.0, 0.0]]);
    let back = net(&[[0.0; 3], [0.0, 1.5, 0.0], [0.0, 1.0, 0.0]]);
    let bowed = |by: f64| net(&[[0.0; 3], [2.0 * by, 0.5, 0.0], [0.0, 1.0, 0.0]]);
    let local = on_the_edge();
    for (what, along, over, reads) in [
        ("straight", &straight, 0.0, true),
        ("0.4 ε each", &straight, 0.4 * zero, true),
        ("0.6 ε each", &straight, 0.6 * zero, false),
        ("turning back", &back, 0.0, true),
        (
            "bowed 0.6 ε, 0.3 ε each",
            &bowed(0.6 * zero),
            0.3 * zero,
            false,
        ),
        ("bowed 1.5 ε", &bowed(1.5 * zero), 0.0, false),
    ] {
        let lifted = along.clone().fixture_at(at);
        assert_eq!(
            straight_net(&lifted).is_some(),
            !what.contains("bowed"),
            "{what}"
        );
        let (left, right) = (half(false, over, along), half(true, over, along));
        let v = (0.4, 0.5);
        let x = cell_keyed(1, &left, &local, (0.9, 1.0), v);
        let y = cell_keyed(2, &right, &local, (0.0, 0.1), v);
        assert_eq!(parted_by_a_plane(&x, &y), reads, "{what}");
    }
}

/// The unit disc of `z = 0`, its upper arc edge 1 from the angle 0.
fn disc() -> (Surface<Interval>, Boundary) {
    let ends = [(1, 1.0), (2, -1.0)];
    let ends = ends.map(|(n, x)| (n, Point3::new(iv0(x), iv0(0.0), iv0(0.0))));
    let arc = |n: u64, ends: [u64; 2], span: (f64, f64)| Rim {
        key: edge(n),
        arc: Some(RunEdge::new(unit_circle(), (iv0(span.0), iv0(span.1)))),
        ends: ends.map(vertex),
        uses: vec![Use {
            plus: true,
            image: None,
            iso: None,
            curve: None,
        }],
        stated: None,
        ..Rim::bare()
    };
    let pi = core::f64::consts::PI;
    let rims = vec![arc(1, [1, 2], (0.0, pi)), arc(2, [2, 1], (pi, 2.0 * pi))];
    (floor(), walled(rims, &ends, geom_brep::FaceSense::ALONG))
}

/// The unit circle of `z = 0`.
fn unit_circle() -> Curve3<Interval> {
    Curve3::circle(origin(), ez(), geom_core::Size::fixture(iv0(1.0)), ex())
}

/// The face of `surface` that leaves the disc's upper arc, `v` rising from
/// `low`.
fn leaving(surface: Surface<Interval>, low: f64) -> (Surface<Interval>, Boundary) {
    let pi = core::f64::consts::PI;
    let mut edge = rim(1, [1, 2], Axis::V, low, (0.0, low), (pi, low));
    edge.arc = Some(RunEdge::new(unit_circle(), (iv0(0.0), iv0(pi))));
    let ends = [(1, 1.0), (2, -1.0)];
    let ends = ends.map(|(n, x)| (n, Point3::new(iv0(x), iv0(0.0), iv0(0.0))));
    let mut b = walled(vec![edge], &ends, geom_brep::FaceSense::ALONG);
    b.extent = Some([(0.0, pi), (low, low + 1.0)]);
    (surface, b)
}

/// **The reading over the other axis hides no crossing**
/// ([`across_the_columns`]): the disc in a cell at 0.3 rad round its rim, over
/// whose columns the rim is three cells tall, against a torus that leaves the
/// rim upward, crests `depth` over the disc's plane and comes back through it
/// on a circle inside the rim, in both cells. The disc has its second reading
/// there, no taller than the cell, and the pair is refused at 1.5 ε and at 3 ε.
/// Red if a second reading certifies a pair for having one, or drops the disc
/// that the first holds.
#[test]
fn a_curve_read_over_its_other_axis_hides_no_crossing() {
    let (phi, h, tube) = (0.3_f64, 1e-4, 0.1);
    let (floor, rim) = disc();
    let disc = (floor, rim);
    let local = on_the_edge();
    let (cx, cy) = (phi.cos(), phi.sin());
    let x = cell_keyed(1, &disc, &local, (cx - h, cx + h), (cy - h, cy + h));
    let poses = FacePoses::default();
    let poses = Poses::none(&poses);
    let first = present(&x, &[0], &[], band(), &poses).expect("the disc is read");
    let second = second_reading(&x, &first, &[0], &[], band()).expect("and over the other axis");
    let tall = |p: &Presentation<'_>| {
        let Presentation::Of(q) = p else {
            panic!("one piece")
        };
        (q.x.1 - q.x.0).max(q.y.1 - q.y.0) / h
    };
    assert!(tall(&first) > 5.0, "{}", tall(&first));
    assert!(tall(&second) < 2.5, "{}", tall(&second));
    for k in [1.5, 3.0] {
        let depth = k * band().zero();
        let low = 1.0 - depth / tube;
        let lean = (1.0 - low * low).sqrt();
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(iv0(0.0), iv0(0.0), iv0(depth - tube)),
                ez(),
                ex(),
            ),
            ring: geom::RingTorus::fixture(
                iv0(1.0 - tube * lean),
                iv0(tube),
                geom_core::Tol::witness(),
            ),
        };
        let v = low.asin();
        let over = core::f64::consts::PI - v;
        assert!(
            2.0 * tube * lean < h,
            "{k} ε: the inner circle is in the disc's cell"
        );
        let wall = leaving(torus, v);
        let y = cell_keyed(2, &wall, &local, (phi - h, phi + h), (v, 2.0 * over - v));
        assert!(!parted(&x, &y), "{k} ε");
    }
}
