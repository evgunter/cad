---
id: a-point-on-an-apexs-ruling-is-asked-which-nappe-it-is-on
kind: issue
title: A point taken on a ruling out of a cone's apex is asked which nappe it is on, so a pit under 20 eps deep reads no knife edge
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by the second review of PR 10639, 2026-12-25.

At a cone's apex the split reads whether it leaves a knife edge at a point
on the ruling the cut makes. `inside_on_ruling`
(`crates/topo/src/face_reach.rs`) takes it halfway along the ruling's
length in the face and asks the placement door whether it lies in the face
(`inside_point`). The door asks first which nappe the point is on, by its
height over the apex along the axis (`RuledRegionRead::Nappe`). Halfway up
a pit under 20 ε deep that height is under 10 ε, so the door answers in
band, and the split refuses as `SectorReading::KnifeEdgeUnread`.

A shallow pit's rulings are long all the same. Five wide to one deep and
11 ε deep, they run 56 ε, and the point stands 28 ε from the apex along
its ruling. Row:
`crates/sweep/tests/a_shallow_pits_ruling_too_short_to_place_a_point_is_unread.rs`.

**The question is more than the reader needs.** The ruling leaves the apex
into the face, so its direction has told the nappe already, and no
boundary of the face meets it before twice the point's distance. What is
left to ask is whether the face lies on the ruling at all beside the apex,
which the sector there answers.

The refusal is safe, and the base of that PR refuses each such cut too.
P3, for a pit that shallow is hardly a pit.
