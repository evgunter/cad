---
id: a-reached-cap-picks-whether-two-faces-are-glued-and-how-a-rest-is-recorded
kind: issue
title: A reached cap picks whether two faces on one carrier are glued, and whether a rest is recorded as a face pair
status: open
opened: 2026-12-25
priority: P2
cost: M
---

`docs/DESIGN.md` `[failure]`: a cap decides whether there is an answer, never
which. Two readers in `topo` take an answer where a cap left them none. Both were
found by reading. The second has since been run at a scaled cap (below). No input
is known for either at the caps' own values.

- **The glue.** `boolean/glue.rs` (`Stand::Meet | Stand::Unread`) treats two faces
  on one carrier that nothing shows apart as two that meet. What can leave the
  pair unread: `CELL_DEPTH` and `CELL_VISITS` (`spline_region.rs`, a vertex placed
  in a spline face), and `MAX_DEPTH` (`pieced_arc.rs`, a vertex against a spline
  edge). The same is done of a pair left unread in band, on purpose
  (`census/one_carrier.rs`, `stopped_on_a_limit`).
- **The rest.** `opposed_area` (`census.rs`) drops the region door's refusal. Two
  opposed faces whose shared area ran into `WITNESS_SEGMENT_CAP` or
  `WITNESS_CELL_CAP` (`chart_region.rs`) are then found as the touches of their
  cells, and `record_at_rest` records those and no face pair. Who reads face pairs
  (`boolean/nary.rs`, `boolean/material.rs`) sees none.

**The rest, run with the segment cap scaled** (2026-12-25, a throwaway row in
`boolean/material.rs`, through `record_at_rest`). The bar 10 × 1 × 1 has a bar
1 × 9 × 1 lying across it, flush at one side, so that the two opposed faces share
an area and a stretch of an edge's line. They have 8 segments between them.

| `WITNESS_SEGMENT_CAP` | Findings | Records |
|---|---|---|
| 128 | 0 | 1: the face pair, `SameOpposite` |
| 4 | 0 | 8: edges and vertices on edges and faces, and no face pair |

So a reached cap changes what is recorded, and no finding says so. At 128 it takes
two such faces of more than 128 segments between them, whose own landmarks (a
centroid, an ear's midpoint) are not in what they share. None was built. Where the
shared faces have no edge on one line, the region's walk answers before this cap
is asked, and a cap of 4 changes nothing.

The five constants refuse everywhere else, and are marked `unsettled` on this row.
**Settled where** each reader tells a cap from a reading in band and refuses it, or
where it is shown that what it takes is the same either way. They are then caps.

**What a wrong pick costs, by reading.** *The glue:* a face that the other operand
never touches ends on the other's surface record, and any face that shares its
record moves with it. The pair is already decided one carrier over both faces, so
the move is under ε. That is what
`work/oneround/a-face-the-other-operand-never-touches-is-moved-onto-its-plane-where-their-boxes-meet.md`
measured on two planes, before the glue asked whether the faces meet: both unions
built, on different records. By its reading the pair can also change which side's
record a pair that does meet keeps. So it is a shared record, and no wrong body
was found. *The rest:* `boolean/nary.rs` `tool_parts` reads two solids of a tool as
fused off their face pairs. With none, the fold keeps the two apart, and their
records ride as lower cells. What a cut by such a tool then builds was not run.

**P2** because no input is known at the caps' own values, and the glue's cost is a
record.
