---
id: pierce-and-rim-balls-are-built-from-an-arm
kind: issue
title: A pierce's and a planar rim's extent balls are built from an arm, not from the runs' geometry
status: dispatched
opened: 2026-11-23
priority: P1
cost: M
branch: heldrecords/pierce-balls
---

Two extent balls are built from an arm through `ExtentBall::unsourced`, a region made from a lever:

- `topo::boolean::vtxfac::held_reads`: `ConsumedExtent::new(ExtentBall::unsourced(p, arm.length()))`, `arm` being the shortest arm the pierce's runs were ordered at (`PlannedRun.order`). The arm is then used as a lever as well (`PierceLever::of(..).within(arm.length())`), which is a margin's business.
- `sweep::blend::open::planar` (near line 961): `ExtentBall::unsourced(p, l1.arm_len.max(l2.arm_len).length())` (band's ground; listed here so the class is in one place).

`PlannedRun.order` holds a lever and no region, so the honest answer (a ball read off the runs' edges, `edge_cover`'s far distance from `p`) needs the plan's record to hold its runs' geometry. The `sizes-are-read-back-out-of-extent-levers` unit left this site for that reason.

## 2026-12-06 — the pierce's half, built from its runs' edges

`PlannedRun` holds its run's region: the ball about the pierce point out to the far distance of the covers of the edges of every corner its sectors lie in, cut sector to cut sector (`ExtentBall::of_covers_from`, read in `read_vertex_on_face`). `held_reads` hands `one_carrier` the ball enclosing its runs' regions; the shortest arm stays the germ line's, the bend charge's and `PierceLever::within`'s lever. A ring vertex's run in a face and a node's hold no region, and `held_reads` refuses one by name.

Not settled here: `ConsumedExtent`'s own doc asks for a ball enclosing both faces the carrier verdict compares, and the runs' region holds the own face's corner edges near the pierce, not the held face. Whether the verdict is consumed over the runs (what it decides is whether the face holds the pierce point) or over both faces is the question `oneround`'s `the-sector-machinerys-defects-found-while-weighing-what-a-bound-holds` names.

The planar rim is band's: `work/band/a-planar-turns-mitre-section-ball-is-built-from-the-links-arms.md` (the edges' ball under-states the bands' region; which region is band's call).
