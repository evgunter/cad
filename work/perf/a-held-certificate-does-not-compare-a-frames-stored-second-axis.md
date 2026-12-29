---
id: a-held-certificate-does-not-compare-a-frames-stored-second-axis
kind: issue
title: a locus or pcurve certificate is read for a carrier or surface that differs in a stored rounding
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P3
cost: E
refs: [a-frames-second-axis-is-read-off-two-sources]
---


Two holders decide by `geom::Surface::shares_content_by` and
`Curve3::same_content_by` that a certificate is read instead of derived:

- the edge's locus (`crates/geom-brep/src/locus_certificate.rs`,
  `LocusCertificate::run_of` for the carrier, `one_surface` for the
  surfaces);
- a pcurve row's certificate (`crates/geom-brep/src/pcurve_cache.rs`,
  `RowSupport`'s compare).

Both comparisons leave out numbers that the rest states to a rounding:

- **A frame's second axis**, stored beside the first and the third. A reader
  of `RigidMotion::v` reads it.
- **A loop's openings** (`PeriodicNurbs3::base` and `two_turns`), stored
  beside the cyclic data, and the degree, which is the opening's. A move maps
  the openings and the cyclic data apart (`map_points`), and every evaluation
  reads an opening.

So what is held is not to the last bit what would be derived.

## The openings are reached

Found 2026-12-29 by a probe, through public doors: two rods, united where a
joint loop's base point has a coordinate near zero (about 1e-16) and the
cylinders' origins do not, then moved along that axis by 2^-k, k from 40 to
79. The move is lost in every cyclic point and in both surfaces, and not in
the point that an opening inserts. The held certificate covers the moved
edge (`covers` is true) in all 9,424 edge cases found with other openings and
equal content.

The recipe, for the row that comes with the fix:

1. Build rod 1 (radius 1, along `z`, eight long, about the origin) and rod 2
   (radius 0.5, turned onto `x` by a quarter turn about `y`), as
   `sweep::test_support::rod_joint::RodJoint` does; radius, tilt and lift of
   (0.5, 0.3, 0), (0.8, 0.3, 0.45) and (0.4, 0.2, 0.1) do too.
2. Unite them, and read a `Curve3::Periodic` edge's `base_opening()` at
   `base_span().0`: the point `b`.
3. Build again with both rods first moved by (0.375, 0.625, 0.875), one
   coordinate of it replaced by that of `-b`, and unite. The placement comes
   before the union, so that the loop is certified where it stands. Moving
   the united body instead leaves a certificate that covers nothing there.
4. Move the result (`moved`) along that axis by ±2^-k, k from 40 to 79.
5. Of each edge before and after, keep those whose carriers have
   `same_content_by` true and `same_numbers_by` false, and ask the moved
   edge's `certificate().locus()` whether it `covers` its own carrier, span
   and surfaces.

The size is a rounding. In 186 of the cases the two loops evaluate apart at
one of 1,024 parameters, by 2.2e-19 at most, against a band of 1e-9. No wrong
verdict was found, and none was looked for; the held distances were not
compared with fresh ones. `RowSupport` was not probed.

By reading, a test build does not see it: `LocusCertificate::prove_again`
proves the held certificate on its own carrier, and not on the asker's.

No body is known that reaches the second axis. Its fixture is made with
`geom_core::test_support::stated`
(`contact_certificate::support_rows::a_second_axis_alone_tells_two_supports_apart`).

## Closed

`LocusCertificate::covers` and a pcurve row's support compare every number
(`Curve3::same_numbers_by`, `Surface::same_numbers_by`), and an edge moved as
above is proved again. The row is
`crates/sweep/tests/a_held_locus_compares_every_number.rs`.

- **The second axis differs on real bodies, by the sign of a zero**: a plane
  run back stores `-0` where one built there stores `0`. Told apart, a lofted
  wall less a level box proves 8 edges again that it had read
  (`a_chord_on_a_spline_wall_reads_its_sections_proof.rs`). So
  `Frame::same_numbers_by` leaves that sign out.
- **A row's support was not reached.** In the finish of the moved joint, in
  cuts of plates and in the finish of the certification corpus no row was
  asked about a support of equal content and other numbers.
- **What is served did not change**: a cut of a plate at 24 and at 99 holes, a
  dimple, a finish, a cut at `Interval` and the corpus read and derive as many
  loci and rows under either comparison.
- **The pin still proves the held support.** A test build sees nothing of
  what `covers` leaves out, and `locus_certificate`'s module docs say so.
