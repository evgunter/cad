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
/// whichever way the two run. Inside the outer loop the fill would also
/// fail its hand, so this row cannot tell the ring rule from the fill
/// check renamed; the ring outside the outer loop (below) can. Red where
/// the lane reports it under the chord words.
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

/// **A ring wound with its outer loop refuses wherever it lies**: the
/// unit ring beside the square, outside it, fills on the outer loop's
/// hand, so the fill check passes it, and the ring rule read before the
/// fill (`region::require_ring_against_outer`) is what refuses. Red
/// where the planar lane reads the rule only after a failed fill (it
/// then meshes area 17).
#[test]
fn a_ring_wound_with_its_outer_loop_outside_it_refuses_as_orientation() {
    let ring = [[5.0, 1.0], [6.0, 1.0], [6.0, 2.0], [5.0, 2.0]];
    let got = area(&[&OUTER, &ring]);
    assert!(
        matches!(got, Err(TessellateError::TrimLoopOrientation { .. })),
        "{got:?}"
    );
}

/// **A clockwise island inside a clockwise ring refuses under the chord
/// words.** No ring winds with the outer loop, so the ring rule passes;
/// the fill marks the island's inside as face, on the other hand from
/// the outer loop's. No δ cures it: the words are wrong for this input,
/// which no valid face is (a ring inside a ring); its record is
/// `a-ring-nested-in-a-ring-refuses-under-the-chord-words`. Red where the
/// lane meshes it, or names it otherwise.
#[test]
fn a_clockwise_island_inside_a_clockwise_ring_refuses_as_chords() {
    let big = [[0.0, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]];
    let ring = reversed(&[[1.0, 1.0], [7.0, 1.0], [7.0, 7.0], [1.0, 7.0]]);
    let island = reversed(&[[3.0, 3.0], [5.0, 3.0], [5.0, 5.0], [3.0, 5.0]]);
    let got = area(&[&big, &ring, &island]);
    assert!(
        matches!(got, Err(TessellateError::ChordedLoopsDoNotBoundFace { .. })),
        "{got:?}"
    );
}

/// **A retraced ring meshes as its square.** A ring out along a
/// 12-chord arc and back through the same points has no area, so no
/// orientation to read against the outer loop's, and its sides, each
/// traversed twice, bound nothing: the face meshes as the square, area
/// 16. Placed where a sum about any one of its points rounds to a sign.
/// Red where the orientation read is not exact (the ring then reads a
/// sign, and about half the time the outer loop's).
#[test]
fn a_retraced_ring_meshes_as_its_square() {
    for place in 0..8_i32 {
        let (cu, cv) = (1.3 + 0.17 * f64::from(place), 1.1 + 0.23 * f64::from(place));
        let out: Vec<[f64; 2]> = (0..=12_i32)
            .map(|k| {
                let t = 1.3 * f64::from(k) / 12.0 + 0.4 * f64::from(place);
                [cu + 0.4 * libm::cos(t), cv + 0.4 * libm::sin(t)]
            })
            .collect();
        let back = out[1..out.len() - 1].iter().rev().copied();
        let ring: Vec<[f64; 2]> = out.iter().copied().chain(back).collect();
        let a = area(&[&OUTER, &ring]).unwrap_or_else(|e| panic!("place {place}: refused {e:?}"));
        assert!((a - 16.0).abs() < 1e-12, "place {place}: area {a}");
    }
}
