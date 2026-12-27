---
id: an-edge-on-a-spline-walls-side-is-named-in-the-domain-only-where-an-enclosure-leaves-it
kind: issue
title: An edge on a spline wall's side is named in the knot domain only where an enclosure leaves it, so a box asks for turns and closures that its member does not
status: open
opened: 2026-12-27
priority: P1
cost: M
---

**What happens.** A chart coordinate past a closed channel's knot domain is read a whole number of domain lengths back
(`crates/geom-brep/src/chart_cover.rs`, `past`). Whether the channel closes, and how many turns the coordinate stands off, are asked only
where the coordinate leaves the domain. An image that runs along a side has its coordinate on the domain's end, so a box's enclosure leaves
it by a rounding and a member's does not. The box then holds verdicts that no member holds, and parts from it.

**Measured (2026-12-27, PR 11845's fix pass):** a closed tube and its edge along the seam (`image_record_rows`, `along_the_seam`), the gap at
its top moving by ±1e-14, at `Interval`. The mint certifies over the box and at three members, and the box holds one or two
`PlacementRead::ChartPlacement` Zero more.

**What is cured.** The mint's checks and the certificates of an image ask whether the net closes once, at every member (`NetClosure`): an edge
on the far side of an open wall, which is every loft's, now records alike.

**What is left.**
- The turns of a coordinate on a closed wall's seam (`Past::turns`), above.
- Readers of one point that ask the closure themselves: `named_in_domain` and `window_beside` (the dihedral's side), `windows_in_domain` (the
  edge's wedge), and `placed_on_net`. By reading; no box was run.

**What may cure it.** Reading the turns where the image is laid on a seam by structure, or asking at every member as `NetClosure` does.

**Done** when an edge along a side of a spline wall records alike over a box and at its members, through the mint, the wedge and the dihedral.

**P1**: a loft of one closed section has such an edge. No document is known to stop here.
