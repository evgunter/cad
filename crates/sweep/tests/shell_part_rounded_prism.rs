//! **A prism with some of its bottom edges rounded shells, closed and
//! open at its top**, where a round ends on a wall that it does not meet
//! at a right angle. The round's end there is an arc of an ellipse that
//! touches the floor, so the corner the offset has to place is a touch,
//! at the tightest tolerance as at the default.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;

use geom_core::{Point2, Tol};
use sweep::blend::fillet_edges;
use sweep::test_support::{finished, prism_at};
use topo::{EdgeKey, FaceKey};

const HIGH: f64 = 0.03;
const ROUND: f64 = 0.004;

/// The area of the convex polygon `foot`, taken counterclockwise, its
/// side `i` moved in by `moved(i)`.
fn area(foot: &[[f64; 2]], moved: impl Fn(usize) -> f64) -> f64 {
    let n = foot.len();
    // Side `i` as its inward normal and the offset along it.
    let side = |i: usize| {
        let ([ax, ay], [bx, by]) = (foot[i % n], foot[(i + 1) % n]);
        let long = (bx - ax).hypot(by - ay);
        let (nx, ny) = ((ay - by) / long, (bx - ax) / long);
        (nx, ny, nx * ax + ny * ay + moved(i % n))
    };
    let corner = |i: usize| {
        let ((a, b, p), (c, d, q)) = (side(i), side(i + 1));
        let det = a * d - b * c;
        [(p * d - b * q) / det, (a * q - p * c) / det]
    };
    let twice: f64 = (0..n)
        .map(|i| {
            let ([ax, ay], [bx, by]) = (corner(i), corner(i + 1));
            ax * by - bx * ay
        })
        .sum();
    0.5 * twice
}

/// The volume over `foot`, inset by `t` all round, `high` high, the first
/// `rounds` of its bottom edges rounded at `r`: its level sections,
/// Simpson's rule in the round's angle over the round's height.
fn volume(foot: &[[f64; 2]], rounds: usize, t: f64, high: f64, r: f64) -> f64 {
    let at = |angle: f64| {
        let taken = r * (1.0 - angle.cos());
        area(foot, |i| t + if i < rounds { taken } else { 0.0 }) * r * angle.cos()
    };
    let n = 200;
    let step = FRAC_PI_2 / f64::from(n);
    let rounded: f64 = (0..=n)
        .map(|k| {
            let weight = match k {
                _ if k == 0 || k == n => 1.0,
                _ if k % 2 == 1 => 4.0,
                _ => 2.0,
            };
            weight * at(f64::from(k) * step)
        })
        .sum();
    rounded * step / 3.0 + area(foot, |_| t) * (high - r)
}

/// `foot` as a prism, its first `rounds` bottom edges rounded, shelled at
/// three thicknesses, closed and open at the top: valid at rest, meshing
/// closed, and of the closed form's volume.
fn shells(name: &str, foot: &[[f64; 2]], rounds: usize) {
    let tol = Tol::witness();
    let profile = foot.iter().map(|&[x, y]| (Point2::new(x, y), 0.0));
    let sharp = finished(name, prism_at(profile.collect(), 0.0, HIGH, tol), tol);
    let at = |v| sharp.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let side = |i: usize| {
        let ends = [foot[i], foot[(i + 1) % foot.len()]];
        let is = |v, [x, y]: [f64; 2]| {
            let p = at(v);
            (p.x - x).hypot(p.y - y) < 1e-9 && p.z.abs() < 1e-9
        };
        let on = |&e: &EdgeKey| {
            let (a, b) = sharp.edge_vertices(e).unwrap();
            ends.iter().all(|&p| is(a, p) || is(b, p))
        };
        sharp.edges().map(|(k, _)| k).find(on).expect("the side")
    };
    let edges: Vec<EdgeKey> = (0..rounds).map(side).collect();
    let round = fillet_edges(&sharp, &edges, ROUND, tol)
        .unwrap_or_else(|e| panic!("{name}, {rounds} rounds: {e}"));
    let body = finished(name, topo::Body::clone(&round.body), tol);
    let top: FaceKey = body
        .faces()
        .map(|(k, _)| k)
        .find(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if (frame.origin().z - HIGH).abs() < 1e-9 && frame.axis().z.abs() > 0.999)
        })
        .expect("the top is flat");
    for t in [0.0005, 0.002, 0.0035] {
        for (open, high) in [(vec![], HIGH - 2.0 * t), (vec![top], HIGH - t)] {
            let label = format!("{name}, {rounds} rounds, {t} m, {} open", open.len());
            let out = topo::shell_open(&body, t, &open, tol, geom_core::WorkAllowance::ONE)
                .unwrap_or_else(|e| panic!("{label}: {e}"))
                .body;
            assert_eq!(topo::validate_geometric(&out, tol), Ok(()), "{label}");
            let mesh =
                mesh::tessellate(&out, 1e-4, tol).unwrap_or_else(|e| panic!("{label}: {e:?}"));
            assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()), "{label}");
            let props =
                topo::mass_properties(&out, tol, topo::test_support::pinned_resolution(tol))
                    .unwrap_or_else(|e| panic!("{label}: {e:?}"))
                    .enclosure;
            let want =
                volume(foot, rounds, 0.0, HIGH, ROUND) - volume(foot, rounds, t, high, ROUND - t);
            assert!(
                (props.volume - want).abs() <= 1e-15 + props.volume_pad,
                "{label}: volume {} (pad {}), want {want}",
                props.volume,
                props.volume_pad,
            );
        }
    }
}

#[test]
fn a_triangle_with_some_bottom_edges_rounded_shells() {
    let foot = [[0.0, 0.0], [0.04, 0.0], [0.012, 0.036]];
    for rounds in [1, 2] {
        shells("a triangle", &foot, rounds);
    }
}

#[test]
fn a_kite_with_some_bottom_edges_rounded_shells() {
    let foot = [[0.0, -0.025], [0.02, 0.0], [0.0, 0.015], [-0.02, 0.0]];
    for rounds in [1, 2] {
        shells("a kite", &foot, rounds);
    }
}

#[test]
fn a_hexagon_with_some_bottom_edges_rounded_shells() {
    let foot: [[f64; 2]; 6] = core::array::from_fn(|k| {
        let turn = k as f64 * core::f64::consts::FRAC_PI_3;
        [0.02 * turn.cos(), 0.02 * turn.sin()]
    });
    for rounds in [1, 2] {
        shells("a hexagon", &foot, rounds);
    }
}
