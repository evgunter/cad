//! **A cell further from a shared edge than its own width, and in band of it, is
//! read to that edge** ([`parted_past_a_width`]): halving such a cell leaves the
//! gap, so read as its own rectangle it names no zero at any depth.
//!
//! The faces are a unit cylinder's wall above its circle `v = 0`, and a ball's
//! band above the same circle, `(u, v)` their charts.

use super::*;

/// The wall `0 < u < 1`, `0 < v < 1`, edge 0 its circle.
fn wall() -> Boundary {
    let mut b = staircase(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    b.edges[0].arc = Some(circle());
    b.with_tier_3_read()
}

/// The circle the two faces share, over `0 < u < 1`.
fn circle() -> RunEdge<Interval> {
    let carrier = Curve3::circle(
        origin(),
        Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
        geom_core::Size::fixture(iv0(1.0)),
        Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)),
    );
    RunEdge::new(carrier, (iv0(0.0), iv0(1.0)))
}

/// A cell three times its width above the circle.
const CELL: ChartRect = ((0.4, 0.5), (0.3, 0.4));

/// `b`'s face on the cylinder in [`CELL`], the edges `local` in reach and edge 0
/// shared, presented toward `toward`.
fn presented(b: &Boundary, local: &[usize], toward: Option<Toward>) -> (Read, bool) {
    presented_from(b, (local, &[]), toward)
}

/// [`presented`], with `vertices` in reach too.
fn presented_from(
    b: &Boundary,
    (local, vertices): (&[usize], &[VertexKey]),
    toward: Option<Toward>,
) -> (Read, bool) {
    let s = cylinder();
    let local = Local {
        edges: local.to_vec(),
        vertices: vertices.to_vec(),
    };
    let piece = Piece {
        toward,
        face: FaceKey::default(),
        surface: &s,
        whole: false,
        boundary: b,
        u: CELL.0,
        v: CELL.1,
        local: &local,
        ball: Ball::holding(origin(), origin()),
    };
    let got = present_chart(&piece, &[0], &[], band());
    let zeroed =
        matches!(&got, Ok(Presentation::Of(p)) if matches!(p.zero, Zero::Side(Side::YLo, _)));
    (read(got), zeroed)
}

/// **The rectangle is widened past the cell's width only to the edge that it is
/// to be widened to and the cell holds**, which is then its zero. *Breaks if* it
/// is not; if a cell is widened to an edge unasked; if a strip, which asks for
/// the edge as a wall alone, widens a cell that holds it; or if a cell is widened
/// to an edge out of its reach.
#[test]
fn a_cell_past_its_width_is_widened_to_the_edge_it_holds_and_is_presented_toward() {
    let b = wall();
    let as_it_is = (Read::Of(CELL.0, CELL.1), false);
    assert_eq!(
        presented(&b, &[0], Some(Toward::Widened(0))),
        (Read::Of(CELL.0, (0.0, CELL.1.1)), true)
    );
    assert_eq!(presented(&b, &[0], None), as_it_is, "not toward it");
    let strip = Some(Toward::Wall(0));
    assert_eq!(presented(&b, &[0], strip), as_it_is, "a strip's");
    let far = Some(Toward::Widened(0));
    assert_eq!(presented(&b, &[], far), as_it_is, "not held");
}

/// The ball about `(0, 0, c)` whose level at `v = 0` has the radius `1 + off`,
/// and its face above that level, whose edge 0 is the circle.
fn ball(c: f64, off: f64) -> (Surface<Interval>, Boundary, f64) {
    let r = (c * c + (1.0 + off) * (1.0 + off)).sqrt();
    let at = -(c / r).asin();
    let mut b = staircase(&[(0.0, at), (1.0, at), (1.0, 1.0), (0.0, 1.0)]);
    for (i, e) in b.edges.iter_mut().enumerate().skip(1) {
        e.key = edge(20 + i as u64);
    }
    b.edges[0].arc = Some(circle());
    let s = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(iv0(0.0), iv0(0.0), iv0(c)),
            Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
            Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)),
        ),
        radius: geom::Radius::fixture(iv0(r), Tol::witness()),
    };
    (s, b.with_tier_3_read(), at)
}

/// The wall and the ball `(c, off)`, each over its heights `z` above the circle,
/// asked in either order: whether both certify, and whether either does.
fn parted(ball: (f64, f64), heights: [(f64, f64); 2]) -> (bool, bool) {
    parted_from((&wall(), &[0], &[]), ball, heights)
}

