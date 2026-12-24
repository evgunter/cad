---
id: main-red-a-tool-face-grazing-the-holding-face-refuses-on-the-straddle
kind: issue
title: Main red (slow set): a tool face grazing the holding face refuses on CarrierRead::Straddle where the union is pinned to build
status: open
opened: 2026-12-24
---

`crates/sweep/tests/a_pierce_held_in_a_curved_face.rs:1166`, the row
`a_tool_face_grazing_the_holding_face_decides_or_refuses_and_never_ships_a_wrong_body`,
fails at the default ε and at ε 1e-12:

> β = 79.9°, φ = 89.9°: union, held first: true: want Some(Built(..)), got
> Err(Escalated { decision: Coincidence(Section, Moot), .. })

on `geom::CarrierRead::Straddle`, whose enclosure runs from 4.3e-14 to
2.46e-8 at the default ε (band 1e-9 to 1e-8), and to 2.4e-11 at 1e-12.

Read in the nightly of 2026-12-24 (run 51517239357, at `b5f71c32d3`), and
with the same text on PR 10520's gate, whose diff changes only how tests
read a refusal. The nightly before it (run 51255719130, at `d35fffba5`)
fails the row at the same two ε. The cause is not traced.

Done when the pose builds again, or the row pins the refusal and says why it
is right.
