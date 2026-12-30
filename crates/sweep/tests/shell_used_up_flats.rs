//! **A shell whose wall uses up a flat face**: a chamfer narrower than the
//! wall leaves the hollow a sharp edge there, and is no reason to refuse.
//!
//! No volume here comes from the shell: a hollow is a box, or a box less what
//! the drawing takes off it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol};
use sweep::blend::chamfer_edges;
use sweep::test_support::{block, finished};
use topo::{Body, EdgeKey, EdgeOrigin, ShellError, VertexOrigin};

type Solid = topo::AtRestBody<f64>;

/// The block, and its wall.
const BLOCK: [f64; 3] = [6.0, 4.0, 3.0];
const WALL: f64 = 0.2;

/// Below this leg, the hollow has no face for a chamfer of 45 degrees: the
/// chamfer moves in by the wall, and the sharp edge by `√2` of it.
fn limit() -> f64 {
    WALL * (2.0 - 2.0_f64.sqrt())
}

fn volume(body: &Solid) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume
}

fn shelled(body: &Solid) -> Result<topo::Shelled<f64>, ShellError<f64>> {
    topo::shell(body, WALL, Tol::witness(), geom_core::WorkAllowance::ONE)
}

/// The edges of the block whose places `take` says yes to: by which axis they
/// run along, and which end of the other two axes they are at.
fn edges(body: &Solid, take: impl Fn(usize, [bool; 2]) -> bool) -> Vec<EdgeKey> {
    let at = |v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let of = |p: Point3<f64>| [p.x, p.y, p.z];
    let mut found = Vec::new();
    for (edge, _) in body.edges() {
        let (a, b) = body.edge_vertices(edge).unwrap();
        let (a, b) = (of(at(a)), of(at(b)));
        let along = (0..3).find(|&i| (a[i] - b[i]).abs() > 1e-9).unwrap();
        let mut ends = (0..3).filter(|&i| i != along).map(|i| a[i] > 1e-9);
        if take(along, [ends.next().unwrap(), ends.next().unwrap()]) {
            found.push(edge);
        }
    }
    found
}

fn chamfered(take: impl Fn(usize, [bool; 2]) -> bool, leg: f64) -> Solid {
    let tol = Tol::witness();
    let [w, d, h] = BLOCK;
    let sharp = finished("the block", block::<f64>(w, d, h, tol), tol);
    let broken = chamfer_edges(&sharp, &edges(&sharp, take), leg, tol).unwrap();
    finished("the chamfered block", Body::clone(&broken.body), tol)
}

/// The hollow of the sharp block.
fn sharp_hollow() -> f64 {
    BLOCK.iter().map(|side| side - 2.0 * WALL).product()
}

/// Which edges a row breaks.
type Take = fn(usize, [bool; 2]) -> bool;

const ONE: Take = |along, ends| along == 0 && ends == [false, false];
const TWO_THAT_MEET: Take = |along, ends| along < 2 && ends == [false, false];
const THREE_AT_A_CORNER: Take = |_, ends| ends == [false, false];
const ROUND_THE_FOOT: Take = |along, ends| along < 2 && !ends[1];
const EVERY: Take = |_, _| true;

const TAKES: [(&str, Take, usize); 5] = [
    ("one", ONE, 1),
    ("two that meet", TWO_THAT_MEET, 2),
    ("three at a corner", THREE_AT_A_CORNER, 3),
    ("round the foot", ROUND_THE_FOOT, 4),
    ("every", EVERY, 12),
];

/// **A chamfer narrower than the wall leaves a sharp hollow**: one, and
/// chains of them round one corner and round them all.
#[test]
fn a_chamfer_that_the_wall_uses_up_leaves_the_hollow_sharp() {
    for (what, take, broken) in TAKES {
        for leg in [0.03, 0.08, 0.99 * limit()] {
            let body = chamfered(take, leg);
            let made = shelled(&body).unwrap_or_else(|e| panic!("{what} at {leg}: {e}"));
            let wall = volume(&made.body);
            let want = volume(&body) - sharp_hollow();
            assert!((wall - want).abs() < 1e-9, "{what} at {leg}: {wall}, {want}");
            let naming = &made.naming;
            let new = |o: &EdgeOrigin| matches!(o, EdgeOrigin::Met(_));
            let new = naming.inner_edges.iter().filter(|(_, o)| new(o)).count();
            assert_eq!(new, broken, "{what} at {leg}");
            assert_eq!(naming.inner_edges.len(), 12, "{what} at {leg}");
            assert_eq!(naming.inner_vertices.len(), 8, "{what} at {leg}");
            assert_eq!(naming.inner.len(), 6, "{what} at {leg}");
            let met = |o: &VertexOrigin| matches!(o, VertexOrigin::Met(at) if at.len() == 3);
            assert!(naming.inner_vertices.iter().any(|(_, o)| met(o)), "{what}");
        }
    }
}

/// **A chamfer wider than that keeps its face in the hollow**, to its volume:
/// the block's hollow less a prism whose leg is the drawn one less what the
/// wall takes off it.
#[test]
fn a_chamfer_past_the_limit_keeps_its_face() {
    for leg in [1.01 * limit(), 0.12, 0.3] {
        let body = chamfered(ONE, leg);
        let made = shelled(&body).unwrap_or_else(|e| panic!("{leg}: {e}"));
        let inner = leg - limit();
        let hollow = sharp_hollow() - 0.5 * inner * inner * (BLOCK[0] - 2.0 * WALL);
        let (wall, want) = (volume(&made.body), volume(&body) - hollow);
        assert!((wall - want).abs() < 1e-9, "{leg}: {wall}, {want}");
        let kept = made.naming.inner_edges.iter();
        assert!(kept.into_iter().all(|(_, o)| o.edge().is_some()), "{leg}");
    }
}
