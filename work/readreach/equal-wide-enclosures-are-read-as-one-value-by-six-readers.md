---
id: equal-wide-enclosures-are-read-as-one-value-by-six-readers
kind: issue
title: At the interval scalar, two equal enclosures wider than a point are read as one value by six readers
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by the sweeps PR 9980 makes of readers that take equal ends for one
number.

Two enclosures with the same ends are not proven to hold one real, each
having been computed on its own, so equal wide ones are not to be read as
one. At `Interval` these readers answer "the same" on equal
certified ends that may be wider than a point:

- the four that ask `Real::same_number` (`crates/geom-core/src/real.rs`):
  - `crates/sweep/src/blend/reach.rs` `same_frame`: a "yes" reads one
    band's bounds in the other band's meridian sheet. This is the one
    that states a bound that does not hold.
  - `crates/topo/src/spline_trim.rs` `close_gap`: a "yes" lays no segment
    between two ends of a chain.
  - `crates/topo/src/props.rs` `vertex_rings`: a "yes" keeps one of two
    points of a polygon whose area and volume are then summed.
  - `crates/geom-brep/src/extent.rs` `same_point`: a "yes" passes a check
    that two reaches were read at one point; the gap between their rays
    is carried either way.
- the two that compare radii already lifted to `Interval`:
  `crates/topo/src/props/quad_lane.rs` `spiric_wall_edge` and
  `crates/geom-brep/src/props/quad/projected_edge.rs` `of_image`: a "yes"
  takes an image's radius for its chart's.
- one in a repeated band's net, brought by main after the sweep:
  `crates/geom-brep/src/props/quad/cover.rs` `same`: a "yes" takes the
  seam row's weights at its two ends for one weight.

**At `Sym` the first four are closed**: `Sym::same_number` answers by the
expression, one node or a difference the structural question proves zero,
so two parameters over one bracket are two values.

**Established**: the wrong "yes" states a false bound at the comparator.
Two vertical axes that move apart over `±0.05` share one bracket; read as
one sheet, the bound stated for a cell is `0.010` where a member has
`−0.085` (`two_axes_moving_apart_over_one_bracket_are_two_frames` in
`reach.rs`, which pins it at `Sym`). At `Interval` the same two axes are
still one frame.

**Not established**: whether any document reaches one of the six at
`Interval` with two different reals. Each caller expects a copied datum.
A washer whose two rims move on their own refuses before the bound
matters.

**Why a "no" to every wide enclosure is not the fix**: a copy has its
original's enclosure and nothing else, so the "no" would also be given to
a copy, and `CornerArm::of` (`crates/geom-brep/src/sector_shape.rs`)
panics where its two reaches were not read at one point, which over a box
at `Interval` they always are. The readers need the datum's identity
passed to them (a key, or one value handed to both sides), not a better
comparison of two numbers.
