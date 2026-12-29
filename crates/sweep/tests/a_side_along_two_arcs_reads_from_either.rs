//! **Two faces that share a circle in two arcs answer alike however their
//! edges are listed and wherever their loops are entered.** Both orders come
//! from a body's keys, which any edit upstream moves.
//!
//! The body is a drum under a slanted cut, joined with a ring whose tube
//! crosses the slanted rim a millimetre deep. The ring's face is two halves of
//! its tube, which share one of the tube's circles in two arcs, the drum having
//! taken the stretch between. At the arcs' common vertex each half is read by
//! the side along both (`topo`'s `injective::seam_params`), and by nothing else
//! in a cell of any size.
//!
//! At ε 1e-6 the march's tube straddles and the union does not build
//! (`work/secttorus/the-torus-doors-tube-straddles-transverse-poses-at-a-coarse-band.md`).
//!
//! At `f64` alone: at `Interval` no march carries the slanted cut across the
//! ring, so the union refuses `NoLane`. The reader's own rows
//! (`topo`'s `seam_rows`) read a row known to a bracket.

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::ellipse_torus::{corner_torus, drum_lower};
use geom_core::{Band, Tol};
use sweep::test_support::finished;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded_listed};
use topo::{Body, FaceKey};

/// **The ring's two faces are `Embedded` in every listing of their edges and
/// from every start of their loops.** The listings are the keys' order and its
/// reverse, one for each face: every two edges of a face in both orders, and
/// every two of one face against either order of the other's. The starts are
/// every half-edge of the longer loop.
///
/// Red where a side along two arcs has its parameters by one of them alone,
/// whose row must hold the other's exactly.
#[test]
fn a_rings_two_faces_have_one_verdict_however_they_are_listed() {
    const LONGEST: usize = 8;
    let tol = Tol::witness();
    let (drum, ring) = (
        finished("the drum", drum_lower(), tol),
        finished("the ring", corner_torus(0.3, 0.05, 1.05, -1e-3), tol),
    );
    let joined = match topo::union(&drum, &ring, tol) {
        Err(topo::BooleanError::GermSectionUnbuilt {
            why: topo::SectionUnbuilt::Carry(geom_brep::CarryRefusal::March(march)),
            ..
        }) if tol.eps() == 1e-6 && march.tube_enclosure_undecided() => {
            test_utils::vacuity::stood_down("the ring", "its faces' verdicts, at ε 1e-6");
            return;
        }
        joined => joined.unwrap(),
    };
    let joined = joined.body().unwrap().body.clone().into_body();
    let halves: Vec<FaceKey> = joined
        .faces()
        .map(|(face, _)| face)
        .filter(|&face| {
            let surface = joined.face(face).unwrap().surface().unwrap();
            matches!(surface, geom::Surface::Torus { .. })
        })
        .collect();
    let &[one, other] = halves.as_slice() else {
        panic!("the ring is two faces, got {halves:?}");
    };
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let band = Band::linear(tol).unwrap();
    let mut refused = Vec::new();
    let mut ask = |what: &str, body: &Body<f64>, reversed: [bool; 2]| {
        let of = topo::validate::geometric(body, tol).unwrap();
        let listed = |face: FaceKey, n: usize| -> Vec<usize> {
            assert!(n <= LONGEST, "{n} edges");
            if reversed[usize::from(face == other)] {
                (0..n).rev().collect()
            } else {
                (0..n).collect()
            }
        };
        let verdict = embedded_listed(&of, vec![one, other], band, budgets, listed).verdict;
        if !matches!(verdict, Embedding::Embedded) {
            refused.push(format!("{what}: {verdict:?}"));
        }
    };
    for reversed in [[false, false], [true, true], [true, false], [false, true]] {
        ask(&format!("reversed {reversed:?}"), &joined, reversed);
    }
    for start in 1..LONGEST {
        let mut entered = joined.clone();
        topo::test_support::enter_loops_further_on(&mut entered, start);
        ask(&format!("entered {start} on"), &entered, [false; 2]);
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}
