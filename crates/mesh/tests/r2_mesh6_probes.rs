//! R2 review probes for MESH-6 (PR 1545). ADDITIVE, review-only.
//!
//! A full-2π seam lives on a cylinder face, which lays no interior
//! point, and on a torus face, whose patches carry both meridians as the
//! seam and a large interior lattice. This probe separates the two by
//! counting interior lattice vertices per patch through the public API.
//!
//! Id minting order is public contract (`types::Mesh::positions`):
//! topology vertices, then per-edge chord points, then per-face
//! interior grid points. So the first id above every boundary
//! polyline's ids is the same mark `tessellate`'s census calls
//! `shared_below`, and anything at or above it is a patch's private
//! interior grid point.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use crate::common;
use common::*;
use geom_core::Tol;

/// Interior-grid vertex count per patch, and the shared mark.
fn interior_census(m: &mesh::Mesh) -> (u32, Vec<(usize, usize, usize)>) {
    let mut mark = 0u32;
    for pl in &m.boundaries {
        for i in &pl.points {
            mark = mark.max(*i + 1);
        }
    }
    let per: Vec<(usize, usize, usize)> = m
        .patches
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let mut ids: std::collections::HashSet<u32> = std::collections::HashSet::new();
            for t in &p.triangles {
                for i in t {
                    if *i >= mark {
                        ids.insert(*i);
                    }
                }
            }
            (k, p.triangles.len(), ids.len())
        })
        .collect();
    (mark, per)
}

#[test]
fn r2_interior_grid_census_over_the_corpus() {
    let bodies: Vec<(&str, topo::AtRestBody<f64>)> = vec![
        ("ball", ball()),
        ("cone", cone()),
        ("l_prism", l_prism()),
        ("washer", washer()),
        ("donut", donut()),
        ("sphere_wedge", sphere_wedge(2.0)),
        ("wedge", wedge()),
    ];
    for (name, b) in &bodies {
        for d in [0.1f64, 0.004] {
            let m = mesh::tessellate(b, d, Tol::witness()).unwrap();
            let (mark, per) = interior_census(&m);
            let tot: usize = per.iter().map(|(_, _, n)| n).sum();
            let maxp = per.iter().map(|(_, _, n)| *n).max().unwrap_or(0);
            println!(
                "R2-GRID {name} d={d} positions={} mark={mark} interior_total={tot} \
                 max_per_patch={maxp} patches={}",
                m.positions.len(),
                m.patches.len()
            );
            for (k, nt, ni) in &per {
                println!("R2-GRID   patch {k}: tris={nt} interior_grid_ids={ni}");
            }
        }
    }
}

/// Per-chord-segment use counts, split by how many DISTINCT patches
/// supply the uses. A segment with two uses from ONE patch is a face
/// that traversed its own seam both ways — the full-2π seam class, in
/// the emission, observable from outside the crate. This is also an
/// independent re-derivation of `tessellate::unpaired_chord_segment`'s
/// verdict over the whole corpus.
#[test]
fn r2_seam_and_pairing_census_over_the_corpus() {
    let bodies: Vec<(&str, topo::AtRestBody<f64>)> = vec![
        ("ball", ball()),
        ("cone", cone()),
        ("l_prism", l_prism()),
        ("washer", washer()),
        ("donut", donut()),
        ("sphere_wedge", sphere_wedge(2.0)),
        ("wedge", wedge()),
        ("cone_wedge", cone_wedge(0.05, 0.5)),
    ];
    for (name, b) in &bodies {
        for d in [0.1f64, 0.004] {
            let m = mesh::tessellate(b, d, Tol::witness()).unwrap();
            let mut mark = 0u32;
            for pl in &m.boundaries {
                for i in &pl.points {
                    mark = mark.max(*i + 1);
                }
            }
            // segment -> (total uses, uses from a single patch max, patches touching)
            let mut seg: std::collections::HashMap<(u32, u32), Vec<usize>> =
                std::collections::HashMap::new();
            for pl in &m.boundaries {
                for w in pl.points.windows(2) {
                    seg.entry((w[0].min(w[1]), w[0].max(w[1]))).or_default();
                }
            }
            for (pk, p) in m.patches.iter().enumerate() {
                for t in &p.triangles {
                    for k in 0..3 {
                        let (a, bb) = (t[k], t[(k + 1) % 3]);
                        // LINT-ONLY touch on adoption (collapsible_if);
                        // the census itself is the reviewer's, and its
                        // edge-key spelling is deliberately its own —
                        // an independent re-derivation must not share
                        // the crate's helper.
                        if a < mark
                            && bb < mark
                            && let Some(v) = seg.get_mut(&(a.min(bb), a.max(bb)))
                        {
                            v.push(pk);
                        }
                    }
                }
            }
            let mut hist: std::collections::BTreeMap<usize, usize> =
                std::collections::BTreeMap::new();
            let mut seam_segs = 0usize;
            let mut one_patch_pairs = 0usize;
            for uses in seg.values() {
                *hist.entry(uses.len()).or_insert(0) += 1;
                let distinct: std::collections::HashSet<usize> = uses.iter().copied().collect();
                if uses.len() == 2 && distinct.len() == 1 {
                    seam_segs += 1;
                    one_patch_pairs += 1;
                }
            }
            println!(
                "R2-SEAM {name} d={d} segments={} use_histogram={hist:?} \
                 seam_segments_paired_within_one_patch={seam_segs} (={one_patch_pairs})",
                seg.len()
            );
        }
    }
}
