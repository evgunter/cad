---
id: the-topo-readers-of-a-conics-position-ask-the-polynomial
kind: unit
title: topo's readers of where a conic is ask the polynomial along a conic, not its centre or frame
status: closed
opened: 2026-12-13
closed: 2026-12-14
priority: P1
cost: H
parent: the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre
branch: conic/poly-topo
---


Cut by the CONIC orchestrator on 2026-12-13 from `the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre`, whose lane (`conic/polynomial`) builds the position and the polynomial along a conic and moves the certified lane onto it. This unit moves topo's readers on that row's list onto the polynomial, stacked on `conic/polynomial`: `ring_path.rs` `plane`, `misses_in_plane`, `plane_roots`, `path_parity`, `path_resolution`, `plane_torus`; `splitting/section.rs` `plane_section`; `splitting/section_loops.rs` `whole_conic_principal`, `line_clears_conic`, `conics_clear`; `shell.rs` `cut_counting`; `census/depth_gap.rs` `face_read`; `readback.rs` `edge_pose`; `boolean/join.rs` `bool_connect`, `germ_section_loops`, `pk_section`; `boolean/vtxfac.rs` `read_vertex_on_face`; `injective.rs` `planes_through`.

Riding along (the same functions): `a-section-arcs-plane-in-the-ring-path-is-stated-at-the-conics-derived-centre`, `a-line-or-a-conic-nested-against-a-far-centred-conic-is-cleared-on-terms-that-cancel-at-the-far-scale`, and the depth-gap half of `the-arc-cover-misses-a-far-centred-arc-by-its-centres-rounding-and-the-depth-gap-decides-on-it`.

Settles when no function above reads a conic's centre or frame to find a position (its `#[expect]`s gone and the gate's pins fallen with them), and every verdict that moved was judged against an oracle in the PR.

## Closed (2026-12-14, PR 9144)

**Moved onto the polynomial or the gated doors.**
- `ring_path` `plane` and the join's edge plane read the conic's plane through the gated `Conic::plane()`, in one counted scope (`ring_path::conic_plane`). No `data()` read is left.
- `shell::cut_counting`'s roots go through the first degree's belly, with a row (`a_cut_beside_a_discs_crest_keeps_its_half_chord`) that goes red under `roots(0)`.
- `depth_gap`'s row now pins the admission promise: no clear inside the zero band, over a quarter-ε ladder, with two mutants red.
- The pins moved: `conic-centre-reads` `join.rs` 1 → 0, `ring_path.rs` 10 → 8, `shell.rs` and `section_loops.rs` 1 → 0; `system-libm-scopes` likewise.

**Carried elsewhere:**
- The `Centre` callers (readback `edge_pose`, `plane_section`, `germ_section_loops`, `pk_section`, injective's sphere on a circle's axis, `path_parity`'s meridian-crest plane, `depth_gap::read_under`'s site): `topos-reporters-and-turning-axes-of-a-conic-read-its-centre-and-wait-on-the-centre-datum` (P2).
- The two-conic comparisons (`misses_in_plane`, injective `planes_through`): converted by `conic/three-doors` (PR 9157).
- `path_resolution`'s circle centres stay among its charged terms while the crest arm, `coplanar_apart` and `misses_in_plane` read them. They go with the Level row (`the-level-of-one-conic-along-another-is-a-second-degree-two-reading-beside-conicpoly`).
- Conic × conic nesting at the far scale has no reproduction through `curve_pair::meet`: `a-line-or-a-conic-nested-against-a-far-centred-conic-is-cleared-on-terms-that-cancel-at-the-far-scale` (P3). The line half closes on `meet`'s evidence, in the PR body.

**Filed by the unit:**
- `an-ellipse-edges-plane-is-stated-at-the-arcs-rounded-midpoint-not-at-its-stored-point` (P2);
- `a-first-harmonics-roots-are-read-by-a-clamped-acos-that-loses-the-half-chords-digits-near-an-extreme` (P3).

