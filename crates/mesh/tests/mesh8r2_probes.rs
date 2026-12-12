//! **R2 review probes for MESH-8** (issue 868, which moved three
//! input-quality detectors out of the walk). Independent instruments,
//! written to falsify the PR's claims rather than to re-assert them.
//!
//! Every row here PRINTS what it measured; the assertions are only on
//! the parts a reviewer is confident about, so a row that goes red is
//! a finding and not a re-baselining chore.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

// `tests/common/` is named because `witness_bodies` and the shared tolerance live
// there. A marker's own file is implicit; a sibling helper module is not.
test_utils::gated_to![
    "crates/mesh/src/",
    "crates/topo/src/splitting/",
    "crates/mesh/tests/common/",
];

use crate::common;
use common::*;
use geom_core::Tol;

// ---------------------------------------------------------------
// D9: an INDEPENDENT byte digest (claim 4)
// ---------------------------------------------------------------

/// A different mixer from `r2_bytes`' FNV-1a, on purpose: two
/// instruments agreeing is evidence, one instrument run twice is a
/// tautology. 64-bit xorshift-multiply over every position bit
/// pattern, every index and every boundary id, order-sensitive.
fn mixdigest(words: impl IntoIterator<Item = u64>) -> u64 {
    let mut h: u64 = 0x243f_6a88_85a3_08d3;
    for w in words {
        h ^= w.wrapping_add(0x9e37_79b9_7f4a_7c15);
        h = h.rotate_left(23).wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 29;
    }
    h
}

fn body_tour() -> Vec<(&'static str, topo::AtRestBody<f64>)> {
    vec![
        ("ball", ball()),
        ("cone", cone()),
        ("l_prism", l_prism()),
        ("washer", washer()),
        ("donut", donut()),
        ("sphere_wedge", sphere_wedge(2.0)),
        ("cone_wedge", cone_wedge(2.0, 1.3)),
        ("rounded_prism", rounded_prism()),
        ("holed_prism", holed_prism()),
        ("wedge", wedge()),
        ("axis_wedge", axis_wedge()),
    ]
}

/// **The D9 leg, independently.** Print one line per (body, δ): the
/// counts and a digest over the mesh's bytes. The detectors gated
/// nothing, so every line must be identical at the merge base and at
/// the head — diff the two runs' output.
#[test]
fn r2r_independent_byte_digest() {
    println!("# eps = {:e}", Tol::witness().eps());
    for (name, b) in body_tour() {
        for d in [0.1f64, 0.02, 0.004] {
            let m = mesh::tessellate(&b, d, Tol::witness()).unwrap();
            let mut words: Vec<u64> = Vec::new();
            for p in &m.positions {
                words.push(p.x.to_bits());
                words.push(p.y.to_bits());
                words.push(p.z.to_bits());
            }
            let mut tris = 0usize;
            for patch in &m.patches {
                tris += patch.triangles.len();
                for t in &patch.triangles {
                    words.extend(t.iter().map(|i| u64::from(*i)));
                }
            }
            for pl in &m.boundaries {
                words.push(pl.points.len() as u64);
                words.extend(pl.points.iter().map(|i| u64::from(*i)));
            }
            println!(
                "DIGEST {name} d={d} pos={} tri={tris} bnd={} h={:016x}",
                m.positions.len(),
                m.boundaries.len(),
                mixdigest(words)
            );
        }
    }
}

// ---------------------------------------------------------------
// Issue 1571's body through `tessellate` — the BEFORE/AFTER row
// (claims 5 and 8)
// ---------------------------------------------------------------
