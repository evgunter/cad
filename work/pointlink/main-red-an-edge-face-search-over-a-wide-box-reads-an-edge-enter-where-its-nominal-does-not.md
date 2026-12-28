---
id: main-red-an-edge-face-search-over-a-wide-box-reads-an-edge-enter-where-its-nominal-does-not
kind: issue
title: Main red: a boolean's edge-face search over a wide box and at its nominal decide one EntersRead apart
status: parked
blocked_on: [a-corner-is-divided-by-a-direction-that-the-kernel-draws]
opened: 2026-12-26
priority: P1
cost: M
---


`a_boolean_over_a_wide_box_leaves_its_nominals_record_interval::a_boolean_over_a_wide_box_leaves_its_nominals_record`
(`crates/editor-core/tests/a_boolean_over_a_wide_box_leaves_its_nominals_record_interval.rs:169`, slow
set, ε 1e-9). In "the sweep's edge-face search" it records 4,987 decisions over the box and 4,990 at
its nominal, first apart at the 971st: `geom_brep::EntersRead::Enters`, Zero on one side and Positive
on the other.

It passed in the nightly of main at 8ac85a28f1. It is red at 9a2f838eec7, on a tree with PR 11756's
change to the tangent table and again with that change switched off. The commit was not looked for yet.

## Found (2026-12-26)

**The merge.** Bisected over the 123 first-parent merges since that nightly that touch `topo`, `geom`,
`geom-brep`, `geom-core` or `profile`, by the row's own pair built in `topo` alone: green at
33a3f5633c1, red at the next, e88b622677d (PR 9980, which has a moving value's ends answer the read
door). The defect is older, and that merge uncovers it.

**No reading is decided two ways.** The two lanes cut one corner in two places, and the first `Enters`
that differs is asked of two directions. The vertex is where an upright edge of the second
prism pierces the first's top face. A corner of its star is straight, between the edge's two halves, and is divided at its
bisector, which lies in the plane of another face of the second prism at every member.

- The nominal keeps the bisector: `[-0.518, 0.855, 0]`, `Enters` Zero against the face `z = 1.265`.
- The box moves the divider to 45° from it, `[-0.367, 0.606, 0.708]`: Positive.

Either cut divides the corner, and either answer is right of its own direction. What is wrong is that
the box moved it.

**What moved it.** `Around::doubts` (`crates/topo/src/star/place.rs`, asked in `star/walk.rs`) asks
whether a side read of a divider falls in band, and then places it anew. It reads each value by the
middle of its enclosure, and leaves nothing on the record. The middles of two values that move
together are no member's: the offset of the bisector from that plane, zero at every member, reads

| | offsets of the four straight corners' dividers from that plane | doubt |
|---|---|---|
| nominal | 0 | none, a tie |
| box, 33a3f5633c1 | 7.1e-6 to 4.4e-5 | none, "clear", which is false |
| box, e88b622677d | 8.4e-10 (one), 1.2e-9 to 2.0e-9 (three) | three |

So the box agreed with its nominal before by an error large enough to pass the band.

**The cure** is that no corner is cut
([the row this waits on](a-corner-is-divided-by-a-direction-that-the-kernel-draws.md)). Asking the
offsets at the scalar, and not by their middles, turns this row green (PR 11794, not merged), but
wherever such a cut is then put, other boxes part from their members.

**A Boolean parts so as well** (2026-12-27, a review of PR 11877, main the
same). `a` is the least document of
[the self-touching face](../boxfinish/a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md),
`b` a wedge x 0.5–1.25 with a corner at the point, one of whose edges turns by
0.04 ± 0.001. Four of its operations close over the box, and read `Enters`
Positive where every member reads it Zero (`boxes 4` on
`probe/self-touching-faces`).

**Closes when** the row is green.
