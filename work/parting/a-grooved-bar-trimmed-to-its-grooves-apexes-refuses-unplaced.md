---
id: a-grooved-bar-trimmed-to-its-grooves-apexes-refuses-unplaced
kind: issue
title: A stepped bar with grooves, trimmed to the height of their apexes, refuses EdgeInFace Unplaced in one of 30 drawn
status: dispatched
opened: 2026-12-27
priority: P1
cost: M
branch: parting/grooved-bar-trim
---

What is left of `a-block-with-two-grooves-trimmed-to-their-apexes-refuses-shared`. Of the
1,473 operations of its family, 46 refuse `EdgeInFace { gap: Unplaced }`, all of them the
bar less the trimming box, on main at fda858234c and with that row's cure alike.

**The documents**: `fam steps 0 3000` of `probe/face-names-lane/lab` on
`boxfinish/face-names-probe`; seeds 239, 338, 431, 440, 483, 530, 648, 658 are the first eight. A bar of 4 to 7
columns with a step or none on each, V-grooves from below with their apexes at
z = 1, less a box from z = 1 up over a part of it.

**Not traced.** `Unplaced` has two places in `slit.rs` that a record of the edge can
reach: `divide`, where a record names the edge, or a boundary edge that it crosses, as
something other than a crossing, a vertex resting on it or the edge lying in the
face; and a point read off an edge's inside. That row's cure took the first kind out
of `rest_on_boundary` by reading the record on the edge's two pieces
(`read_on_pieces`), so the same may do in `divide`. That is a guess. Kin:
`an-edge-running-past-a-face-along-coincident-edges-is-not-divided`.

**Done when** the 46 build, or each has a reason.
