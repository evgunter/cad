---
id: a-grooved-bar-trimmed-to-its-grooves-apexes-refuses-unplaced
kind: issue
title: A stepped bar with grooves, trimmed to the height of their apexes, refuses EdgeInFace Unplaced in one of 30 drawn
status: closed
opened: 2026-12-27
closed: 2027-01-02
branch: parting/grooved-bar-trim
priority: P1
cost: M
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

## Closed (2027-01-02)

**The guess holds.** In all the 16 that were traced (seeds 0 to 999), the trim
ends part way along the bar, and leaves a step whose foot is one edge. Two or
more apexes cross it, and each crossing is an edge-edge record of an apex and
that edge. `divide` divides the first apex at its crossing, and the step's edge
with it. The second apex's record then named an edge in two pieces, and
`divide` refused it `Unplaced` before it divided anything.

**The fix**, in `divide`: a record that names one divided edge, as other than
a crossing of this division or a vertex resting on the edge, is read again on
the edge's pieces and the vertices between them (`read_on_pieces`), as
`rest_on_boundary` reads one. A record that names two divided edges refuses
`Unplaced` still. No operation of the family has one.

**The family**, 1,473 operations, each volume held to one worked out from the
profile's flat areas:

| | Main `f563aab9b1` | With the fix |
|---|---|---|
| Sound, at its volume, by tiers 3 and 3′ | 1,413 | 1,458 |
| `EdgeInFace { gap: Unplaced }` | 46 | 0 |
| `CoincidentWedges { fault: Overlap }` | 14 | 15 |

Nothing that built changed. The fifteenth overlap is the 46th of the row, seed
1256. In all fifteen the trim's own side stands on a groove's apex, so four
sheets meet on that line:
`work/cleavetail/a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges.md`.

Pinned in `crates/sweep/tests/an_edges_record_follows_a_parted_face.rs`,
`grooves_across_the_end_of_a_trim_are_each_parted_in_every_order`.
