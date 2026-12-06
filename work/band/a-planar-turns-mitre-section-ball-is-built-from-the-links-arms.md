---
id: a-planar-turns-mitre-section-ball-is-built-from-the-links-arms
kind: issue
title: A planar turn's mitre section ball is built from the links' arms, not from the bands' region
status: open
opened: 2026-12-06
priority: P1
cost: M
---


`sweep::blend::open::planar::turn_plan` hands `cylinder_cylinder_section` the ball `ExtentBall::unsourced(p, l1.arm_len.max(l2.arm_len).length())`: the turn vertex out to the links' sampled diameters (`Link::arm_len`), a lever taken as a region. It is the last caller of `ExtentBall::unsourced` once `heldrecords`' `pierce-and-rim-balls-are-built-from-an-arm` lands (the pierce half; `topo::boolean::vtxfac::held_reads` now reads its runs' edges through `ExtentBall::of_covers_from`).

The extent home already serves the edges' half in a line: `ExtentBall::of_covers_from([body.edge_cover(e1).ok().as_ref(), body.edge_cover(e2).ok().as_ref()], p)` over `turn.meet.trihedron.edges`. It was not taken there because the mitre section is consumed on the two bands, whose points stand up to the blend radius off the edges, so a ball holding the edges alone under-states the region (the wrong-answer direction, `geom_brep::extent` module docs); whether the ball is the edges' widened by the radius, or the bands' own covers over the turn's run, is this program's call, and either moves `MitreSection` verdicts that want a sweep verdict diff of their own.

Owed: the ball read off the region the section is consumed on, and `ExtentBall::unsourced` deleted with its last caller (`scripts/gates/lever-sources.counts` drops `crates/sweep/src/blend/open/planar.rs`).
