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

/// [`wall`] with the hole `u × v` in it.
fn holed(u: (f64, f64), v: (f64, f64)) -> Boundary {
    let mut b = wall();
    let hole = staircase(&[(u.0, v.0), (u.0, v.1), (u.1, v.1), (u.1, v.0)]);
    b.edges.extend((100..).zip(hole.edges).map(|(n, e)| Rim {
        key: edge(n),
        ends: [vertex(100), vertex(101)],
        ..e
    }));
    b
}

/// A cell three times its width above the circle.
const CELL: ChartRect = ((0.4, 0.5), (0.3, 0.4));

/// `b`'s face on the cylinder in [`CELL`], the edges `local` in reach and edge 0
/// shared, presented toward `toward`.
fn presented(b: &Boundary, local: &[usize], toward: Option<usize>) -> (Read, bool) {
    let s = cylinder();
    let local = Local {
        edges: local.to_vec(),
        vertices: Vec::new(),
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
/// presented toward and the cell holds**, which is then its zero. *Breaks if* it
/// is not; if a cell is widened to an edge it is not presented toward, whose
/// reading the pair may be certified by; or if one is widened to an edge out of
/// its reach, as a strip's is.
#[test]
fn a_cell_past_its_width_is_widened_to_the_edge_it_holds_and_is_presented_toward() {
    let b = wall();
    let as_it_is = (Read::Of(CELL.0, CELL.1), false);
    assert_eq!(
        presented(&b, &[0], Some(0)),
        (Read::Of(CELL.0, (0.0, CELL.1.1)), true)
    );
    assert_eq!(presented(&b, &[0], None), as_it_is, "not toward it");
    assert_eq!(presented(&b, &[], Some(0)), as_it_is, "not held");
}

/// **And past no other edge of the face**: with a hole on the way, or one side of
/// it across the way, or an edge on no chart line, the cell is not presented
/// toward the edge. A hole beside the way, or past the cell, does not stand on
/// it. *Breaks if* the way is not read, or is read over more than the cell's own
/// span.
#[test]
fn a_cell_past_its_width_is_widened_past_no_other_edge() {
    let widened = |b: &Boundary| match presented(b, &[0], Some(0)) {
        (Read::Of(u, v), true) => u == CELL.0 && v == (0.0, CELL.1.1),
        (Read::Local, _) => false,
        other => panic!("widened, or a smaller cell: {other:?}"),
    };
    for (u, v, clear, what) in [
        ((0.42, 0.48), (0.1, 0.2), false, "on the way"),
        ((0.45, 0.8), (0.1, 0.2), false, "in from beside it"),
        ((0.2, 0.8), (0.1, 0.2), false, "across it"),
        ((0.6, 0.8), (0.1, 0.2), true, "beside it"),
        ((0.42, 0.48), (0.6, 0.7), true, "past the cell"),
    ] {
        assert_eq!(widened(&holed(u, v)), clear, "a hole {what}");
    }
    for (u, clear) in [(0.45, false), (0.9, true)] {
        let mut b = wall();
        let ruling = Curve3::line(on_cyl(u, 0.1), geom_core::UnitVec3::exact_z());
        b.edges.push(Rim {
            key: edge(100),
            arc: Some(RunEdge::new(ruling, (iv0(0.0), iv0(0.05)))),
            ends: [vertex(100), vertex(101)],
            uses: vec![Use {
                plus: true,
                image: None,
                iso: None,
                curve: None,
            }],
            ..Rim::bare()
        });
        assert_eq!(widened(&b), clear, "an edge of no chart line at u = {u}");
    }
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
fn parted((c, off): (f64, f64), [on_wall, on_ball]: [(f64, f64); 2]) -> (bool, bool) {
    let (s, w) = (cylinder(), wall());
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
    let local = Local {
        edges: vec![0],
        vertices: Vec::new(),
    };
    let piece = |n, surface, boundary, v| Piece {
        toward: None,
        face: face(n),
        surface,
        whole: false,
        boundary,
        u: CELL.0,
        v,
        local: &local,
        ball: Ball::holding(origin(), origin()),
    };
    let x = piece(1, &s, &w, on_wall);
    let y = piece(2, &q, &b, (lat(on_ball.0), lat(on_ball.1)));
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

/// **The wall and a ball leaving it at the circle are told apart from cells past
/// their widths**, and a ball that comes back across the wall in the cell is not,
/// whichever face is asked first. The ball about `(0, 0, c)` crosses the wall
/// again at the height `2c`.
///
/// Where it crosses back in the gap, the two cells do not meet, and their own
/// rectangles say so by the separator's value: the widened ones, which the
/// crossing is in, take nothing from that.
///
/// *Breaks if* the widened cell is read by less than the whole of what it holds,
/// or in place of the cell's own rectangle.
#[test]
fn a_ball_back_across_the_wall_past_the_circle_is_not_told_apart() {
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
