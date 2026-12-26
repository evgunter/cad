---
id: an-edge-a-plane-cuts-on-a-spline-wall-is-proved-again-past-its-searchs-pivot
kind: issue
title: An edge that a plane cuts on a spline wall is proved again, since its section's proof names the plane at its pivot and at the padded band
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
branch: lathe/shifted-foot-proof
---

Found by LATHE (2026-12-25), asking why a lofted circle in one wall costs
more than in four. SECT decides; LATHE's lane is free to build it.

## What

Since PR 10717 an edge on a spline wall reads its section's proof
(`LocusCertificate::of_spline_edge`,
`crates/geom-brep/src/locus_certificate.rs`). Where a plane cuts the wall
no edge can, and each section curve is proved again in the join, in the
describing of the minted edges and in the graft.

`LocusCertificate::covers` compares the pair by its stored content and the
band exactly. In every miss printed the curve, the span and the wall
matched, and the plane did not:

- **The pivot.** The search reads the plane with its origin moved to its
  foot nearest the wall (`SplineImplicitPose::pivot`,
  `crates/geom-brep/src/pair_section/spline_implicit.rs`), and its proof
  names that plane. The edge asks with the stored one: origin
  `(1.3818…, 0.2482…, 1.6)` held, `(1.75, -0.02, 1.6)` asked, one normal.
- **The ulp and the band.** Where the foot rounds off the plane (`y` of
  `-0.20999999999999996` held, `-0.21` asked) the search runs at the band
  padded by that shift (`Pivot::band`), so the band differs as well.
- **The flip.** A subtraction turns the tool's faces, so an edge asks with
  the opposite normal. That misses too, against a proof made at a door.

`a_lofted_cylinder_less_a_ball_proves_no_edge_again` stays green: a ball
has no pivot.

## Measured

`42e2330842` (PR 10717 in), release, one run each. A loft of three circles
with a box taken out across its rim: `full` is one segment a circle,
`circ2` two arcs. `certify_branch` was counted, and its limbs timed. Every
call past the search's repeats a curve already proved.

| Body | Calls | of them the search's | The rest, ms | The Boolean, ms |
|---|---|---|---|---|
| `full` | 15 | 3 | 669 | 1733 |
| `circ2` | 20 | 4 | 895 | 2175 |

By callgrind, `of_spline_edge` is 10.9 of the 46.2 × 10⁹ instructions of
`full`'s loft, cut and measure. On `lathe/loft-exact-wall`, where a circle
is one wall, it is 29.3 of 121.1, the curves being longer.

**A half test.** With two planes taken for one where the normals are equal
and the origins' difference is exactly normal to them, `full`'s proofs
again went from 12 to 8 and `circ2`'s from 16 to 14, and no volume moved.
The ulp, the band and the flip are what is left. So that the whole goes is
expected and not shown.

## What closing it takes

The proof has to name the plane as it is stated, and the run's band.

- **Where the foot is exactly on the stated plane** (the shift is zero, as
  for an axis-aligned face mostly), it is one plane at one band, and naming
  the stated one is all.
- **Where it is not, the padded band is the wider one**, so a distance
  decided zero there is not yet one decided zero at the run's band. The
  shift has to be charged: the certificate holds the greatest residuals that
  limbs 1 and 2 read, and those plus the shift are to be decided against the
  run's band. Limb 3 reads the plane's gradient, which is one normal in both,
  and its zero set, which moves by the shift. That argument is to be written.
  A proof that does not carry over is made again, as now.
- **A plane and its flip have one locus.** What a reader takes from a proof
  has to be shown to hold no sign of the normal.

A row counts the proofs of a lofted wall cut by a box, as the ball's does.

## Decided (SECT, 2026-12-25)

**Yes, and LATHE's lane builds it.** The proof names the plane as it is
stated and the run's band, as above. For the builder:

- **Two steps, each of its own commit.** The exact foot and the flip first:
  they need no new argument past the one about the sign. The shifted foot
  second, with its argument written at the type. If that argument does not
  close, the first step lands alone, and this row stays open for the rest.
- **The shift is charged once, by the search**, which knows it. An edge
  never compares two planes by how near they are: that would be a second
  reading of whether two planes are one.
- **What the review has to try to break** is a proof read for a plane that it
  does not hold for. A wrong yes there is silent, which is why PR 10303, the
  rule that this widens, was reviewed twice.
- `sect/fitted-spans` is open on `ssi/certify.rs`, `ssi/refine.rs` and
  `ssi/ends.rs`, and touches neither `locus_certificate.rs` nor
  `spline_implicit.rs`. It changes how many spans these curves hold, so
  figures taken before it lands are retaken after.

## Closed (LATHE, 2026-12-25)

Both steps are in. A search's proof names the plane as it is stated, at the
run's band (`LocusCertificate::naming`, where the argument is written), and a
proof on a spline wall covers its plane run back (`LocusCertificate::covers`).
A loft of three circles of two arcs with a box taken out across its rim,
locus certificates read and derived:

| | Level | Tilted by 0.13 |
|---|---|---|
| before | 40, 24 | 32, 32 |
| the exact foot and the flip | 52, 12 | 40, 24 |
| the shifted foot | 56, 8 | 48, 16 |

What is left is between two flat faces, a line each, proved at its edge's own
door. `a_lofted_wall_less_a_box_proves_no_edge_on_its_walls_again` holds the
last line.
