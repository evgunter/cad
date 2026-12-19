//! **A blend's finish carries the faces it leaves as they were**
//! (`[topology.tiers]`'s carry): a cube with one top edge filleted. The
//! two faces on the edge and the two ends its fillet rounds are trimmed
//! and the fillet is new; the back and the bottom are kept, and every
//! pair of them is carried.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use sweep::blend::fillet_edges;
use sweep::test_support::{at_rest, cube};
use topo::{Body, EdgeKey};

/// The pairs of `n` faces, a face against itself one.
const fn pairs(n: usize) -> usize {
    n * (n + 1) / 2
}

/// The edge of `body` between the points `a` and `b`.
fn edge_between(body: &Body<f64>, a: [f64; 3], b: [f64; 3]) -> EdgeKey {
    let at = |v, q: [f64; 3]| {
        let p = body
            .get_point(body.get_vertex(v).expect("a vertex").point)
            .expect("a point");
        (p.x - q[0]).abs() < 1e-9 && (p.y - q[1]).abs() < 1e-9 && (p.z - q[2]).abs() < 1e-9
    };
    body.edges()
        .map(|(k, _)| k)
        .find(|&k| {
            let (s, t) = body.edge_vertices(k).expect("an edge's ends");
            (at(s, a) && at(t, b)) || (at(s, b) && at(t, a))
        })
        .expect("the edge")
}

#[test]
fn a_filleted_cube_edge_carries_the_back_and_the_bottom() {
    let tol = Tol::witness();
    let body: Body<f64> = cube(1.0, tol);
    let edge = edge_between(&body, [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]);
    let operand = at_rest(&body, tol);
    let before = topo::pairs_asked_on_this_thread();
    let out = fillet_edges(&operand, &[edge], 0.1, tol).expect("the edge fillets");
    let asked = usize::try_from(topo::pairs_asked_on_this_thread() - before).expect("a count");
    let n = out.body.faces().count();
    assert_eq!(n, 7, "the cube and its fillet");
    assert_eq!(
        asked,
        pairs(n) - pairs(2),
        "every pair but the back's and the bottom's"
    );
}
