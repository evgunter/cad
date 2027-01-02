---
id: the-edge-where-a-sweep-and-a-ball-are-unioned-cannot-be-picked-for-a-fillet
kind: issue
title: The edge where a sweep and a ball are unioned does not show up as one that a fillet can take
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## What Ev met

In ordinary use of the viewer (Ev, in chat, 2026-12-29): a sweep and a sphere
were unioned, with a point mate from the centre of the sweep's end to the
centre of the sphere. Ev then went to fillet the join, and "that join didn't
show up as an edge i could select".

The document was not kept with the report, and this has not been replayed. The
sizes of the two, and whether the union had a value, are not known here.

## What to find out first

Replay it (`crates/viewer/examples/drive.rs`): a sweep, a ball, the point mate,
the union, the blend tool, and the pointer on the join. Then say which of these
it is. All three are guesses:

- **The union had no value, and what was drawn in its place was its operands**
  ("showing ... in place of ..."). Two bodies that pass through each other have
  no edge between them. Then the fault is that the picture doesn't say so where
  the person is working, and the union's own refusal is a second row.
- **The union has the edge and the viewer doesn't draw it, or doesn't take it**
  under the pointer (`PickIndex::edge_at_for`;
  `work/ux/edge-picking-is-unforgiving.md` has a line that is refused with the
  pointer on it).
- **The ball is as wide as the sweep, so the join is smooth.** The two then meet
  with no corner, and a fillet has nothing to round there. The blend tool leaves
  such an edge as it is without a word (`BlendTool::load_all_edges`'s doc).

## Done when

- With a ball wider than the sweep, the join is drawn as an edge, the blend tool
  takes it, and the fillet builds or refuses by name.
- With a ball as wide as the sweep, the person who points at the join is told
  why there is nothing to fillet.
- If the union fails, the blend tool says so when its operands are pointed at.

**Band.** P1: a GUI defect that Ev reported. It is P0 if the replay shows that
the union builds and its join can't be picked, for then a fillet there can't be
authored at all.
