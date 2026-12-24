---
id: a-freed-vertexs-import-path-is-reached-by-no-row
kind: issue
title: A vertex freed by the spline lane's escalation: its import path (rooted, the vertex loop, footed, the at-rest gate) is reached by no row
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Found by the review of PR 9200 (SCALAR, `scalar/the-door-takes-the-enclosure`), filed there on this program's ground (`crates/step-import/src/build.rs`).

PR 9200 makes `topo::root_along` turn every escalation of the spline lane (a plane's root along a spline carrier) into `CornerVerdict::Undecided`, and step-import's `root_read` read it as `RootRead::Decided`: the construction fixes nothing, and the vertex is left free. The three kinds are a tangency's band reading, an end window beside a found root, and the storing door's band readings of a transverse root. Its rows stop at the root's reading, `root_read(root_on(..))`:

- `build::tests::a_spline_edges_band_reading_against_a_plane_frees_the_vertex`;
- `build::tests::a_transverse_root_beside_an_end_window_frees_the_vertex`.

No row runs the rest of the import for such a vertex:
- `rooted` returning `Rooted::Unfixed`;
- the vertex loop's `singular_point`, else `footed`;
- the at-rest gate's check 3 (planar-face corners) or check 2 (an incident edge's endpoint pinning) on the footed vertex.

The shape that reaches it is a solid whose spline edge is tangent to a third plane face at a vertex. No file in the corpus has one, and hand-writing a valid STEP solid for it was more than PR 9200 could take.

The row this item wants is that file, or a round trip of a body built with that shape: export to STEP, import, and assert the vertex is footed and the body passes `topo::finish`.
