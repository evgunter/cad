---
id: a-lune-split-by-a-vertex-on-its-rim-is-no-two-edge-lune-and-its-in-band-sliver-builds
kind: issue
title: A lune whose rim carries a vertex is a three-edge face, which tier 3 does not read at its width, so its in-band sliver builds in every cell
status: open
opened: 2026-12-05
priority: P2
cost: M
refs: [tier-3s-tie-reads-a-lunes-width-four-times-too-wide-so-a-union-keeps-an-in-band-lune, a-lune-whose-carriers-have-no-closed-form-distance-is-read-at-its-vertex]
---

Filed 2026-12-05 by the EMBEDCORNER lune-width lane, from the single FULL review of PR 8281 (MINOR-1, `review/lune-width.md` on `embedcorner/review-lune-width` at `cead2a94c`, probes in `review/lune-width-probes/`).

## Finding

`topo::tied_vertex`'s `lune` reads a pair of edges that share both ends (`Body::edge_vertices`), so a lune whose rim carries a vertex is a three-edge face (two rim arcs and the line on the partner's wall), and no pair of its edges shares both ends. At each crossing the arc piece is about `d` long, so the sine levered at it reads `d·d = 2w`, past the escalation: the pair is not even tied, and nothing reads the sliver.

**Witness** (the reviewer's `review_split_lune`): `crates/sweep/tests/a_lune_on_a_cap_reads_at_its_width.rs`'s one-cap pose with B's seam turned to `φ_B = 0` instead of 0.4, so B's rim carries vertices at `(±1, d, 0)`, one inside each lune. At `d = 1.2e-4` (width 7.2e-9) and `1.35e-4` (9.1e-9), both in band at the witness ε, all six cells build, ∪ in both orders and B ∖ A included. At `φ_B = 0.4` the same `d` refuses `Narrow(InBand)`. With the vertices off centre (`z = d/3`, `−d/2`), some cells refuse at the per-vertex `InBand` and others build. Main builds the unsplit pose at these widths too, so this is no regression, but it is the same sliver.

## Direction (review S10)

A lune is a fact of a face, but it is read inside tier 3's vertex-pair loop. A face-level reading of each thin face's width, its boundary read as two chains between the two points where they meet, would see the three-edge sliver. It would also remove the double refusal of one lune at both its vertices (review NOTE-1). `geom_brep::span_height` reads one span against one carrier, so a chain needs either one reading per piece against the other chain's carriers or a chain-level form.
