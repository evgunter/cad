---
id: an-end-on-a-collapsed-side-is-conceded-by-its-coefficients-not-its-side
kind: issue
title: A lean beside a chart's collapsed side is bounded only where its coefficients read exactly zero
status: open
opened: 2026-12-24
priority: P1
cost: M
---

**What happens.** A crease asks that no piece of the edge lean the other
way by more than ε (`keeps_within`, `crates/geom-brep/src/contact.rs`), and
the lean is bounded over the piece by the sine's coefficients times the
most that the norms' quotient is. That quotient is unbounded where the
chart's normal vanishes, as it does on a collapsed side, so a piece that
reaches the side is within ε only when its coefficients are exactly or
identically zero (`with_zeros`), however finely the edge is cut. The end
lies on a side where the partial along it is identically zero, so the
first coefficient is zero whatever its enclosure reads. The reader reads
that off the coefficients, and a coefficient an ulp off zero leaves the
edge unread.

This is what is left of `a-ruled-walls-collapsed-corner-reads-no-crossing-arm`:
its other half, the crossing arm at such a corner, is read, and every
wall of the rows below reads one (printed at `chart_arm_over`; the
`at_interval` row was not printed).

**The rows it refuses**, read before PR 10403 did away with the reading of
an edge's ends apart from the rest of it, and not run again since, with an unread edge refused at rest (the patch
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
  0.67 m and more and two rims are still unread; that this is
  what stops them is inferred from that, and was not printed.

`a_pinned_square_turned_6_0_is_embedded` (the first file), which main gained
later, is refused on two rims too. It is the same wall turned further, so it
is likely this; what stops it was not printed.

**Done when** a lean beside a collapsed side is bounded there by what the
side is and not by its coefficients' exactness, and the rows above build.
