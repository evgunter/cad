//! **A ball and a flat face that share one vertex** ([`ball_rests_on_flat`]),
//! the plane `z = 0` and a ball over it: parted whole where the ball touches the
//! plane at that vertex, to the depth ε, and not read otherwise.

use super::*;

fn eps() -> f64 {
    geom_core::Tol::witness().eps()
}

/// A ball of radius `r` sunk `depth` past the plane `z = 0`, over the origin,
/// and the vertex 1 that it shares with the plane, `off` along it from there.
#[derive(Clone, Copy)]
struct Ball {
    r: f64,
    depth: f64,
    off: f64,
}

/// Whether the pair is parted, the plane first and the ball first, sharing
/// `vertices` and the edge 1 or none.
fn parted(ball: Ball, vertices: &[u64], edge_too: bool) -> [bool; 2] {
    parted_at(ball, 0.0, vertices, edge_too)
}

/// [`parted`], the shared vertex `up` over the plane.
fn parted_at(ball: Ball, up: f64, vertices: &[u64], edge_too: bool) -> [bool; 2] {
    let Ball { r, depth, off } = ball;
    let v = Point3::new(iv0(off), iv0(0.0), iv0(up));
    let round = |mut b: Boundary| {
        b.vertices.insert(vertex(1), v);
        b
    };
    let flat = polygon_face(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]);
    let flat = (flat.0, round(flat.1));
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(iv0(0.0), iv0(0.0), iv0(r - depth)),
            Vec3::new(iv0(0.0), iv0(1.0), iv0(0.0)),
            Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)),
        ),
        radius: geom::Radius::fixture(iv0(r), geom_core::Tol::witness()),
    };
    let ball = (sphere, flat.1.clone());
    let local = holding(&[], &[1]);
    let cell = ((-1.0, 1.0), (-1.0, 1.0));
    let (x, y) = (
        cell_keyed(1, &flat, &local, cell.0, cell.1),
        cell_keyed(2, &ball, &local, cell.0, cell.1),
    );
    let shared = Shared {
        edges: if edge_too { vec![(0, 0)] } else { Vec::new() },
        vertices: vertices.iter().map(|&k| vertex(k)).collect(),
    };
    [(&x, &y), (&y, &x)].map(|(x, y)| {
        matches!(
            parted_whole(x, y, &shared, band()),
            Some(Outcome::Certified { .. })
        )
    })
}

/// How far along the plane a ball of radius `r` stands `rise` over its lowest
/// point.
fn out_to(r: f64, rise: f64) -> f64 {
    (rise * (2.0 * r - rise)).sqrt()
}

/// The balls' radii, from millimetres to tens of metres.
const RADII: [f64; 4] = [0.002, 0.004, 1.0, 40.0];

/// **A ball that touches the plane at the vertex is parted**, resting on it,
/// a little deep and a little high.
#[test]
fn a_ball_that_touches_at_the_vertex_is_parted() {
    for r in RADII {
        // From below.
        let under = Ball {
            r,
            depth: 2.0 * r,
            off: 0.0,
        };
        assert_eq!(parted(under, &[1], false), [true; 2], "{r}, under");
        for depth in [0.0, 0.6 * eps(), -0.6 * eps()] {
            let ball = Ball { r, depth, off: 0.0 };
            assert_eq!(parted(ball, &[1], false), [true; 2], "{r}, {depth:e} deep");
        }
    }
}

/// **A ball sunk past ε crosses the plane**, however near its lowest point the
/// vertex is. Red where the depth is not asked, or its circle on the plane is.
#[test]
fn a_ball_sunk_past_the_band_is_not_parted() {
    for r in RADII {
        for depth in [1.1 * eps(), 3.0 * eps(), 0.1 * r] {
            for off in [0.0, out_to(r, depth)] {
                let ball = Ball { r, depth, off };
                assert_eq!(parted(ball, &[1], false), [false; 2], "{r}, {depth:e} deep");
            }
        }
    }
}

/// **A ball that touches the plane away from the vertex is not parted.** The
/// vertex stands where the ball is `1.1ε` and more over the plane, and across
/// the ball from it. As far out as `0.6ε` it is the touch, and there the ball is
/// not parted once it is `0.6ε` deep as well: the two are owed one sum. Red
/// where the foot is not asked, or where each is conceded an ε of its own.
#[test]
fn a_ball_that_touches_away_from_the_vertex_is_not_parted() {
    for r in RADII {
        for rise in [1.1 * eps(), 3.0 * eps(), 0.5 * r] {
            let ball = Ball {
                r,
                depth: 0.0,
                off: out_to(r, rise),
            };
            assert_eq!(parted(ball, &[1], false), [false; 2], "{r}, {rise:e} up");
        }
        let near = |depth| Ball {
            r,
            depth,
            off: out_to(r, 0.6 * eps()),
        };
        assert_eq!(parted(near(0.0), &[1], false), [true; 2], "{r}");
        assert_eq!(parted(near(0.6 * eps()), &[1], false), [false; 2], "{r}");
    }
    // Straight across the ball from where it touches.
    let across = Ball {
        r: 1.0,
        depth: 0.0,
        off: 0.0,
    };
    assert_eq!(parted_at(across, 2.0, &[1], false), [false; 2]);
}

/// **A pair that shares more than the one vertex is not read.**
#[test]
fn a_ball_that_shares_more_than_a_vertex_is_not_parted() {
    let ball = Ball {
        r: 1.0,
        depth: 0.0,
        off: 0.0,
    };
    assert_eq!(parted(ball, &[1, 2], false), [false; 2], "two vertices");
    assert_eq!(parted(ball, &[1], true), [false; 2], "an edge");
}
