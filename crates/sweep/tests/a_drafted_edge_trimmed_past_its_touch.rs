//! **A frontier's row: a drafted edge tangent to a cylinder's wall, with no
//! declared cover**, for
//! `work/reachhold/an-uncovered-edge-tangent-to-a-fillet-at-the-curved-operands-vertex-refuses.md`.
//! A unit cylinder about `z`, and a block whose edge runs through
//! `(1, 0, 0)` leaned 1° off the axis in the tangent plane there, touching
//! the wall at that point and trimmed where it stands `0.8·ε` off it.
//!
//! It holds what the Boolean answers of such a touch, wherever the edge is
//! trimmed. The end rule's own reading of that end does not show here
//! (`geom_brep`'s `curve_face::line_run_rows` holds it).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use topo::AtRestBody;

/// The edge's lean off the cylinder's axis, as its sine: 1°.
const LEAN: f64 = 0.0175;

/// The block's section, the leaned edge at `(1, 0)`: a re-entrant corner
/// opening away from the cylinder, so the block's two faces there run out
/// from the wall and the edge stands off it on both sides of the touch.
const SECTION: [(f64, f64); 5] = [(1.0, 0.0), (1.5, 0.5), (0.3, 0.6), (0.3, -0.6), (1.5, -0.5)];

fn tol() -> Tol {
    Tol::witness()
}

/// How far along the edge from the touch it stands `dist` off the wall:
/// the distance is `√(1 + (LEAN·t)²) − 1`.
fn along(dist: f64) -> f64 {
    (dist * (2.0 + dist)).sqrt() / LEAN
}

fn finished(b: topo::Body<f64>) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(b), tol()).unwrap()
}

/// How far from the touch along the edge it stands clear of the wall past
/// the band.
fn clear() -> f64 {
    along(3.0 * Band::linear(tol()).unwrap().escalate())
}

/// The unit cylinder from `foot` to `top`, its seams off the touch.
fn cylinder(foot: f64, top: f64) -> AtRestBody<f64> {
    let (s, c) = 0.9_f64.sin_cos();
    finished(sweep::test_support::prism_at(
        vec![(Point2::new(c, s), 1.0), (Point2::new(-c, -s), 1.0)],
        foot,
        top - foot,
        tol(),
    ))
}

/// Where the leaned edge is trimmed past the touch: `0.8·ε` off the wall.
fn trim() -> f64 {
    along(0.8 * Band::linear(tol()).unwrap().zero())
}

/// The block along the leaned edge from `foot` to its trim.
fn block(foot: f64) -> AtRestBody<f64> {
    let trim = trim();
    let verts = SECTION.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let upright = sweep::test_support::prism_at(verts, foot, trim - foot, tol());
    let lean = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        -LEAN.asin(),
    );
    let lean = geom_core::test_support::rigid(&lean, tol());
    let leaned = topo::transform_rigid(&upright, &lean).unwrap();
    finished(leaned)
}

/// **With the touch on the wall every op refuses at that edge and wall**,
/// the edge trimmed beside the touch at one end or at both, where the
/// whole edge stands within `ε` of the wall. The stretch of the edge within
/// the band of the wall lies on the face, and the curved lane takes no
/// touch the face holds with no declared cover.
#[test]
fn a_drafted_edge_touching_on_the_wall_refuses_at_the_touch() {
    let half = clear().max(0.1);
    let a = cylinder(-half, half);
    let touches = |face, wall_of: &AtRestBody<f64>, edge, edge_of: &AtRestBody<f64>| {
        let wall = wall_of.face_surface(face).unwrap().kind() == geom::SurfaceKind::Cylinder;
        let curve = edge_of.edge(edge).unwrap().certified().unwrap();
        let (t0, t1) = curve.params();
        let ends = [t0, t1].map(|t| curve.carrier().eval(t));
        wall && ends.iter().all(|p| (p.x - 1.0).abs() < 1e-6)
    };
    type Answer = Result<topo::BooleanResult<f64>, topo::BooleanError>;
    let refuses = |r: Answer, x: &AtRestBody<f64>, y: &AtRestBody<f64>| {
        let Err(topo::BooleanError::CurvedPierceUnsupported {
            operand,
            face,
            edge,
            ..
        }) = r
        else {
            panic!("a typed frontier, got {r:?}");
        };
        let (edge_of, wall_of) = match operand {
            topo::Operand::A => (x, y),
            topo::Operand::B => (y, x),
        };
        assert!(touches(face, wall_of, edge, edge_of), "at the leaned edge");
    };
    for foot in [-half - 0.1, -trim()] {
        let b = block(foot);
        for (x, y) in [(&a, &b), (&b, &a)] {
            refuses(topo::union(x, y, tol()), x, y);
            refuses(topo::subtract(x, y, tol()), x, y);
            refuses(topo::intersect(x, y, tol()), x, y);
        }
    }
}
