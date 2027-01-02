---
id: a-side-along-the-axis-draws-a-cylinder
kind: unit
title: A thread's crest and root are cylinders, so a shank of its own radius joins
status: open
opened: 2026-12-27
priority: P1
cost: H
branch: newverbs/screw-crest
pr: 12428
---

A side of a screw's section that runs along the axis keeps one distance from
it, so its wall is a cylinder about the axis: a thread's crest and its root.
As a fit it is one more spline that a shank of the thread's own radius runs
along, which refuses
(`work/newverbs/a-cylinder-as-wide-as-a-threads-crest-refuses.md`).

The sweep states such a wall as one `Surface::Cylinder` face, however many
turns it goes round by. It is one only where the numbers that the author wrote
cannot say otherwise (`runs_along`): a running bound on the rounding of a
section and an axis turned in their sketch, never the tolerance. And not where two
such sides follow one another in one line, whose strut would lie in one
cylinder on both of its sides. The edges beside it are cut every half turn
(`ScrewSeam::ByHalfTurns`), and are named by which piece they are. A vertex
stands at each cut, and a plane or a tool's end within some ten tolerances of
one refuses, where a fit had none there. The cuts are off every round part of
a turn for that (`ScrewSeam::FIRST_CUT`).

The volume reads the edge beside it as the straight line that a helix is on
its cylinder, padded by how far the stored spline is from that line, which
`ScrewNet::helix` certifies.

## Done when

- A bolt drawn by its nominal size joins: a thread, a shank of the crest's
  radius on its end and a head on that. M3, M6, M8 x 1 and M12, either hand,
  on a leaning axis, with either part first, at 1e-9 and 1.37e-12, with its
  mesh and its STEP file. At 1e-6 no nominal shank joins: the flanks are fits,
  and each is off its screw by more than that beside the crest
  (`work/finethread/a-thread-is-seldom-cut-at-a-loose-tolerance.md`).
- No scene that is served before refuses after, but for a plane or a tool's end
  near a vertex of the edge, whose share by pitch is in
  `work/finethread/a-thread-is-seldom-cut-at-a-loose-tolerance.md`.
- A bolt of 20 turns in a document is measured at the resolution that the
  suites ask for.

What it leaves refused has rows of its own:
`a-shank-as-wide-as-the-crest-overlaps-the-thread`,
`two-faces-on-one-cylinder-are-read-at-each-whole-turn-between-them` and
`a-helix-edge-is-stated-as-a-helix`.
