---
id: a-line-clear-of-a-plane-is-asked-whether-it-is-parallel-to-it
kind: issue
title: An edge that stands clear of a plane is asked first whether it runs parallel to it, so a wall drawn square leaves every leaf that holds the nominal open
status: closed
opened: 2026-12-24
priority: P1
cost: M
branch: boxfinish/a-run-clear-of-a-plane-is-asked-by-its-ends
pr: 10738
closed: 2026-12-24
refs: [faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open]
---


Found behind `faces-parallel-at-the-nominal-alone-…`, on the same draws
(`probe/leaf-draws` on `boxfinish/probe-section-line-leaf-draws` at
`a555d10d24`, never merge), on main `d626a2cfc5`.

**What happened.** The boolean's edge-against-face sweep
(`boolean::reduce::sweep_direction`) asks `curve_face::pose::plane_line` how
an edge sits against a plane. That asked first how far the edge drifts from
parallel over its run (`EdgeFacePose::AxisParallel`). A wall whose angle is a
parameter, drawn square, is parallel at the nominal alone, so the box left it
open. The offset then answered that the edge stands clear, and the escalation
stayed on the log, so the leaf could not certify.

**Measured.** Sixteen of the 1,600 draws, two edges a draw. All stand clear of
the plane over the whole box. As `<seed> #<index>`:

- the operation succeeds: 1 #122, 1 #158, 1 #161, 1 #251, 2 #123, 2 #165,
  3 #184, 3 #222, 3 #228, 4 #173;
- it is refused later for another reason: 1 #166, 2 #286, 3 #86, 4 #19, 4 #27,
  4 #331.

These draws met it only once the plane question ahead of it was closed by a
prototype. A split met it first on main as well, in 68 more draws whose cut
turns with the parameter. All 68 are refused, with this cured too: most stop
next at `EntersRead::Enters`.

**The cure.** One question, whether the run lies along the plane. The offset
is affine, so the two ends' are read first: a run clear of the plane, or
within the band of it, is answered whichever way it leans. The drift is asked
only of a run that they do not settle.

**Done** when a line clear of a plane, level at the nominal alone, answers
clear over the box with its member's record and nothing open.
