---
id: an-offset-corner-behind-by-more-than-its-edges-length-has-no-root
kind: issue
title: An offset corner that moves back past the old edge's own length is refused as having no root
status: open
opened: 2026-12-27
priority: P2
cost: E
---

**What happens.** A moved corner whose Newton lands on a crossing of the other sense is looked for among the wall's crossings within the old
edge's reach (`own_crossing`, `crates/topo/src/offset_derive.rs`). Where the edge grows by more than its own length, the corner lies back past
that reach, and the offset refuses it as having no root (`CornerVerdict::NoRoot`), though the body exists.

**Measured (2026-12-27):** 7 of 400 drawn blocks with a round groove across an edge, all of them with every face moved out. One: radius
1 m, 1 mm deep, the axis at 1.1 rad from the edge, which runs 0.1 m on from the groove; every face moved out by 0.2 m. The corner goes from
0.0502 to -0.0569 along the edge, 0.107 back, and the edge reaches 0.05.

**What may cure it.** The reach back has no bound of the edge's own. On a wall that a line crosses at most once in each sense
(`crosses_once_each_way`) a longer stretch can find no wrong crossing, so it can be as long as the move takes a corner: the distance from the seed
to the root already found, or the moved carrier's shift over the sine of the old crossing.

**Done** when those 7 build, with the volume of the same block and rod cut afresh.
