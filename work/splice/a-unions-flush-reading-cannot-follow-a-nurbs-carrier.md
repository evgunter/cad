---
id: a-unions-flush-reading-cannot-follow-a-nurbs-carrier
kind: issue
title: The flush reading cannot follow a NURBS carrier: such a member edge is a line of its own, covers nothing and holds no point
status: open
opened: 2026-10-14
priority: P2
cost: M
---


## What

The union's flush reading reads a curved edge along its certified
carrier (`emit_topo::EdgeCarrier`, `Track`), and `Track` places a point
through `geom::Curve3::param_near`, which recovers no parameter on a
NURBS carrier. So `EdgeCarrier::of_edge` reads such an edge as
`EdgeCarrier::Unread`:

- in the line grouping (`emit_topo::sets_per_line`, reached from the
  pair's `flush_lines` and the union's `Flush::meeting`) and in
  `emit_union::Flush::same_way`, it is a line of its own, so two NURBS
  member edges running flush through one vertex are two lines of its
  run, where N2 counts them once;
- in `emit_union::Flush::edge_cover` it covers nothing, so a finished
  NURBS edge keeps the name the fold gave it (the member the fold kept)
  rather than the least member edge it lies within.

## Reached (2026-12-25, BORDERS)

`tube(1, 0.3)` with its seam at 0, less a block x < 0.8, which leaves the cap at
x > 0.8, united with a block x 0..3, y -2..2, z 0.02..1 (the third look at PR
10527, and `n7 cap_halfz_U_s0` of its poses). The union builds, and names alike
in both member orders. But:

- **The cap's rim is named as a seam** between the cap's plane and the ring,
  where "Flush edges at a union" (`crates/editor-core/src/names/README.md`)
  asks for the `Merged` of the four edges of the cap that it runs along. The
  fold's step names it so, off the join's record. The union's own pass keeps a
  spline edge's fold name only where that is one member edge
  (`emit_union::name_by_parents`, `HeldEdge::own`), and a set falls through to
  the seam.
- **So its ends at (0.8, ±1.024, 0.02) are each an `EdgeCrossing` of three
  seams.** With the rim read as a line of the cap's, each is the `Crossing` of
  that line and the block's foot, which it is with the seam at 60, where the
  cap's rim is one edge.

Keeping the set is not enough. A vertex cites the one edge of the set that it
lies on, and here the fold's name for the vertex does not say which: two of the
four edges have one line name. `emit_topo::end_holder` does not say either,
since the four close round and none has a free end. The pair naming reads it
off the kernel's record (`BooleanNaming::edge_classes`), which the union's pass
is not handed.

## Next

For the pose above, hand the union's pass what the step's record says: the set,
and the edge classified at each end. For the rest, place a point on the edge by a certified
projection (or a certified distance to the piece), as
`a-flush-reading-finds-no-point-on-a-nurbs-member-edge` (merged below)
needs for the subtract, and read it as `EdgeCarrier::Curved`. A fixture: two lofts
sharing a wavy edge, crossed by a plate through it, in every member
order.

## Moved to SPLICE (2026-10-25)

From SEAMRANK. Moved by `git mv` in the chat-approved refold that opened SPLICE (`work/splice/program.md`), the track for a body built by loft or sweep entering every boolean. Re-banded P3 → P1: a union's flush and rest readings on a lofted operand (lily wall 8's sheath on its blade) read these NURBS edges.

Moved from SPLICE to SPLICECARRIER on 2026-10-28, by `git mv` in SPLICE's split along its seams (Track size; Ev, in chat, 2026-10-28).

## Re-banded P1 → P3 (SPLICE, 2026-10-29)

The consumer that put this row at P1 is gone. Lily wall 8 is no longer
the sheath grafted on its blade (an exact planar mate between two
lofts): the scene builds the leaf as one loft, and wall 8 is now the
leaf grown out of the stem, a transverse crossing with nothing flush
(`[ev]` PR 5990, PR 6042). The sweep row `a_sheath_grafted_on_its_blade`
still builds the graft, but it stops at its rim's tangency, before any
flush reading. No other live demo or row reaches this reading.

Moved from SPLICECARRIER to SPLICE on 2026-11-02, by `git mv`, when SPLICECARRIER merged back into SPLICE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the four tracks of SPLICE's 2026-10-28 split came in under one budget.

## Reachable by the gate (2026-12-24, tracker clean-up)

The operand gate this row calls the reason it is unreachable (`gate_operand_edges`) was deleted by PR 5723, so a NURBS edge now enters a boolean. Whether a body reaches this reading was not measured. `EdgeCarrier::Unread` still answers as described.

## Merged from `a-flush-reading-finds-no-point-on-a-nurbs-member-edge` (2026-12-24, tracker clean-up)

The same want of a parameter in the subtract's and the union's point reading: `emit_topo::Track::offset` places a point by `Curve3::param_near`, which has none for a NURBS carrier, and `None` there means "off the carrier". So every point reads as off a NURBS member edge, and an edge running flush along one is not cited as a piece of it. A certified distance to the piece answers this as well as a parameter would.

## A cut's joined edges, too

A cut whose tool's parts were united reads its edges by the same rule
(`crates/editor-core/src/names/tool_edges.rs`). Where such an edge is a spline and more
than one of the parts' edges may be the one it lies on, the cut refuses `FusedToolEdge` or
`FusedToolPoint`. No scene shows it yet.
