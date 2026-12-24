---
id: the-certificates-own-parallel-cone-plane-is-derived-again-uncharged
kind: issue
title: The certificate's own classifier derives two parallel equal cones' plane again, with no rounding charge, for a pair no door lists
status: open
opened: 2026-12-23
priority: P3
cost: E
refs: [the-cone-poses-read-elsewhere-have-no-germ-frame]
---


Found by PR 10139's review (`sectcone/elsewhere-cone-poses`).

## What

Two cones of one aperture on parallel axes meet in one plane, through
the apexes' midpoint. The section value computes that plane once and
charges its rounding: `geom-brep` `pair_section/cones.rs:397`
`parallel_plane` reads `kc_parallel_apex_gap` and
`kc_parallel_conic_type` across a hand charge. Through the pair's door
(`ClosedDoor::ConeConeParallel`, `on_the_value`), the glue door's section
table holds that section, and since PR 10139's fix pass the interior-loop
guard reads it too (`topo` `boolean/ops.rs` `pair_verdict`).

The certificate's own classifier derives the plane a second time, with no
charge: `topo` `boolean/section_cert.rs:1322` sends a cone pair of one
aperture to `cone_plane_pair` (`:1341`). That function computes the same
normal and midpoint again, then reads the aperture margin
`section_cone_plane_aperture` across the plane as if the plane were given
exactly. It is reached wherever the pair is not held, which means the
guard on a table that reads no pairs (a sweep-only door's `Default`
table, `section_table.rs:357` `unheld_is_desync`), and the `classify`
rows of `section_cert`'s searches. Today no Boolean reaches it on a pose
that builds: two parallel equal cones refuse first at a seam's pierce
(`a-cone-seam-parallel-to-the-partners-generator-pierces-unsettled`).
Once that item lands it is live, on its own margin and lever.

## Done when

The certificate's parallel-cone arm reads the value's plane and its
charge. One way is for `cone_plane_pair` to ask the door for its listing
and read it with `of_pair_section`. Another is for `geom-brep` to export
`parallel_plane`, with the charge carried into the aperture margin. Either
way the plane is derived once, and a row places a pose in band of the
charge that the certificate does not decide.
