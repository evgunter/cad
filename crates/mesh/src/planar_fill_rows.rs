//! **Chart rows for the fill's hand** (`region::require_fill_bounds_face`)
//! on the planar lane: which loops it reads, which it skips, and the name
//! a face refuses under when its loops contradict each other.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::{PatchVertex, triangulate_chart};
use crate::types::TessellateError;
use topo::FaceKey;

/// The square `[0, 4]²`, counter-clockwise, as ids 0..4.
const OUTER: [[f64; 2]; 4] = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];

/// Triangulates `walks` (outer first), each numbered on from the last,
/// and answers the kept triangles' total area.
fn area(walks: &[&[[f64; 2]]]) -> Result<f64, TessellateError> {
    let (mut ids, mut polys, mut at) = (Vec::new(), Vec::new(), Vec::new());
    for w in walks {
        let n = at.len() as u32;
        ids.push((n..n + w.len() as u32).collect::<Vec<_>>());
        polys.push(w.to_vec());
        at.extend_from_slice(w);
    }
    let tris = triangulate_chart(FaceKey::default(), &ids, &polys)?;
    Ok(tris
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|v| match v {
                PatchVertex::Shared(id) => at[id as usize],
                other => panic!("{other:?}"),
            });
            ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2.0
        })
        .sum())
}

fn reversed(w: &[[f64; 2]]) -> Vec<[f64; 2]> {
    w.iter().rev().copied().collect()
}

/// **A ring wound with its outer loop refuses `TrimLoopOrientation`**,
/// the chart lane's name for loops that contradict each other, whichever
/// way the two run: the fill holes it all the same, so its sides have
/// the inside on the other hand from the outer loop's. It pins the name:
/// red where the lane reports the failed hand under the chord words, or
/// does not read the hand at all.
#[test]
fn a_ring_wound_with_its_outer_loop_refuses_as_orientation() {
    let ring = [[1.0, 1.0], [2.0, 1.0], [2.0, 2.0], [1.0, 2.0]];
    for (what, outer, ring) in [
        ("both counter-clockwise", OUTER.to_vec(), ring.to_vec()),
        ("both clockwise", reversed(&OUTER), reversed(&ring)),
    ] {
        assert!(
            matches!(
                area(&[&outer, &ring]),
                Err(TessellateError::TrimLoopOrientation { .. })
            ),
            "{what}: {:?}",
            area(&[&outer, &ring])
        );
    }
}

/// **A side two loops share is not read for its hand.** A ring sharing
/// part of the outer loop's bottom side splits it into sub-edges of
/// counts 1, 2 and 1; the middle one has the outside on both hands. The
/// face meshes as the square less the notch, area 15. Red where the
/// hand check reads a side traversed twice.
#[test]
fn a_notch_sharing_a_side_with_its_outer_loop_meshes() {
    let notch = [[1.5, 0.0], [1.5, 1.0], [2.5, 1.0], [2.5, 0.0]];
    let a = area(&[&OUTER, &notch]).unwrap_or_else(|e| panic!("refused: {e:?}"));
    assert!((a - 15.0).abs() < 1e-12, "area {a}");
}
