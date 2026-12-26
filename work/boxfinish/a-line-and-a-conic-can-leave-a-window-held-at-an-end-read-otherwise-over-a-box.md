---
id: a-line-and-a-conic-can-leave-a-window-held-at-an-end-read-otherwise-over-a-box
kind: issue
title: A line and an arc that meet at the arc's end can record a window held at an end otherwise over a box than at a member
status: open
opened: 2026-12-25
priority: P3
cost: M
refs: [which-conic-is-read-across-the-other-parts-a-box-from-its-members]
---


**A box of ±1e-10 m closes, and one member of it leaves another record**, with the same
answer: the window held at an end (`PairWalkRead::HeldEnd`,
`crates/geom-brep/src/curve_pair/walk.rs`) reads `Zero` over the box and `Positive` at the
member, and the member then takes no `EdgePairPose::HeldOnePiece`. A leaf that parts is
refused and never split.

**One in 54,000.** 6,000 turned frames at ε = 1e-9, each a unit arc (a whole rim or a
quarter) and a line through the point where the arc starts, moved three ways over boxes of
1e-10, 1e-8 and 1e-6 m, at `Interval`: 17,667 boxes record as their members, 36,332
refuse, one parts. The lines are up the arc's axis, out in its plane, across the plane, or
drawn; the one that parts is drawn.

**The pose that parts.** The arc: centre
`(0.3180912899036284, 6.266214287191082, 4.090724834002806)`, axis
`(0.9619099081471233, 0.27307308914769896, -0.012665567169526982)`, zero direction
`(0.23656604132030576, -0.8083060730817694, 0.5391454352149972)`, radius 1, span
`(0, π/2)`. The line: from `(0.5546573312239341, 5.457908214109313, 4.629870269217803)`
along `(-0.05894257444376441, 0.15246403514854415, -0.9865497913963415)`, span `(-1, 2)`,
given first. The arc moves along its zero direction, by `[-1e-10, 1e-10]` in the box and
by `-1e-10` at the member.

Two conics record where they meet and no window's reading
(`curve_pair::by_either_way`), so they do not part so. A line and a conic are read one way
and record their readings as they go.

**Closes when** the pose above closes over the box with its members' record.
