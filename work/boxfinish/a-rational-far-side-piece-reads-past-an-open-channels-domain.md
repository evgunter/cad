---
id: a-rational-far-side-piece-reads-past-an-open-channels-domain
kind: issue
title: A rational piece along a chart's far side reads past an open channel's domain, so the face reads no lever
status: closed
opened: 2026-12-21
priority: P2
cost: M
refs: [a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it, 9698]
closed: 2026-12-24
---

Filed by BOXFINISH's `boxfinish/collapsed-side-lever` (PR 9698), third
fix pass, item 2. Check 6 refuses nothing because of it: the face is
exempt, `NoLever`.

## What

`topo::spline_trim::Tiling::speeds_over` refuses a piece whose control
box reaches past the knot domain on a channel the chart is not closed
in. The box is the chains' own, held about the chart's start as the
chains are; the domain and the tiles are held about it by `held_out`, so
a polynomial piece on the domain's end is inside at `f64`. A rational piece's nodes come out of homogeneous form as
`((c − s)·w)/w`, which at `f64` is not `c − s`. Its box can end an ulp
past the held domain, and the face reads `NoLever` where `main` reads
its side.

## Size, measured

- Review 1 of PR 9698's second delta read: 22 of 63 domain and weight
  pairs.
- Review 2: 302 of 400 weighted domains, against 1 of 400 at weight 1.
- The third fix pass's head (one box, one coordinate system), on the
  row's shape with seeded two-decimal domains in `[−10, 10]` and weights
  in `[0.3, 3]`: 191 of 400 weighted far sides read no side, against 0
  of 400 at weight 1.

Reproducer: `spline_trim_area_rows.rs`'
`a_rational_piece_along_the_far_side_reads_its_side`, `#[ignore]`d on
this row.

## What would close it

Hold the open-channel test to the piece's curve, not its nodes' rounding:
- read the node's held coordinate before it is divided by its weight
  (the box of `h/w` with `h` and `w` as stored); or
- clamp a box to the held domain on an open channel where it passes by no
  more than its own nodes' division rounds, which needs that rounding
  stated as a bound, not charged.

The first keeps the module's `f64`-as-exact posture.

## Closed (2026-12-24)

No tile is asked for a piece's box, so a box that ends an ulp past the domain
costs nothing. `side_rows`' `a_rational_piece_along_the_far_side_reads_its_side`
reads every seeded domain and weight, and is no longer ignored.
