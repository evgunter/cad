---
id: the-topo-readers-of-a-conics-position-ask-the-polynomial
kind: unit
title: topo's readers of where a conic is ask the polynomial along a conic, not its centre or frame
status: dispatched
opened: 2026-12-13
priority: P1
cost: H
parent: the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre
branch: conic/poly-topo
---


Cut by the CONIC orchestrator on 2026-12-13 from `the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre`, whose lane (`conic/polynomial`) builds the position and the polynomial along a conic and moves the certified lane onto it. This unit moves topo's readers on that row's list onto the polynomial, stacked on `conic/polynomial`: `ring_path.rs` `plane`, `misses_in_plane`, `plane_roots`, `path_parity`, `path_resolution`, `plane_torus`; `splitting/section.rs` `plane_section`; `splitting/section_loops.rs` `whole_conic_principal`, `line_clears_conic`, `conics_clear`; `shell.rs` `cut_counting`; `census/depth_gap.rs` `face_read`; `readback.rs` `edge_pose`; `boolean/join.rs` `bool_connect`, `germ_section_loops`, `pk_section`; `boolean/vtxfac.rs` `read_vertex_on_face`; `injective.rs` `planes_through`.

Riding along (the same functions): `a-section-arcs-plane-in-the-ring-path-is-stated-at-the-conics-derived-centre`, `a-line-or-a-conic-nested-against-a-far-centred-conic-is-cleared-on-terms-that-cancel-at-the-far-scale`, and the depth-gap half of `the-arc-cover-misses-a-far-centred-arc-by-its-centres-rounding-and-the-depth-gap-decides-on-it`.

Settles when no function above reads a conic's centre or frame to find a position (its `#[expect]`s gone and the gate's pins fallen with them), and every verdict that moved was judged against an oracle in the PR.
