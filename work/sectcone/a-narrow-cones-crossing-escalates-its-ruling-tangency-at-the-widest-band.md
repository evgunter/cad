---
id: a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band
kind: issue
title: A narrow cone's crossing tangency escalates ruling_tangency at ε 1e-6, so its section is not built there
status: open
opened: 2026-12-17
priority: P3
cost: M
---


Filed from `the-r3-march-ends-no-branch-at-a-crossing-tangency` (PR 9559), measured on its probe at ε 1e-6 (run 50179953322) and locally.

The narrow cone of half-angle `0.2` (apex `(−2, ½, ½)`, axis `cos 0.2·x̂ + sin 0.2·n`, with `n` the unit cone's inward normal at `(0, ½, ½)`) is tangent from inside to the 45° cone about `z` at `(0, ½, ½)`, a crossing. At ε 1e-9 and 1e-12 its section is built and its crossing's arcs are carried (`cone_pair_section.rs` `a_cone_pairs_crossing_is_carried_to_it`). At ε 1e-6 the ruling sweep's ceiling over the crossing's core (`ruling.rs` `Ruled::ceiling`, `TANGENCY`) reads `1.3e-6`, in the escalation band, so `pair_section` escalates `ruling_tangency` before any march. Half-angle `0.3` reads `3.1e-6`. At `0.4` and `0.5` the section is built, and the march refuses `SsiError::SeedInNode`: a count witness lies about `0.029` from the crossing, inside the node cube (`node_cube_half` at 1e-6 is about `0.05`). The row pins the escalation at 1e-6.

Whether the ceiling's enclosure can be read tighter over a narrow core, and whether a crossing's cube should be narrower than the apex's reach where the count's witnesses stand near it, are the open questions.

**Widened (PR 9559's fix pass).** The same pair moved rigidly escalates `ruling_tangency` at ε 1e-6 too, in both orders: turned by `0.7` about `(0.3, −0.7, 0.65)`, and turned by `1.3` about `(1, 1, 1)` and moved by `(0.2, 0.1, −0.3)` (`cone_pair_section.rs` `a_moved_cone_pairs_crossing_is_carried_to_it`, probe 50218336119). At 1e-9 and 1e-12 both motions carry, two arcs. A cone × cylinder crossing moved off the frame at 1e-6 refuses its seed in the crossing's guard instead (`a-moved-crossing-pose-refuses-its-seed-in-the-crossings-guard`).
