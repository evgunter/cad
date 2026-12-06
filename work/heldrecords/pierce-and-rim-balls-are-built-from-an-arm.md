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

## 2026-12-06 — the pierce's half: the verdict reads both faces

`one_carrier` reads its carrier ladder over the ball enclosing both faces it compares (`boolean::carrier_pair::pair_extent`, `ConsumedExtent`'s contract), not a ball about the pierce point; an extent that does not read is no verdict, and the face is read. `PlannedRun` keeps its lever and holds no region: the shortest arm meters the held face's margins (`bool_germ_line`, the bend charge, `PierceLever::within`). Pinned by `vtxfac_held_carrier_rows`: a long wall tilted off a short one's carrier, passed over at the pierce's arm and read over both faces.

The planar rim is band's: `work/band/a-planar-turns-mitre-section-ball-is-built-from-the-links-arms.md`.
