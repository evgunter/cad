//! **A frontier's row: a drafted edge tangent to a cylinder's wall, with no
//! declared cover**, for
//! `work/reachhold/an-uncovered-edge-tangent-to-a-fillet-at-the-curved-operands-vertex-refuses.md`.
//! A unit cylinder about `z`, and a block whose edge runs through
//! `(1, 0, 0)` leaned 1° off the axis in the tangent plane there, touching
//! the wall at that point and trimmed where it stands `0.8·ε` off it.
//!
//! It holds what the Boolean answers of such a touch, wherever the edge is
//! trimmed: an edge that leaves the wall refuses, and one trimmed at both ends
//! beside the touch lies in the wall and builds. The end rule's own reading of
//! that end does not show here (`geom_brep`'s `curve_face::line_run_rows` holds
//! it).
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
/// the edge trimmed beside the touch at one end. The stretch of the edge
/// within the band of the wall lies on the face, and the curved lane takes
/// no touch the face holds with no declared cover.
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
    let b = block(-half - 0.1);
    for (x, y) in [(&a, &b), (&b, &a)] {
        refuses(topo::union(x, y, tol()), x, y);
        refuses(topo::subtract(x, y, tol()), x, y);
        refuses(topo::intersect(x, y, tol()), x, y);
    }
}

/// What the block trimmed at both ends shares with the cylinder, by the
/// midpoint rule across the block's section and along its run: at each `y`
/// the section runs from `x = 0.3` to its notch or its slanted side, and the
/// cylinder cuts it at `√(1 − Y²)`.
fn shared() -> f64 {
    const ACROSS: usize = 12_000;
    const ALONG: usize = 8;
    let (c, long) = ((1.0 - LEAN * LEAN).sqrt(), 2.0 * trim());
    let mut sum = 0.0;
    for i in 0..ACROSS {
        let y = -0.6 + 1.2 * (i as f64 + 0.5) / ACROSS as f64;
        let side = if y.abs() < 0.5 {
            1.0 + y.abs()
        } else {
            1.5 - 12.0 * (y.abs() - 0.5)
        };
        for k in 0..ALONG {
            let w = long * ((k as f64 + 0.5) / ALONG as f64 - 0.5);
            let across = y * c + w * LEAN;
            sum += side.min((1.0 - across * across).sqrt()) - 0.3;
        }
    }
    sum * 1.2 / ACROSS as f64 * long / ALONG as f64
}

/// **Trimmed at both ends beside the touch, the whole edge lies in the wall
/// and the ops build** at their volumes, in both orders. The cylinder less
/// the block builds too, and the block less the cylinder would be two parts
/// that touch along the edge, which refuses as that. The edge's far end
/// stands up to `4 · 0.8·ε` off the wall's tangent plane at its near one, in
/// the band's gap, and that is no reading of its side of the wall.
#[test]
fn a_drafted_edge_that_lies_in_the_wall_builds() {
    let lying = Lying::new();
    let (a, b, both) = (&lying.a, &lying.b, lying.both);
    let [va, vb] = lying.volumes;
    for (x, y, order) in [(a, b, "A, B"), (b, a, "B, A")] {
        let at = |op| format!("{order} {op}");
        Lying::builds(topo::union(x, y, tol()), va + vb - both, &at("∪"));
        Lying::builds(topo::intersect(x, y, tol()), both, &at("∩"));
    }
    Lying::builds(topo::subtract(a, b, tol()), va - both, "A ∖ B");
    let r = topo::subtract(b, a, tol());
    assert!(
        matches!(
            r,
            Err(topo::BooleanError::EdgeInFace {
                gap: topo::EdgeInFaceGap::PartsTouch,
                ..
            })
        ),
        "B ∖ A: {r:?}"
    );
}

/// One op of [`a_drafted_edge_that_lies_in_the_wall_builds`].
#[test]
fn a_drafted_edge_that_lies_in_the_wall_unites() {
    let lying = Lying::new();
    let [va, vb] = lying.volumes;
    let r = topo::union(&lying.a, &lying.b, tol());
    Lying::builds(r, va + vb - lying.both, "A ∪ B");
}

/// The cylinder and the block trimmed at both ends, their volumes, and what
/// they share.
struct Lying {
    a: AtRestBody<f64>,
    b: AtRestBody<f64>,
    volumes: [f64; 2],
    both: f64,
}

impl Lying {
    fn new() -> Self {
        let half = clear().max(0.1);
        Self {
            a: cylinder(-half, half),
            b: block(-trim()),
            // The block's section is 1.07 m².
            volumes: [core::f64::consts::PI * 2.0 * half, 1.07 * 2.0 * trim()],
            both: shared(),
        }
    }

    /// `r` is a body of volume `want`. Within the band the faces may stand
    /// anywhere, and the oracle's own rule is good to 1e-9.
    fn builds(r: Result<topo::BooleanResult<f64>, topo::BooleanError>, want: f64, what: &str) {
        let Ok(topo::BooleanResult::Body(out)) = r else {
            panic!("{what}: builds, got {r:?}");
        };
        let pinned = topo::test_support::pinned_resolution(tol());
        let got = topo::mass_properties(&out.body, tol(), pinned).unwrap();
        let got = got.enclosure.volume;
        let slack = 1e-8 + 10.0 * Band::linear(tol()).unwrap().zero();
        assert!((got - want).abs() < slack, "{what}: {got} against {want}");
    }
}
