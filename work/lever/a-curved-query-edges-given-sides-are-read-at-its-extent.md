---
id: a-curved-query-edges-given-sides-are-read-at-its-extent
kind: issue
title: A curved query edge's given sides are read at its extent while the cone reads the edge over its reach
status: open
opened: 2026-12-19
priority: P2
cost: M
---



Filed from the Boolean's cones unit (`the-booleans-cones-take-the-direction-picture`). The gathered cone now reads a curved bound over its reach from the vertex at both bounds (`link::Dir::of_bound`, `crates/topo/src/link/dir.rs`). The sides a site hands the cone with the edge are still read by `bound_side::read` at `BoundSupport::lever()`, which for a curved edge is its extent from below:

- `boolean::vtxfac::cone_classes` hands a touched face's side through `sectors::given_side` (`crates/topo/src/boolean/vtxfac.rs:608`, and `PierceDatum::touched_side` at `vtxfac.rs:339`);
- `boolean::recl::resolve_edge_edge` hands each sheet's side through `sheet_side` (`crates/topo/src/boolean/recl.rs:523`, called at `recl.rs:1859`) and a held face's through `face.datum.given` (`recl.rs:1865`);
- both go through `sectors::given_side_read` (`crates/topo/src/boolean/sectors.rs:775`) into `bound_side::read`.

So inside one `reads_tied` call one edge is read at two lengths: its given sides at its extent (20 in the oblique rim's row, `star::departure::tests::a_curved_bound_is_levered_at_its_reach_from_the_vertex`), its turns over its reach (√101 to 11). Where the two disagree on a plane side, the given side wins.

This is the bound-side reading's lever, which `the-bound-side-reading-takes-the-departure-record` (part B) moves onto the departure record (its first bullet, `Departure::support` read by `bound_side::read`). Wanted: the given sides read over the same reach the cone reads the edge at, with a row where a curved edge's side of a face is in band at its extent and decided over its reach (or the reverse), through `cone_classes`; or this folded into part B's acceptance.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
- 2026-12-28: `link::Cone::crossing_at_a_shared_ray` (PR 11904) places a crossing by an edge's sides of two faces, and so takes a given side only where the cone's own reading of it, over the reach, is decided. The row `vtxfac::tests::a_vertexs_curved_edge_is_read_over_its_reach_at_both_bounds` goes red without that. Once the given sides are read over the reach, the condition has nothing left to do.
