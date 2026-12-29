//! **A corner's next edge that starts off the vertex, out of the cell**, is
//! read from its own start and never taken unread to leave onto the face's side
//! ([`walk_from_vertex`]): a plane's reflex corner of two circle arcs, by a torus
//! that shares the first and meets the plane again in a second circle beside it.

use super::*;

test_utils::gated_to![
    "crates/topo/src/injective.rs",
    "crates/topo/src/injective/presentation_rows/next_edge_off_the_vertex_rows.rs",
];

/// How far down the outside of the tube's top the shared parallel is, radians:
/// the plane through it meets the tube again as far down the inside.
const DOWN: f64 = 0.01;

/// Where the parallel is up the tube, and the vertex on it.
const AT: (f64, f64) = (0.0, core::f64::consts::FRAC_PI_2 - DOWN);

/// Whether the pair is certified, each way round: the torus's face from the
/// parallel inward over the top, and the plane's outside the parallel's circle,
/// with a corner at the vertex whose next edge, an arc of 0.3 m radius, leaves
/// `heading` radians round from the way out of the circle, stored from `slip` off
/// the vertex; the plane's cell `reach` along the circle either side of it.
fn certified(heading: f64, slip: (f64, f64), reach: (f64, f64)) -> [bool; 2] {
    certified_beside((0.0, (-0.012, 0.012)), heading, slip, reach)
}

/// [`certified`], the torus's next edge stored from `off` metres back along the
/// parallel and its cell over the azimuths `about`.
fn certified_beside(
    (off, about): (f64, (f64, f64)),
    heading: f64,
    slip: (f64, f64),
    reach: (f64, f64),
) -> [bool; 2] {
    let ring = ring(2.0);
    let from = (AT.0 - off / (2.0 + 0.5 * AT.1.cos()), AT.1);
    let way = leaving_at(Kept::Parallel, from, 150.0, 0.45);
    let ours = row_facts(row_corner(
        Kept::Parallel,
        AT,
        (way, 4),
        geom_brep::FaceSense::ALONG,
    ));
    let (radius, up) = (2.0 + 0.5 * AT.1.cos(), 0.5 * AT.1.sin());
    let on = |x: f64, y: f64| pt3(x, y, up);
    let plane = Surface::Plane {
        frame: geom::Frame::new(on(0.0, 0.0), ez(), ex()),
    };
    let bare = |plus| Use {
        plus,
        image: None,
        iso: None,
        curve: None,
    };
    let shared = Rim {
        uses: vec![bare(false)],
        ..parallel(1, [1, 2], AT.1, (0.0, 0.5), false)
    };
    let (bend, long) = (0.3, 0.4);
    let (s, c) = heading.sin_cos();
    let start = (radius + slip.0, slip.1);
    // It turns to its left, about a centre square to its way out.
    let centre = (start.0 - bend * s, start.1 + bend * c);
    let arc = Curve3::circle(
        on(centre.0, centre.1),
        ez(),
        geom_core::Size::fixture(iv0(bend)),
        v3a([s, -c, 0.0]),
    );
    let next = Rim {
        key: edge(5),
        arc: Some(RunEdge::new(arc, (iv0(0.0), iv0(long / bend)))),
        ends: [vertex(1), vertex(5)],
        uses: vec![bare(true)],
        ..Rim::bare()
    };
    let far = |r: &Rim| {
        let (carrier, (_, t)) = r.over().expect("a carrier");
        carrier.eval(*t)
    };
    let points = [(1, on(radius, 0.0)), (2, far(&shared)), (5, far(&next))];
    let theirs = row_facts(walled(
        vec![shared, next],
        &points,
        geom_brep::FaceSense::ALONG,
    ));
    let local = at_the_corner();
    let piece = |n, surface, boundary, (u, v): ChartRect| Piece {
        toward: None,
        face: face(n),
        surface,
        whole: false,
        boundary,
        u,
        v,
        local: &local,
        ball: Ball::holding(origin(), origin()),
    };
    let x = piece(1, &ring, &ours, (about, (AT.1 - 0.005, AT.1 + 3.0 * DOWN)));
    let y = piece(2, &plane, &theirs, ((radius - 0.03, radius + 0.03), reach));
    let near = Near {
        edges: vec![(0, 0)],
        vertices: vec![vertex(1)],
    };
    let holds = |a, b| matches!(certify_pair(a, b, &near, band()), Outcome::Certified { .. });
    [holds(&x, &y), holds(&y, &x)]
}

