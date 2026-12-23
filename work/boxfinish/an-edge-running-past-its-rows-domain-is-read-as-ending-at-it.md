---
id: an-edge-running-past-its-rows-domain-is-read-as-ending-at-it
kind: issue
title: The contact reader answers a class for an edge whose image runs past the row's own domain, however far
status: closed
opened: 2026-12-23
priority: P3
cost: E
closed: 2026-12-23
pr: 10036
branch: boxfinish/a-wall-is-compared-with-its-edge
---


Found by PR 10049's review, on main too.

`net_cover` and `plane_cover` (`crates/geom-brep/src/contact.rs`) take the row's parameters at an edge's
two ends off its image, and read the knot spans between them. An end past the row's own domain is read as
if it were the domain's end: `runs_over` clamps it, and before PR 10049 `net_pieces` never compared the two.
On knots `0, 1, 2` with a metre a span, an edge whose image runs from 0 to 3 answers one crossing, and
its last metre is on no face.

No caller is known to ask it: certification holds an edge's image to its chart's domain first. Read, not traced
for every caller.

**What closes it.** Refuse where the length past the domain, at the end span's speed, is not within the
band. That is one more decision on the log of every shared row, so it moves the pinned records.

## Closed

By PR 10036, by type: `net_cover` and `plane_cover` take each wall's image as a `PcurveCache`, whose certificate holds the edge's image to its chart's domain, so an image that runs past it does not reach the reader. A walk's uncertified image (`SideImage::derived`) is never read as a row.
