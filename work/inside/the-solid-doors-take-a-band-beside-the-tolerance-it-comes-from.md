---
id: the-solid-doors-take-a-band-beside-the-tolerance-it-comes-from
kind: issue
title: The point-in-solid doors take a band beside the tolerance it comes from, and answer a wrong side at a finer one
status: open
opened: 2026-12-25
priority: P3
cost: M
---


Found on 2026-12-25 in the review of PR 10902 (its N5).

**The gap.** `point_in_solid`, `point_in_solid_of` and
`point_in_solid_faces` (`crates/topo/src/solid_contain.rs`) take a `Band`
beside `tol`, though the first is derived from the second
(`Band::linear(tol)`). So the signature admits a question with no meaning:
where a point lies in a body, at a band finer than the one that the body was
built at. An edge may stand off its face by the building band, so at a finer
one the trim is not where the door takes it to be. The door answers all the
same, and may answer a wrong side with nothing refused
(`[unrepresentable]`, `[loud-failure]`).

**Evidence.** Regions built by hand, on the tree of PR 10902: a cylinder of
radius 1 about `z`, the window `u` in `(-3, 3)`, `z` in `(0, 4)`, with a hole
of four straight edges, a tilted diamond about `(u, z) = (0.7, 1.2)` through
`(u - h, z)`, `(u, z + h)`, `(u + h, z)`, `(u, z - h)`, each corner at
`1 + off` times the wall's radius. The point asked is
`(u + 0.1 h, z + 0.1 h)` on the wall, which is in the hole, at the band
`(1e-12, 1e-11)`:

| `off` | `h` | the answer | with every edge crossed |
|---|---|---|---|
| `-5e-9` | `1e-5` to `0.5`, on lines or on splines | in the face, **wrong** | in the hole |

An outward stand goes wrong only in the least hole on lines (`h` of `1e-5`).
The door passes over an edge that its cover puts past twice the band from a
leg, which holds where every edge stands within the band's top
(`region::past_twice_the_band`), and here none does. Before PR 10902 every
edge was crossed at its foot and this case was answered right, but the
question had no more meaning then.

**No caller asks it.** Every production caller of the three doors, and of
`clearance::buried`, passes `Band::linear` of the run's `tol` (read at PR
10902).

**The fix.** The public doors take `tol` alone and derive the band.
`contain::curved_face_placement` keeps its band: `cell_region::placement_band`
hands it one finer than the run's, taken from the certified errors of the
face's own edges, at which the premise holds.

## Read 2026-12-26 (nothing run)

Production callers of the doors, by reading: in `topo`, `draft.rs`,
`separation.rs`, `census.rs`, `stands.rs`, `boolean/shell_witness.rs`; in
`sweep`, `blend/surgery.rs`, `blend/reach.rs` and `blend/reach/beside.rs`. The
doors are `pub` (`topo/src/lib.rs`), and many suites in `topo`, `sweep` and
`editor-core` name them, so most of the edit is in tests.
`region.rs`'s doc on `past_twice_the_band` cites this row by path, and has to be
re-worded with the fix. Not fixed on this tree: the three doors still take
`band` and `tol`.
