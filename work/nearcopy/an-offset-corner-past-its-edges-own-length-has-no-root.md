---
id: an-offset-corner-past-its-edges-own-length-has-no-root
kind: issue
title: An offset corner that moves farther than its old edge was long, back or on, is refused as having no root
status: open
opened: 2026-12-27
priority: P2
cost: E
---

**What happens.** A moved corner whose Newton lands on a crossing of the other sense is looked for among the wall's crossings within the old
edge's reach (`own_crossing`, `crates/topo/src/offset_derive.rs`). Where it has moved farther than that, the offset refuses it as having no
root (`CornerVerdict::NoRoot`), though the body can exist: back, where the edge grows by more than its own length, and on, where the edge's
other end moves on too.

**Measured (2026-12-27).** Back: 7 of 400 drawn blocks with a round groove across an edge, all of them with every face moved out. One: radius
1 m, 1 mm deep, the axis at 1.1 rad from the edge, which runs 0.1 m on from the groove; every face moved out by 0.2 m. The corner goes from
0.0502 to -0.0569 along the edge, 0.107 back, and the edge reaches 0.05.

On: 1 of 14 refusals replayed. The block `[-1, 0]² × [-0.6, 0.0446]` m joined with a rod of radius 0.5277 m that stands 5.13e-5 m out across
one edge, every face moved out by 0.01063 m. The edge ran from -0.01266 to 0.01266; the corner goes to 0.01322 and the edge's other end past
it, to about 0.0233. With eight times the reach it builds, with the volume of the fresh cut (5.769719 m³).

**Beside it, not seen on a body.** On such a wall every crossing within the reach must read clear, so a graze at the crossing that is not the
corner's refuses the corner as well.

**What may cure it.** The reach has no bound of the edge's own. On a wall that a line crosses at most once in each sense
(`crosses_once_each_way`) a longer stretch can find no wrong crossing, so it can be as long as the move takes a corner: the distance from the seed
to the root already found, or the moved carrier's shift over the sine of the old crossing.

**Done** when those 8 build, with the volume of the same block and rod cut afresh.
