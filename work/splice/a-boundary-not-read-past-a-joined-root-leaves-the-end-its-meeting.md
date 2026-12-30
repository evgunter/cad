---
id: a-boundary-not-read-past-a-joined-root-leaves-the-end-its-meeting
kind: issue
title: a face's boundary that is not read past the root of an end's meeting leaves the end that meeting, where C5 refuses
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## What

C5 asks that a boundary not read on the stretch of an end refuse, wherever on
the stretch the root stands ("Where neither is shown ... the reading refuses.
This holds of a root that the end rule gives to an end as of any other").
`topo::boolean::face_reading::on_the_stretch` refuses as far as the root that
the run joins to the end. Past it, a member that is not read, two places in no
decided order, and a place whose cell is in band leave the end its meeting. A
place that is decided there still splits the span.

## Why

The end has its meeting whatever stands past the root, and a boundary that runs
beside the span from the end on is often not read. A block whose corner is on a
drum's bottom rim, the edge of its end face 10 to 30 `√ε` off the rim's tangent,
is such a one: the pair of circle and line refuses on
`curve_pair_pose_basin`. Read as C5 has it, `A ∪ B` and `A ∖ B` refuse, which
main builds. The row is `a_block_cornered_on_a_rim_builds_beside_the_rims_tangent`
(`crates/sweep/tests/a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs`).

## What would be silent

A boundary that the span does meet past the root, within the band of the
surface, and that is not read. The end's meeting is given all the same, the span
is not split at that boundary, and the piece past it is read as if it were on the
near side.

Measured, no result has a wrong volume: 24 runs of 11,500 results each
(`analysis/splice/span-lies/near.rs`: random corners on a rim, and random edges
in the band of a cylinder, a cone and a bore; seeds 7, 21, 33 and 45, at 1e-9,
1e-6 and 1.37e-12), against an oracle that reads no kernel code.

## What closes it

The shallow pair of line and circle read
(`work/cpair/curve-pair-polish-meters-refuse-shallow-meetings.md`): it is the
member that these poses leave open past the root. With it read the stretch can
refuse there too, as C5 has it, with no operation lost. Until then the refusal
costs operations that main builds.
