---
id: a-cone-pairs-march-step-landing-in-band-past-its-exits-sphere-escalates
kind: issue
title: A cone pair's march escalates where a step lands in band past its exit's sphere, so a rod through a grooved cone's apex refuses at 1e-6 where main builds
status: open
opened: 2027-01-01
priority: P2
cost: M
---


Filed by the cone-pairs-own-region unit (`sectcone/cone-pairs-own-region`, PR 12227) in its review fix pass: its review (round one, finding 1) found the pose.

## What

`sweep` `a_partner_through_a_frustums_virtual_apex::a_rod_through_a_grooved_cones_apex_builds_every_op_but_at_one_band`: the cone of half-angle `atan ½` about `+y`, apex `(0, 2, 0)`, base radius 1 at `y = 0`, with a groove `0.1` deep over `y ∈ [0.9, 1.1]`, against a rod along `z` of radius `1.044` about `(1, 1.7)` whose wall runs through the apex (a node of the surfaces there). On the axes at `ε = 1e-6` every op refuses `GermSectionUnbuilt { Cone × Cylinder, Carry(March(Escalated { BranchOpenEnd, margin −3.8037e-6 })) }`; turned, and at the default and the least ε, every op builds. Main (`ea41991d16b`, review run 53167491605; `c7662963eca`, lane probe 53176879186) builds all six on the axes at `1e-6`.

The cause, traced (lane probe 53176872017, a trace in `ssi::march::BallExit::after_step`): the pair of the face above the groove, which reaches the apex, is a node there, so its sheet is cut by its cover's ball alone (centre `(0.203, 1.55, 0)`, radius `0.6827`). A march step from a state `1.0819e-3` inside that ball lands at `(0.0958, 2.2219, −0.0560)`, `3.8037e-6` past its sphere: inside the escalation band at `ε = 1e-6` (zero `1e-6`, escalation `1e-5`), so the open-end decision (`ssi::march::open_end::after_step`) escalates rather than pushing the branch onto the boundary. The crossing is transversal (the margin falls `1.08e-3` over one step), so the landing is a chance of where the steps fall, not a graze: main's march ends at the operation's ball, whose sphere it crosses elsewhere. Reading over the pair's own region moved the exit's sphere and, with it, where the steps land; any exit's sphere can be landed on in band this way, and the smaller cover's ball lies nearer the section's arcs.

## Done when

A march step that leaves a definitely-inside state and lands within the band past its exit's boundary ends the branch at the boundary (the boundary search from the last inside state, `push_boundary`, as a decided crossing does) or retakes a shorter step, rather than escalating, where the crossing is decided transversal; the grooved row builds on the axes at `1e-6`, and a row holds a step landing in band past a ball exit. This is SSI's open-end decision (`ssi/march.rs`), so the fix is SSI's ground: a seam note there.
