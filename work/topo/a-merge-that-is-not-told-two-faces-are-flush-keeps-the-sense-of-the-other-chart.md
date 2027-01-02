---
id: a-merge-that-is-not-told-two-faces-are-flush-keeps-the-sense-of-the-other-chart
kind: issue
title: A merge that no verdict told of two flush faces can leave the merged face inside out, caught only by the gate
status: open
opened: 2027-01-02
priority: P3
cost: M
---

## What was seen

Seen only with a cure of main's taken out, and no scene reaches it today. With
`tool_parts` (`crates/topo/src/boolean/nary.rs`) not handing over the walls
beside a seat, which PR 11556 made it do, one step of the fold for
`four-boxes-of-a-cuts-tool-refuse-to-unite-in-five-orders-of-twenty-four`
joins `b` to a body of `a` and `c`, and no verdict says that `b`'s underside and
`c`'s are flush.

The output stage's merge (`merge_coplanar_faces_glued_unjoined`,
`crates/topo/src/merge_faces.rs`) makes one face of the two all the same, and
puts it on the plane record of `a`'s top, which faces up. Where the merged face
keeps the key of `c`'s (orders acdb and cabd), it also keeps the sense that
`c`'s face had along its own record, which faced down. So it faces up. Where it
keeps `b`'s (acbd and dacb), the sense is right.

The gate refuses the body (`LoopRoleInverted`), as a kernel defect. No wrong body
was returned.

## Where it could still be met

Where two parts of a cut's tool have a seat and their own union refuses,
`tool_parts` gives the fold the seat alone. No such scene was looked for with
flush walls. Among about 450 random arrangements of four resting boxes, in all
24 orders, none refused so.

## What a fix needs

The line that leaves the sense as it was was not found. Either the merge turns the sense of every
face that it moves to a record whose chart faces the other way, or a step that
meets two flush faces with no verdict on them refuses by name.
