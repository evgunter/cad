---
id: a-moved-corner-on-a-torus-can-land-on-another-part-of-the-wall
kind: issue
title: A moved corner sought on a torus or a cone can be taken on another part of the wall
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**What happens.** A line can cross a torus or a cone twice in one sense. A moved corner there is the Newton's root where its sense agrees with
the old corner's, and else the crossing next to the old corner (`kept_root` and `own_crossing`, `crates/topo/src/offset_derive.rs`). Neither is
shown to be the corner's own: the Newton can run to another part of the wall, and the corner's own crossing can vanish on the way while another
one is left.

**Measured (2026-12-27):** 25,709 lines drawn over a torus of radius 1 and tube 0.1 to 0.45, the line shifted by up to 0.4 and the tube grown by
-0.08 to 0.2, against the corner followed through the move in 200 steps. The same on main `7b8140d13b8`:

| | lines |
|---|---|
| the followed corner | 20,321 |
| a root, where the followed corner had vanished | 663 |
| another root than the followed corner | 89 |
| no root | 4,631 |
| open | 5 |

**On a body it is refused.** Of 42 blocks with a ring's groove across one edge, drawn so that a corner vanishes with one of its sense left on the
edge's line, 9 cannot be cut, and all 33 moves refuse: 21 as `NoRoot`, 11 as `VertexDisagreement` (the corner's other edges place it elsewhere),
1 as a section that parts. None builds. No body was drawn whose corner is still there and another root is taken.

**What may cure it.** To follow the corner: a crossing of the moved wall is the old one's where the two are joined without a touch between, which
is a reading of the pencil of walls and not of the last one alone. The cone has the property of a convex wall on one nappe
(`crosses_once_each_way`), where a line that stays on it can be told.

**On a round edge (2027-01-02).** A circle or an ellipse can cross any round wall but a plane twice in one sense. Where the Newton ran to a
crossing of the other sense, the corner's own is now sought all the way round, as far each way as a point that no corner passed
(`round_edges_crossing`, `OffsetDeriveRead::CornerBarrier`); two of the corner's sense short of it refuse, as "the edge crosses the wall twice
in one sense within the move, and which of the two the corner came to is not told". Two things are left. A Newton's root of the right sense is
still kept as it is, with no barrier asked. And a groove that is moved by more than the stretch beside it stands off the wall refuses, though a
step by step following of the move tells its corner. The barrier could be asked of a line on a torus or a cone too.

**Done** when a corner on a torus, and one on a round edge, is shown to be the old one's, or refuses as not shown.
