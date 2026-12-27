---
id: no-reading-says-whether-a-cone-whose-apex-is-on-its-partner-touches-it
kind: issue
title: No reading says whether a cone whose apex is on its partner touches it along a ruling
status: open
opened: 2026-12-27
priority: P2
cost: M
---


A cone and a plane, a cylinder or a cone touch along a curve only along a ruling
through every apex. So the glue door (`touching_nowhere`,
`crates/topo/src/boolean/glue.rs`) answers clear where an apex is decided off the
other wall (`geom_brep::may_share_a_ruling`), and leaves the pair unread where
every apex is on it: a cone's tip in a block's face is unread, though the two
only cross there.

**The reading that would say** is of the angle between the two, with every apex
on the other wall:

| Pair | They touch along a ruling where |
|---|---|
| a plane of normal `n` and a cone of axis `a`, half-angle `α` | `|n·a| = sin α` |
| a cylinder of axis `d` and that cone | the axes lie in one plane, and `|d·a| = cos α` |
| that cone and one of axis `b`, half-angle `β` | the angle of `a` to `±b` is `α + β` or `|α − β|` |

`TouchingRuling::shared` (`crates/geom-brep/src/shared_ruling.rs`) reads one
ruling placed beside a printed edge, which the door does not have.

**What it settles besides**: an apex just outside the band leaves a ruling that
can run within the band over a stretch of both faces, and the door answers clear,
since no exact touch is there. A cone of half-angle asin 0.6 and a block whose
side stands 2 escalations of the band off its apex, and crosses the ruling 1.17
from it, is within the band over 0.12. Every union, cut and intersection of the
two refuses, with the block past both ends of the ruling, inside it or over one
end (2026-12-27, `f64`, default ε).

**What it costs now**: over 70 drawn scenes of a cone beside a block, a rod or a
cone, three had a tip in a block's plane. Their drives refuse at the witness where
they spent their leaves before. None certified.
