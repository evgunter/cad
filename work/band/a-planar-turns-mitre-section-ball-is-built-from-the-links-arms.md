---
id: a-planar-turns-mitre-section-ball-is-built-from-the-links-arms
kind: issue
title: A planar turn's mitre section ball is built from the links' arms, not from the bands' region
status: closed
opened: 2026-12-06
closed: 2026-12-11
priority: P1
cost: M
pr: 8995
branch: band/mitre-ball
---


`sweep::blend::open::planar::turn_plan` hands `cylinder_cylinder_section` the ball `ExtentBall::unsourced(p, l1.arm_len.max(l2.arm_len).length())`: the turn vertex out to the links' sampled diameters (`Link::arm_len`), a lever taken as a region. It is the last caller of `ExtentBall::unsourced` once `heldrecords`' `pierce-and-rim-balls-are-built-from-an-arm` lands (the pierce half: `topo::boolean::vtxfac::one_carrier` reads the ball enclosing both faces it compares).

The extent home serves the edges' ball in a few lines (`ExtentBall::of_cover_from` of each of `turn.meet.trihedron.edges`' covers about `p`, `ExtentBall::enclosing` of the two). It was not taken there because the mitre section is consumed on the two bands, whose points stand up to the blend radius off the edges, so a ball holding the edges alone under-states the region (the wrong-answer direction, `geom_brep::extent` module docs); whether the ball is the edges' widened by the radius, or the bands' own covers over the turn's run, is this program's call, and either moves `MitreSection` verdicts that want a sweep verdict diff of their own.

Owed: the ball read off the region the section is consumed on, and `ExtentBall::unsourced` deleted with its last caller (`scripts/gates/lever-sources.counts` drops `crates/sweep/src/blend/open/planar.rs`).

## Closed

2026-12-11. `turn_plan` reads the section over `mitre_region`: the ball `ExtentBall::of_cover` names of the hull of each edge's cover (`topo::edge_cover`) and its two trimlines' covers (`Curve3::cover_over`), each trimline over the window from the vertex and the edge's far end to where the turn ends it (`TurnMeet::crossing` on the shared face, `Turn::foot_on` on the other). A cylinder band on plane supports lies at each station in the triangle of the edge's point and its trimlines' points, so the hull holds both bands over their runs and the turn's run-out. The blend radius was not the widening: a fillet's trimlines stand `r·cot(θ/2)` off the edge, past `r` on an acute dihedral, and the extent home's one widening door (`ExtentBall::of_cover_within`) is held by `lever-doors.sh`. `planar.rs` drops off `lever-sources.counts`; `ExtentBall::unsourced` keeps one caller, `topo::replace_face::moved_region`, so it stays; its deletion is `work/oneround/unsourced-levers-await-a-source.md`'s. Pinned by `a_turns_mitre_region_holds_both_bands`, red under the arms' ball, and `an_asymmetric_overruns_mitre_region_holds_both_bands` (the review's), red without the turn's run-out or under the edges widened by the radius.
