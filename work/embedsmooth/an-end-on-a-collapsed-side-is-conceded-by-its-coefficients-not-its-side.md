---
id: an-end-on-a-collapsed-side-is-conceded-by-its-coefficients-not-its-side
kind: issue
title: The contact reader concedes an end on a chart's collapsed side only where its coefficients read exactly zero
status: closed
opened: 2026-12-24
closed: 2026-12-30
priority: P1
cost: M
---

**What happens.** The end reading (`end_read`,
`crates/geom-brep/src/contact.rs`) concedes a sine's lower orders at an
end on a chart's collapsed side only when every coefficient there is
exactly zero, since the norms' bound is unbounded where the chart's
normal vanishes. The end lies on a side where the partial along it is
identically zero, so the order-0 coefficient is zero whatever its
enclosure reads. The reader reads that off the coefficients, and a
coefficient an ulp off zero leaves the end unread, and the edge with it.

This is what is left of `a-ruled-walls-collapsed-corner-reads-no-crossing-arm`:
its other half, the crossing arm at such a corner, is read, and every
wall of the rows below reads one (printed at `chart_arm_over`; the
`at_interval` row was not printed).

**The rows it refuses**, with an unread edge refused at rest (the patch
kept by `an-unread-edge-is-left-unmarked-not-refused-at-rest`), at the
default ε:

- `a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out`
  (`crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs`):
  a pinned square's rim against its turned cap plane, whose order-0
  coefficient reads `[0, 4.4e-15]` at the corner (`contact_touch`, margin
  `Invalid`);
- `a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_f64`, in the
  pose turned about a generic axis, where it reads `-9.1e-17`, and
  `..._at_interval` (the same file);
- `a_half_disc_turned_in_the_last_slab_builds_a_lune_on_a_straight_slab`
  (`crates/sweep/tests/pinned_corners_build.rs`). Its walls read arms of
  0.67 m and more and two rims are still unread; that the end reading is
  what stops them is inferred from that, and was not printed.

`a_pinned_square_turned_6_0_is_embedded` (the first file), which main gained
later, is refused on two rims too. It is the same wall turned further, so it
is likely this; what stops it was not printed.

**Done when** an end on a collapsed side is conceded by the side and not
by its coefficients' exactness, and the rows above build. It waits on the
row that rewrites the end reading.

## Closed

The side is asked, and not its coefficients. Where the wall's net holds one
stored point along that end of the row, the wall's direction across the row
is read with the vanishing factor divided out (`PosedRow::ways`,
`crates/geom-brep/src/contact.rs`), so the end reads an angle and concedes
nothing. It did not need the rewrite of the end reading that it was parked
on. With an unread edge refused at rest, every row above builds at 1e-9,
1e-6 and 1.37e-12 but one:
`a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_interval`. Its
posed corner is a wide box, whose two copies may be two members, so nothing
is divided there. What is missing is the statement that the side is one
point, which is `a-lunes-wall-refuses-at-its-tips-at-interval-where-its-pose-rounds`.
