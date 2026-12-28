---
id: a-pegged-ball-cut-twice-refuses-section-loop-mixed-at-two-poles
kind: issue
title: A ball less a peg, cut at 0.4 and then at 0.2, refuses SectionLoopMixed poled on x and on z and builds poled aslant or on y
status: open
opened: 2026-12-26
priority: P1
refs: [a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune]
---


Found while PR 11398's branch was run on SECTARMS's poses.

## What

The unit ball about the origin, less the drum about `y` of radius 0.15 from
0.5 to 1.5 turned by 1.2 about `z` and then 1.1 about `y`, less everything
above `y` = 0.4, and then cut at `y` = 0.2 (less what is above it, or met
with it). Poled on `x` and on `z` the last cut refuses
`SectionLoopMixed`, on PR 10944's branch with PR 11398's merged in, at ε
1e-6 and 1.37e-12. Poled on `y` and aslant it builds.

The rings after a cut-in's `mef` are homed on that branch, so this is not
the cause that PR 11398 cures. Not traced.

## Done when

It builds at the four poles, with one volume.