/// [`parted`], the wall `w` with `edges` and `vertices` of it in reach.
fn parted_from(
    (w, edges, vertices): (&Boundary, &[usize], &[VertexKey]),
    (c, off): (f64, f64),
    [on_wall, on_ball]: [(f64, f64); 2],
) -> (bool, bool) {
    let s = cylinder();
    let (q, b, at) = ball(c, off);
    let r = (c * c + (1.0 + off) * (1.0 + off)).sqrt();
    // The latitude at `z` above the ball's own level, by the rate along it, so
    // that a height under a rounding of `at` is not lost in the difference.
    let lat = |z: f64| {
        if z.abs() < 1e-6 {
            at + z / (r * at.cos())
        } else {
            ((z - c) / r).asin()
        }
    };
    let held = Local {
        edges: edges.to_vec(),
        vertices: vertices.to_vec(),
    };
    let alone = Local {
        edges: vec![0],
        vertices: Vec::new(),
    };
    let piece = |n, surface, boundary, local, v| Piece {
        toward: None,
        face: face(n),
        surface,
        whole: false,
        boundary,
        u: CELL.0,
        v,
        local,
        ball: Ball::holding(origin(), origin()),
    };
    let x = piece(1, &s, w, &held, on_wall);
    let y = piece(2, &q, &b, &alone, (lat(on_ball.0), lat(on_ball.1)));
    let near = Near {
        edges: vec![(0, 0)],
        vertices: Vec::new(),
    };
    let certified = |got: Outcome| matches!(got, Outcome::Certified { .. });
    let got = [
        certified(certify_pair(&x, &y, &near, band())),
        certified(certify_pair(&y, &x, &near, band())),
    ];
    (got[0] && got[1], got[0] || got[1])
}

/// **Widening a cell to the circle hides no crossing and loses no certificate.**
/// The ball about `(0, 0, c)` crosses the wall again at the height `2c`. Crossing
/// in the cell, it is not told apart, whichever face is asked first. Crossing in
/// the gap, the two cells do not meet, and their own rectangles say so by the
/// separator's value: the widened ones, which the crossing is in, take nothing
/// from that.
///
/// Green too where no cell is widened: what widening gives is
/// [`a_gap_and_a_depth_beside_it_are_not_conceded_together`]'s to hold. *Breaks
/// if* the widened cell is read by less than the whole of what it holds, or in
/// place of the cell's own rectangle.
#[test]
fn widening_a_cell_hides_no_crossing_and_loses_no_certificate() {
    assert!(
        parted((2.0, 0.0), [CELL.1; 2]).0,
        "a ball that does not come back"
    );
    for crossing in [0.31, 0.35, 0.39] {
        assert!(
            !parted((crossing / 2.0, 0.0), [CELL.1; 2]).1,
            "crossed at {crossing}, in the cell"
        );
    }
    assert!(
        parted((0.05, 0.0), [CELL.1; 2]).0,
        "crossed at 0.1, in the gap"
    );
}

/// **A gap to the shared edge is no depth, and none is added to it.** The wall
/// and the ball are read `0.6 ε` above the circle, in a cell half that high, the
/// circle standing off the ball by `off`. At the circle that is conceded within
/// ε, once, by its value there. A circle `1.2 ε` off stands `0.6 ε` deep where the
/// cell begins, past a gap of `0.6 ε`: neither excuses the other.
///
/// *Breaks if* a side the cell was widened to is read zero for being the shared
/// edge, or for the cell's own height off it.
#[test]
fn a_gap_and_a_depth_beside_it_are_not_conceded_together() {
    let e = band().zero();
    let z = (0.6 * e, 0.9 * e);
    for off in [0.0, -0.5] {
        assert!(
            parted((1.0, off * e), [z; 2]).0,
            "the circle {off} ε off the ball"
        );
    }
    assert!(
        !parted((1.0, -1.2 * e), [z; 2]).1,
        "a gap and a depth of 0.6 ε each"
    );
}

/// **One cell standing off the circle is read toward it, on either face**, where
/// the other reaches the circle and is too tall to be told apart itself: past
/// the ball's equator at `0.175` the two faces turn back to each other, though
/// they do not meet under `0.35`.
///
/// *Breaks if* one face's cell alone is asked whether it stands off.
#[test]
fn one_cell_past_its_width_is_read_toward_the_circle_on_either_face() {
    let e = band().zero();
    let (off, tall) = ((0.6 * e, 0.9 * e), (0.0, 0.3));
    for (heights, what) in [([off, tall], "wall"), ([tall, off], "ball")] {
        assert!(parted((0.175, 0.0), heights).0, "the {what}'s cell off it");
    }
}

