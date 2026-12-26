---
id: point-to-axis-rejection-is-spelled-by-hand-at-each-site
kind: issue
title: the point-to-axis rejection is spelled by hand at each classifier site, beside Vec3::reject_from
status: closed
opened: 2026-10-07
closed: 2026-12-24
priority: P4
cost: E
refs: [cylinder-offsets-read-at-a-stored-origin-off-the-reach]
---


## What

`geom_core::Vec3::reject_from` is the exported home of the rejection
`v − a(v·a)`, with its overflow and underflow bands documented. The
section classifiers and their neighbours spell it by hand instead:
`geom_brep::intersect::parallel_axes_at` (`d_vec`), `axes_feet`'s
callers, `plane_cylinder_ruled`, `topo::boolean::carrier_eq`'s private
`perpendicular`, `surface_group::off_axis`, `section_cert::axis_pose`,
`offset_axial`'s `Frame::radial`. `cone_cylinder_section`'s
`coc_coaxial` reads through `reject_from` since PR 4231.

Routing them through one spelling moves low bits of pinned margins, so it
is its own change with its own re-baselining. Grep `x - a * x.dot(a)` and
`perpendicular(` for the hit list.

Raised by PR 4231's review (S3).

Moved from TWICE to HONEONE on 2026-11-20, by `git mv`, when TWICE merged into HONEONE: TWICE held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEONE carries.

## Closed (2026-12-24, tracker clean-up): merged into `perpendicular-part-over-a-small-norm-outside-section-cert`

The fix here is one spelling of the same projection that the survivor asks for, at the same sites.
