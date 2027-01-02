---
id: a-cut-by-joined-solids-refuses-on-a-face-of-theirs-that-it-could-read-before
kind: issue
title: A cut by a ball with a rod or a wedge through one side refuses on the joined ball's face as soon as the target's box reaches the overlap, though the target meets the ball alone
status: open
opened: 2026-12-28
priority: P2
cost: M
---

**The document** (main a0439cad325). A ball of radius 1 at the origin and a rod of radius 0.3 along `x` from 0.2 to 4, its axis at
`y` = 0.1, assembled, and cut from a block over `x` in [-3, end], `y` and `z` in [-3, 3].

- The block that ends at -0.4 meets the ball alone, its box is clear of the overlap, and the cut builds: volume 92.695221.
- The block over `x` in [-6, -0.5], turned by 0.3 about `z`, has a box that reaches the overlap. It refuses
  `FallbackExtentUnsupported`, "a boundary edge of the sphere face is not a circle".

The same turned block refuses for a rod with its axis at `y` = 0.2, `z` = 0.1, for one along `z` with its axis at `x` = 0.1, and, as
`SectionLoopMixed`, for a wedge (0.3, -0.3), (4, -0.2), (4, 0.4) over `z` in [-0.2, 0.3]. All in both orders of the solids. It
builds for a rod whose axis goes through the ball's centre, and for a brick.

**Why, by reading.** `tool_parts` (`crates/topo/src/boolean/nary.rs`) unites two solids that overlap where their boxes meet in the
target's. The union builds. The ball's face is then bounded by the rod's rim, which is no circle, and the cut's reading of the
face's extent takes circles alone. Whether the target's material meets that rim is not asked.

**Two ways.** The extent of a sphere's face is read past an outline of any curve. Or the two are joined only where the target
can hold material of both, read closer than by boxes.

**Done when** the four turned cuts build, with the volume of the block less the ball where the block meets nothing else.
