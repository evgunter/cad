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
- **Which seam line the image lies on.** A point on the seam has a foot at each end of the channel, and a rounding decides which one
  `one_a_seam` and `entry` (`carrier_image.rs`) keep. Both images certify, a lap apart. Pose: the closed tube of `image_record_rows`, its
  edge the ruling along the seam, the top's width 0.6 ± 1e-11: the box and one member are at `u = 0`, two members at `u = 1`. The record says
  which end the image stands at (`PlacementRead::ImageAtU`, `ImageAtV`), so the two part, which is safe and refuses the leaf.
- The turns of a coordinate on a closed wall's seam (`Past::turns`), above.
- **Readers that ask the closure themselves, only where a point or an enclosure leaves the domain**: `named_in_domain` and `window_beside`
  (the dihedral's side), `windows_in_domain` (the edge's wedge), `placed_on_net`, `past_the_seams` (`ssi/certify.rs`, the trimmed
  quadrature through `props/quad/cover.rs`) and `named` (`chart_cover/laps.rs`, a crossing's feet). By reading; no box was run. The
  closure being asked in two ways, by `NetClosure` and by these, is what breeds them (the reviews of PR 11845).

**What may cure it.**
- The line chosen by structure, always the domain's low one, with a rule for a foot a rounding short of it. This moves stored images at `f64`.
- The turns read where the image is laid on a seam by structure.
- One way to ask the closure: every reader takes a `NetClosure`.

**Done** when an edge along a side of a spline wall records alike over a box and at its members, through the mint, the wedge and the dihedral.

**P1**: a loft of one closed section has such an edge. No document is known to stop here.
