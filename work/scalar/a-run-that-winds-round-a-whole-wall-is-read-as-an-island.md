---
id: a-run-that-winds-round-a-whole-wall-is-read-as-an-island
kind: issue
title: A ring run that winds round a whole cylinder wall is read as an island closed the long way back, where the loop has no turn
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Found by `scalar/a-cylinder-loops-turn-is-read-unrolled`, 2026-12-24, by
reading the code. No body is known to reach it, and none was built.

`boolean::join::ring_run_turn` on a cylinder's wall closes the run by the
section between its ends (`topo::loop_winding::wall`, `unrolled`). The closing
is laid from the azimuth where the lifted run ends back to the azimuth where
it starts. For an island that is the chord. A run that goes most of the way
round, whose chord then goes on over the short gap, bounds nothing with it on
the wall: the loop winds round the axis and has no turn. The reader is given
the run and the plane, and not which of the plane's two arcs the chord takes,
so it closes the run the long way back and answers that loop's turn. The
answer is no refusal, and it orders two faces that it does not speak of. The
mean width that this reader replaced closed the run the same way.

A ring whose face has a cut from rim to rim cannot do this, since the cut
wall is a disc. What is not shown is that every cylinder face that the ring
lane is given has such a cut: `docs/DESIGN.md` says that a wall keeps the
cuts that its author wrote, and not that it has one.

Done when either that is shown, at the lane's door, or the chord's own arc is
handed to the reader and a loop that winds round the axis refuses by name.
