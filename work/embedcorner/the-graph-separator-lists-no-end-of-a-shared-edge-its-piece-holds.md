---
id: the-graph-separator-lists-no-end-of-a-shared-edge-its-piece-holds
kind: issue
title: The graph separator lists no end of a shared edge, where a plane through the same edge lists both: one rule (an end the separator is argued to vanish at) on two arms, the graph's argued only at a vertex alone
status: open
opened: 2026-12-02
priority: P2
cost: M
design: true
---

## Finding

Found by lane `embedcorner/reach-preamble` (PR 8024) answering the
"per-arm vertex lists" half of
`the-corner-presentations-each-spell-their-reach-preamble`. The question
was left open there.

A separator lists the vertices it vanishes on (`On`). `On::holds`
accepts a zero side's or corner's vertex only if it is listed, so a
vertex that is not listed answers nothing there. Two arms of
`topo::injective` list differently:

- `planes_through`'s `through` lists every end of each held edge. A
  line's or conic's own plane vanishes on the whole carrier, so it
  vanishes at each end's carrier point, and the stored vertex lies within
  the edge's certified tolerance of it. That is the module docs'
  separator concession ("A separator concedes once more").
- `graph_of` lists `V` only at a vertex the pair shares alone, where its
  doc argues that the piece holds `V`'s end parameter: the columns were
  widened to `V` (`graph_read`), and every parameter whose point is in
  them is the curve's own (`narrowed`). Across a shared edge it lists
  nothing (its arm `([(i, _)], _) => (.., Vec::new())`, named at the
  site).

Underneath is one rule: list an end where the separator is argued to
vanish at that end's carrier point. The graph arm argues it only at a
vertex alone.

## The question

Should the graph separator across a shared edge list the ends of that
edge that its `piece` holds?

- **For:** under the same concession it is as sound as the plane's
  list, and it ties the two lists to one rule.
- **Against:** it is a new reading. A partner presented with its corner
  at such an end (`Zero::Point`), or a collapsed side there, would be
  signed where today it answers nothing. So it changes what is
  certified, and it needs the piece-holds-the-end argument made for
  that arm.
- No row or measured body is known to want it. Today's answer is the
  conservative one.

## What is needed

A ruling, either way. If yes: the argument at `graph_of`'s
shared-edge arm, a row that goes red without it, and the census or tour
walk measured before and after.