/// The wall above its whole circle, closed at vertex 1 at `u = 0`, and two walls
/// leaving that vertex, `v = m·|sin u|` over `|u| < 1.5`.
fn closed_at_a_vertex(m: f64) -> Boundary {
    let mut b = wall();
    b.edges.truncate(1);
    let rim = &mut b.edges[0];
    rim.ends = [vertex(1); 2];
    rim.uses[0].image = Some([0.0, TURN].map(|u| Point2::new(iv0(u), iv0(0.0))));
    if let Some(iso) = &mut rim.uses[0].iso {
        iso.full = true;
    }
    b.vertices.insert(vertex(1), on_cyl(0.0, 0.0));
    let long = (1.0 + m * m).sqrt();
    for (n, m, span, ends) in [
        (40, m, (0.0, 1.5), [vertex(1), vertex(2)]),
        (41, -m, (-1.5, 0.0), [vertex(3), vertex(1)]),
    ] {
        let size = |x| geom_core::Size::fixture(iv0(x));
        let ellipse = Curve3::ellipse(
            origin(),
            Vec3::new(iv0(0.0), iv0(-m / long), iv0(1.0 / long)),
            size(1.0),
            size(long),
            Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)),
        )
        .unwrap();
        b.edges.push(Rim {
            key: edge(n),
            arc: Some(RunEdge::new(ellipse, (iv0(span.0), iv0(span.1)))),
            ends,
            uses: vec![Use {
                plus: false,
                image: Some([span.0, span.1].map(|u| Point2::new(iv0(u), iv0(m * u.sin())))),
                iso: None,
                curve: Some(ChartCurve::harmonic_for_tests(Harmonic {
                    p0: [iv0(0.0); 2],
                    pa: [iv0(0.0); 2],
                    pb: [iv0(0.0), iv0(m)],
                    pl: [iv0(1.0), iv0(0.0)],
                })),
            }],
            ..Rim::bare()
        });
    }
    b
}

/// **A circle closed at its own vertex, two walls leaving it there, is read so
/// too** ([`present_closed_line`]), from a cell past its width whose span holds
/// neither the vertex nor a wall: the walls are asked over the strip between the
/// cell and the circle as well as the cell, and one that meets neither has no
/// point in the part the reading leaves out. The faces are then told apart, and
/// not where they stand past each other at the circle, or cross in the cell. A
/// wall that comes in from its vertex beside the cell, through the strip or
/// through the cell itself, leaves the cell unread.
///
/// *Breaks if* a wall that meets neither refuses the cell, or one that meets
/// either does not.
#[test]
fn a_cell_past_its_width_is_read_toward_a_circle_closed_at_a_vertex_beside_it() {
    let edges = [0, 1, 2];
    let read = |m| {
        presented_from(
            &closed_at_a_vertex(m),
            (&edges, &[vertex(1)]),
            Some(Toward::Widened(0)),
        )
    };
    let e = band().zero();
    let thin = (0.6 * e, 0.9 * e);
    let clear = closed_at_a_vertex(3.0);
    assert_eq!(read(3.0), (Read::Of(CELL.0, (0.0, CELL.1.1)), true));
    for (m, what) in [(0.4, "strip"), (0.8, "cell")] {
        assert_eq!(read(m), (Read::Local, false), "a wall through the {what}");
    }
    let parted = |ball, z| parted_from((&clear, &edges, &[vertex(1)]), ball, [z; 2]);
    assert!(parted((1.0, 0.0), thin).0, "parted at the circle");
    for off in [-1.2, -3.0] {
        assert!(
            !parted((1.0, off * e), thin).1,
            "{off} ε past at the circle"
        );
    }
    assert!(!parted((0.175, 0.0), CELL.1).1, "crossed in the cell");
}

/// **A refusal of the widened cells is not the pair's.** The ball leaves the wall
/// at a crease that tier 3's fact has turning the other way, so the widened cells,
/// whose sides lie along it, contradict it. The cells as they are lie along
/// nothing: too wide to be told apart, they split, and each half is.
///
/// *Breaks if* the widened cells' refusal is taken for the pair's.
#[test]
fn a_refusal_of_the_widened_cells_leaves_the_pair_to_split() {
    let class = crate::EdgeClass::Crease(geom_brep::Convexity::Convex);
    let (s, w) = (cylinder(), wall().with_class(edge(1), class));
    let (q, b, _) = ball(1.0, 0.0);
    let b = b.with_class(edge(1), class);
    let local = Local {
        edges: vec![0],
        vertices: Vec::new(),
    };
    let near = Near {
        edges: vec![(0, 0)],
        vertices: Vec::new(),
    };
    let z = (0.05, 0.065);
    let lat = |z: f64| ((z - 1.0) / 2.0_f64.sqrt()).asin();
    let pair = |u| {
        let piece = |n, surface, boundary, v| Piece {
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
        (piece(1, &s, &w, z), piece(2, &q, &b, (lat(z.0), lat(z.1))))
    };
    let (x, y) = pair((0.4, 0.8));
    let poses = (FacePoses::default(), FacePoses::default());
    let widened = first_order(
        &x.presented_toward(Toward::Widened(0)),
        &y.presented_toward(Toward::Widened(0)),
        &near,
        band(),
        true,
        (&poses.0, &poses.1),
        None,
    );
    assert!(matches!(widened, Outcome::Refuse(_)), "{widened:?}");
    let whole = certify_pair(&x, &y, &near, band());
    assert!(matches!(whole, Outcome::Split { .. }), "{whole:?}");
    for half in [(0.4, 0.6), (0.6, 0.8)] {
        let (x, y) = pair(half);
        let got = certify_pair(&x, &y, &near, band());
        assert!(
            matches!(got, Outcome::Certified { .. }),
            "{half:?}: {got:?}"
        );
    }
}
