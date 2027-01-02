---
id: a-ray-whose-quartic-did-not-settle-ends-unread-so-beside-a-sliver-its-escalation-reads-terminal
kind: issue
title: A ray whose torus quartic did not settle ends as a graze, so beside a terminal sliver the walk's escalation reads terminal
status: open
opened: 2026-12-23
priority: P3
cost: E
---

`topo::ray_walk::walk` ends every `RayFault::Graze` as
`AttemptEnd::Unread`, a claim that the ray read nothing at any member.
`solid_contain::torus_crossings` maps every `Unsettled` but a
disagreeing count to `Graze`, `Floor` and `Exhausted` among them, which a
narrower box may settle. Where the walk's other rays end on terminal
slivers and none answers, the question's escalation is then marked
terminal, and a leaf is refused (`SliverTerminal`) that a split might
have certified.

It costs certified mass and never gives a false certificate. Older than
PR 9850, whose delta review found it by reading; no document is known to
reach it. A fix gives such a ray an ending of its own
(`AttemptEnd::Unsettled`), apart from a ray that truly grazed. (BOXFINISH
solid-rays lane, 2026-12-23)

## 2027-01-02: two more ways in

A torus's roots are placed on the line's own distance
(`crates/geom-brep/src/curve_face/torus_place.rs`), and over a box that door
refuses by `Unsettled::Unparted` and `Unsettled::Reach`. `torus_crossings`
ends both as `Graze`, and a narrower box settles either. They are met far
oftener than `Floor` and `Exhausted`: on lines drawn within a few bands of a
tangency, over boxes up to a twentieth as wide as the line is deep in the
tube, two in five. (ONEROUND, PR 12435)
