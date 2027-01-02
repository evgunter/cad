---
id: an-edge-between-near-parallel-records-stores-the-intersection-of-a-pair-whose-line-runs-elsewhere
kind: issue
title: An edge between two near-parallel plane records stores Intersection of their pair, whose own line runs a unit away, certified within band
status: open
opened: 2026-12-11
priority: P1
cost: M
branch: topo/line-in-two-planes-build
---

Found by ONEROUND on 2026-12-05 (PR 8330's walled body) and measured on `origin/main` at `c87e3da600` on 2026-12-11. It is the same, byte for byte, on `877b48a052`, before main's `[topo.one-record]` landed. `[simple.conditioned]`: a description names what the edge is, and this one names a pair whose line is a unit away.

## The body

- **A:** three solids united:
  - a slab x in [-50, 1], y in [0, 1], z from -1 to a top leaning 0.3 eps per unit (z = 3e-10 * x at eps 1e-9);
  - a wall [1, 2] x [0, 1] x [-1, 1];
  - a level slab x in [2, 53] with its top at z = 0.
- **B:** the block [1, 2] x [0, 1] x [0, 1], the wall's top half.
- **A minus B** builds: 7 faces, volume 103, tier 3 green.

## What is measured

- **Edge 3v5:** between the leaning top (record 7v1, the plane z = 3e-10 * x) and the pit's floor, merged with the level top onto record 14v1 (z = 0, x in [1, 53]). Its vertices are (1, 0, 3.0e-10) and (1, 1, 3.0e-10).
- **Its stored description:** `Intersection { pair: {7v1, 14v1}, selector: Witness(1, 0.5, 3e-10) }`. Its carrier is the line through the two vertices; its certificate's `max_residual` is 3.0000000248e-10, inside eps.
- **The pair's own line runs at x = 0, a full unit from the edge.** A reader that re-derives the edge from its description (a re-chart, a restatement, an export writing the pair) lands at x = 0.
- **The finish's maximal-faces reading of the two faces:** `pair_continues` is `Ok(false)`, definitely apart, so nothing at the finish reads the edge.

Pinned by `two_long_tops_beside_a_wall::the_cut_floors_edge_stores_the_pair_of_two_near_parallel_records` (topo), which names this row and goes red when the description changes.

## Which door minted it

**`describe_edges` (`crates/topo/src/boolean/ops.rs`), called by `Body::merge_coplanar_faces` for the boundary of the faces that it kept.** Traced on 2026-12-26 on `a9d6ccf026`, at eps 1e-9, by printing each stored `Intersection` of two near-parallel planes with its backtrace, and what `describe_edges` read at the edge. The prints are not committed.

| Step of A minus B | What edge 3v5 stores |
|---|---|
| from A, up to the merge | `Intersection {7v1, 11v1}`: the leaning top and the wall's face x = 1, whose line is the edge |
| the output merge puts the floor (the tool's bottom) on the level top's record 14v1, then calls `describe_edges` on the kept faces' boundaries | `Intersection {7v1, 14v1}`, minted here |
| `describe_minted_edges`, the pass over the seam edges after the merge | the same again, from the same function |

- **No door of its own handles the 3e-10 sliver.** The edge comes to the merge still naming the wall's face, which it no longer borders, and is described from the two faces that it lies between now.
- **What the function reads is the angle, and not where the pair's line is.** `seam_reading` levers the sine (3e-10) at the faces' reach (52.0), which gives 15.6 eps, past the band: `Transverse`. That arm mints `Intersection` with the chord's midpoint as its witness.
- **What certifies it reads the edge against each plane by itself.** The chord is within 3e-10 of both, so it passes. Nothing on the way compares the chord with the pair's line. The distance between them is an offset under eps divided by the sine, so a small sine puts no bound on it that is near eps.

## Other doors

**A split does the same.** The slab and the wall alone, split by the plane z = 0: the lower half's edge at x = 1 stores `Intersection` of the leaning top and the section, whose line is 1.0 from the edge. It is minted by `describe_section_boundary` (`crates/topo/src/splitting/finish.rs`), which makes the same reading and takes the same arm.

**How long the slab is decides whether the edge is reached.** Run at eps 1e-9, for the subtraction and the split alike:

| Slab length | Result |
|---|---|
| 1, 2 | builds, with no edge between two near-parallel planes |
| 5, 10, 20, 31, 33 | refuses: the slab's far corner is in band of the cutting plane |
| 40 | refuses in the merge, `Neighbours(Parallel)` undecided |
| 50, 200 | builds, with the edge 1.0 from its pair's line |

A union B and A intersect B build at 1, 2, 40, 50 and 200, and hold no such edge.

**Found by reading, and not run.** These also mint or keep an `Intersection` on the angle, or on incidence, with no reading of where the pair's line is. The search was for `reask_pair`, `reask_on`, `into_intersection` and `seam_intersection` in `crates/`, and for `Intersection {` in `crates/topo/src`. Not every hit of the last was followed (`replace_face.rs`, `offset_axial.rs`, `boolean/join.rs` and `chord_join.rs` were not), so the list may be short.

- `geom_brep::reask_pair`, whose crease answer is the pair's `Intersection` at the carrier's middle. The callers that store it are `Body::describe_at_rest`, `split.rs`, `boolean/edge_join.rs`, `shell.rs` and `offset_restate.rs`;
- `boolean/slit.rs` `part`, which states the pair of the floor and the wall, with no reading of the angle either;
- `Body::one_record` and the graft (`boolean/combine.rs`), which name a stored one by new keys and certify it again.

**One reader takes the pair for the line.** `boolean/edge_join.rs` joins two straight edges that both store the `Intersection` of the same two planes, with no reading of their carriers, because two planes that cross share one line. Where two such edges stand on two lines, that reason fails. No body that reaches it is known.

## Fix

**Decided** (Ev, 2026-12-28, PR 11426, question 2: "sounds good!"): a line between two planes is stated by its image in each plane, at every angle, and a witness is kept for a curve that has to be found numerically. The text is `[edges]` in `docs/DESIGN.md` and "Edge descriptions" in `crates/geom-brep/README.md`.

**To build:**

- the structural selector for a line in two planes, minted by every door listed above, with no angle read to choose it;
- its certificate, which reads each image against its own plane;
- every reader that works the edge out from the pair (a re-chart, a restatement, an export, `boolean/edge_join.rs`) reads the stated line;
- a rigid move, a re-base and an import give the same form.

Two changes on this path came in since the trace: PR 10868 (`restfront/open-edge`) certifies a line between two planes at any angle by incidence alone, and PR 11488 makes the join read whether two edges lie on one line.

**Closes when** the pin `the_cut_floors_edge_stores_the_pair_of_two_near_parallel_records` goes red and is rewritten for the stated line, the split's edge reads the same way, and no `Intersection` of two planes is stored with a witness.
