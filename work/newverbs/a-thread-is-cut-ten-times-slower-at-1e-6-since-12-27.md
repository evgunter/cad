---
id: a-thread-is-cut-ten-times-slower-at-1e-6-since-12-27
kind: issue
title: A cut thread is built ten times slower at 1e-6 than it was on 2026-12-27
status: dispatched
opened: 2027-01-02
priority: P1
cost: M
branch: newverbs/screw-sweep
---

`mesh::all a_threads_mesh_runs_along_its_flank::a_cut_thread_closes_against_what_cuts_it`
(a tapped plate, a die and a stud of M6, each hand) takes **342 s** at
ε = 1e-6, run on one 4-core box at opt 1 after the merge with main at
`7be8f2974de`. Before that merge (main at 2026-12-27) the 42 tests of the same
selection, this one among them, took 31 s together. At 1e-9 and 1.37e-12 they
did not slow: 44 s and 201 s, for 41 s and 197 s.

**It is the Boolean and not the mesher.** Five samples of the stack, at 45 to
75 s, stand in `geom::surfaces::inversion::restricted`; the two that were read
to the bottom come there by `topo::boolean::ops::describe_minted_edges`,
`topo::pcurves::mint::nurbs_iso_derive` and `geom_brep::edge_nurbs::chart_foot`.

**Not bisected.** The changes to `crates/geom/src/surfaces/inversion.rs` in that
range are the suspects by their place (`15edbabc8d3`, `beb07aafadb`,
`857795ede03`), and no more than that.
