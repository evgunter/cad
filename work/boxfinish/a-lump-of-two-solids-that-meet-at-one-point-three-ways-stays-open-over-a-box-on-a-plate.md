---
id: a-lump-of-two-solids-that-meet-at-one-point-three-ways-stays-open-over-a-box-on-a-plate
kind: issue
title: A comb whose prongs meet at one point of a frame's side is left open over a box where it stands on a plate
status: open
opened: 2026-12-28
priority: P1
cost: M
---

A frame, and a comb in its hole whose two prongs meet at one point inside the hole's side, touching along one upright
line: two solids in one lump. The point slides along the side by 1e-6 either way, at ε 1e-9. The lump's own union reads
over the box what every member reads, verdict for verdict. United with a plate, the records and the faces are the
members', and 8 readings are left open over the box that no member leaves:

| | |
|---|---|
| `VertexFaceRead::Plane` | 2 |
| `ShellWitnessRead::Side` | 2 |
| `LinkRead::Wedge` | 4 |

So the leaf is not certified, and a drive splits it. It is the same with the prongs sliding rigidly and with their feet
held.

**Where**: the first is the 1,170th of the box's 22,087 verdicts, on a margin of ±2.1e-7 against a box of ±1e-6. That is in
the reduction (`crates/topo/src/boolean/reduce.rs`), long before the floor is divided at its touches
(`crates/topo/src/boolean/loop_touch.rs`). The caller is not traced. The members differ in how many verdicts they make (24,868 to 27,538),
as a search that tries places does. Where an arm joins the comb to the side, so that the lump is one solid, nothing is left
open, in either union.

The review of PR 11960 found the same of three loops at one point of a side, by `ShellWitnessRead::Side` and
`SeparatingRead::Apart`.

**Done when** the box leaves nothing open that no member leaves. The row
`prongs_that_slide_along_the_edge_they_meet_read_alike_over_a_box` (`crates/sweep/tests/a_face_whose_loops_touch_is_divided_there.rs`)
pins what it is today.