/// **A reflex corner of two arcs is not certified by its first arc's side
/// alone.** The plane's face is all round the vertex but the 50° between the
/// shared circle and the next arc, which leaves back into the circle, out of a
/// cell that starts at the vertex: all of the cell is face, and the torus's second
/// circle runs through it 5 mm from the first. The arc is stored from up to 0.9 ε
/// off the vertex, out of the cell. At a convex corner, whose next arc leaves out
/// of the circle, the two are certified.
///
/// Red if an arc that meets the cell nowhere is taken to leave onto the face's
/// side.
#[test]
fn a_reflex_corner_of_two_arcs_is_not_certified_by_one_arcs_side() {
    let slip = |off: f64, turn: f64| {
        let (n, c) = (turn * core::f64::consts::FRAC_PI_4).sin_cos();
        (off * band().zero() * c, off * band().zero() * n)
    };
    let out = certified((-50.0_f64).to_radians(), slip(0.9, 2.0), (-0.03, 0.03));
    assert_eq!(out, [true; 2], "convex");
    for off in [1e-7, 0.9] {
        for turn in [1.0, 2.0, 3.0] {
            let from = slip(off, turn);
            let back = certified(140.0_f64.to_radians(), from, (-0.03, 0.0));
            assert_eq!(back, [false; 2], "reflex, from {from:?}");
        }
    }
}

/// **A line's corner whose next edge runs away from the cell is read from that
/// edge's own start** ([`present_line_corner`]): the torus's face in a cell on the
/// parallel from the vertex on, its next edge leaving back out of it, stored from
/// up to 0.9 ε outside. The pair is the convex control's of
/// [`a_reflex_corner_of_two_arcs_is_not_certified_by_one_arcs_side`].
///
/// Red if [`grows_off_line`] walks over a reach that does not hold the edge's
/// start: nothing is then read of it, and the corner is not presented.
#[test]
fn a_lines_corner_is_read_from_its_next_edges_start() {
    for off in [0.0, 1e-7, 0.9] {
        let ours = (off * band().zero(), (0.0, 0.012));
        let got = certified_beside(ours, (-50.0_f64).to_radians(), (0.0, 0.0), (-0.03, 0.03));
        assert_eq!(got, [true; 2], "from {off} ε off");
    }
}

/// **A walk that decides no piece is no reading** ([`walk_from_vertex`]): a line
/// that starts a thousandth outside the rectangle and runs away from it, of which
/// every piece would be read rising. The two walks that ask of a corner's side hold
/// the curve's start in their rectangle, so this guards one that does not.
///
/// Red if a walk that meets nothing holds.
#[test]
fn a_walk_that_decides_no_piece_is_no_reading() {
    let walked = |start: f64, way: f64| {
        let line = ChartCurve::harmonic_for_tests(harmonic([start, 0.0], way, (0.0, 0.0, 0.0)));
        let rect = ((0.0, 1.0), (-1.0, 1.0));
        let turns = ([false; 2], [0.0; 2]);
        let read = |_: Interval, _: AtOrder| Some(Sign::Positive);
        walk_from_vertex(&line, (0.0, 0.5), End::Start, turns, rect, read)
    };
    assert!(matches!(walked(-1e-3, -1.0), Walked::Unread), "met nowhere");
    assert!(
        matches!(walked(0.0, 1.0), Walked::Holds),
        "read from its start"
    );
}
