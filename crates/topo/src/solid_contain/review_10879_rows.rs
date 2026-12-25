//! **Review of PR 10879**: the edges a ray is tried against, read off the
//! faces it crosses, against main's own pass over the arena, over bodies
//! of many solids and shells and any choice of faces.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;

use geom_core::Tol;
use geom_core::interval::Interval;
use test_utils::fuzz::Rng;

use super::*;
use crate::test_support_fixtures::{brick, holed_block, seamed_drum, seamless_drum};

/// Several solids in one arena: bricks that share a face's plane or an
/// edge's line with the next, one within another, a block with rings,
/// and drums with a seam and without.
fn many<T: Decide + crate::props::AtRestPolicy>(tol: Tol) -> Body<T> {
    let unit = (0.0, 1.0);
    let mut body = brick::<T>(unit, unit, unit, tol);
    for other in [
        brick::<T>((1.0, 2.0), unit, unit, tol),
        brick::<T>((2.0, 3.0), (1.0, 2.0), unit, tol),
        brick::<T>((0.25, 0.75), (0.25, 0.75), (0.25, 0.75), tol),
        holed_block::<T>(6.0, &[1.5, 4.5], tol),
        seamed_drum::<T>(1.0, 2.0, tol),
        seamless_drum::<T>(1.0, 2.0, tol),
    ] {
        crate::graft_disjoint_all_keyed(&mut body, &other).unwrap();
    }
    body
}

fn is_the_arenas_pass<T: Decide + crate::props::AtRestPolicy>() {
    let body = many::<T>(Tol::witness());
    let all: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
    let mut rng = Rng::from_seed(10879);
    for round in 0..400 {
        // From a few faces to nearly all of them.
        let keep = 1 + round % 10;
        let faces: BTreeSet<FaceKey> = all
            .iter()
            .copied()
            .filter(|_| rng.below(10) < keep)
            .collect();
        let pass: Vec<_> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (a, b) = crate::readback::edge_sides(&body, e).unwrap().faces();
                faces.contains(&a) && faces.contains(&b)
            })
            .collect();
        let read: Vec<_> = edges_between(&body, &faces).into_iter().collect();
        assert_eq!(read, pass, "round {round}");
    }
}

#[test]
fn a_rays_edges_are_the_arenas_pass_over_many_solids() {
    is_the_arenas_pass::<f64>();
    is_the_arenas_pass::<Interval>();
}
