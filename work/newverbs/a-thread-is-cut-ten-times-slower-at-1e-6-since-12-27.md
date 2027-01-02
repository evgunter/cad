---
id: a-thread-is-cut-ten-times-slower-at-1e-6-since-12-27
kind: issue
title: A cut thread is built ten times slower at 1e-6 than it was on 2026-12-27
status: closed
opened: 2027-01-02
closed: 2027-01-02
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

## Cause

PR 11775 (`282778be975`): a 2.2-turn M6 thread taken out of a 1 mm plate
(release, opt 1, ε 1e-6) takes 0.35 s on its first parent and 183 s with it.
It completes the spline faces beside a cut's edges before it describes those
edges. Each cut edge states a row of the thread's wall, and the describer
moves that statement to the slot of the cut piece of the wall. Completed
before the move, the piece read a statement of another wall, and placed both
ends of the edge by a search of its whole chart: 16 searches, of about 90
cells each at 1e-9 and 285 to 2,900 at 1e-6, where the ball is 1,000 times as
wide.

`crates/geom/src/surfaces/inversion.rs` is not the cause: PR 12337, which
this row suspected, took the same cut from 169 s to 28 s.

## Done

The Boolean's `describe_minted_edges` moves the statements first, before it
completes the faces. The same cut takes 0.43 s at 1e-6. `derive_chart_foot` reports a screw's wall as a
general route, so the tests of `screw_walls_cut_square` fail if a square cut
asks for such a search again. What a cut of many turns still costs over
2026-12-27 is
`a-square-cut-of-a-long-thread-costs-nearly-twice-what-it-did`.
