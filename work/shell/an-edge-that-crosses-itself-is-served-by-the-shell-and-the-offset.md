---
id: an-edge-that-crosses-itself-is-served-by-the-shell-and-the-offset
kind: issue
title: No offset door reads a moved spline edge against itself, so the offset serves one that crosses itself
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-28
---


`topo::replace_face_offset` and `topo::offset_surfaces_together` returned
`Ok` with a face whose one spline edge crosses itself. A moved edge was read
against every *other* edge of its faces
(`crates/topo/src/edges_apart.rs`, `edges_stand_apart`), and never against
itself.

**The body** (from the review of PR 10916). A prism of height 3, its caps at
`z = 0` and `z = 3`, whose outline is one cubic B-spline edge and two lines:

- the spline has the control points `(−2.5, 0)`, `(−1.6, 0.5)`,
  `(−0.12, 1)`, `(−0.12, 2.2)`, `(−1.7, 2.5)`, `(−1.9, 4.3)`, `(0, 5.2)`,
  and then the first six mirrored in `x = 0`, last to first. Its knots are
  `0, 0.1, … 1`, clamped, each inner one simple;
- the lines run from its two ends to `(0, −2)`.

So it is a bulb on a neck of half-width 0.197.

At ε = 1e-3, on main at 4a35c6af55, "crosses" by a sampler of the caps'
two spline edges:

| `t` | `shell`, `shell_open` | the offset doors, the wall alone or every face | the caps' spline edges |
|---|---|---|---|
| 0.1 | `Ok` | `Ok` | simple |
| 0.2 | tier 3, undecided | `Ok` | each crosses itself twice |
| 0.22 | tier 3, the loop crosses itself | `Ok` | each crosses itself twice, round a lens about 0.37 long |

When the review took its table tier 3 read no spline edge, and the shells
answered `Ok` too. Tier 3 now reads the edge of a flat face against itself
(`topo/src/loop_crossing.rs`, "An edge against itself"), so they refused at
the finish, with no word of the wall.

**What it takes.** `edges_stand_apart` asks tier 3's own function of each
moved edge of a flat face (`loop_crossing::edge_meets_itself`): the parts of
the edge that run on, each against the others. An edge that no such parts
are shown of is refused as tier 3 refuses it. The refusal names the wall
across the edge (`MovedEdgeMeetsItself`, `MovedEdgeItselfUnread`), and the
shell's its thickness.

An edge of a face that no plane carries is not read so, as tier 3 reads none,
and is served crossed still
(`work/shell/an-edge-that-crosses-itself-is-served-off-a-plane.md`). A draft moves straight edges alone, and reads none.

The rows are in
`crates/step-import/tests/a_moved_spline_edge_that_crosses_itself_refuses.rs`,
over a bulb of the same neck on fewer control points.
