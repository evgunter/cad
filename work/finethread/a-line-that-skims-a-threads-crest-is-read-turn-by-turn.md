---
id: a-line-that-skims-a-threads-crest-is-read-turn-by-turn
kind: issue
title: A line that skims a thread's crest costs its turns, and is refused whole on a long rod
status: parked
opened: 2026-12-26
parent: a-thread-cannot-be-authored
priority: P1
cost: M
blocked_on: [12428]
---

Found by the review of PR 10761 (its probe `cost`, on
`newverbs/review-screw-line-probes`). A line along the crest of an M6 x 1
thread, or beside it inside the thread, stays within the band of the wall
or near it at every turn, so `ScrewNet::near_line`
(`crates/geom/src/surfaces/screw_fit/line.rs`) keeps a part of every turn
and `line_patch` walks each of them: about 13 ms a turn at ε = 1e-6 and
23 ms at 1e-9 in a release build, no less than the walk of the whole wall.
At 160 turns and ε = 1e-9 it runs past `CELL_VISITS`
(`crates/geom-brep/src/curve_face/line_patch.rs`) and the whole reading is
refused.

A ray that is refused so is taken again another way, so a body still says
what it holds. What it costs is the turns, once for each such ray.

**Done when** a line that skims a crest is refused, or read, at a cost that
does not grow with the turns. The wall is one curve turned, so what a line
along the axis meets in one turn it meets in the next.
