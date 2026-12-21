---
id: a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it
kind: issue
title: A spline wall with a collapsed side reads no lever, so check 6 exempts it and its flipped bit passes
status: closed
opened: 2026-12-20
priority: P1
cost: H
refs: [a-spline-faces-material-side-is-read-by-no-sense-gate]
pr: 9698
branch: boxfinish/collapsed-side-lever
closed: 2026-12-21
---


Filed by BOXFINISH's `boxfinish/spline-sense-gate` (PR 9650), from both
delta reviews of its fix pass. Not closed in that PR: the PR reads spline
faces where main reads none, so this is coverage the PR does not yet
reach, never a refusal.

## What

Check 6's spline reading (`topo::spline_trim::chart_side`) meters the
loops' signed chart area to a length by a lever: the least metres a unit
of chart length is over the loops' window. The lever is the least, over
the chart's Bézier cells the window overlaps, of each cell's inf-side
arms (`spline_trim.rs` `window_arms`, ~1587, through
`chart_region.rs` `spline_chart_arms`, ~3075, which gates each arm
definitely positive). On a wall with a collapsed side the window reaches
the collapsed side, the arm there is zero, no arm gates, and
`chart_side` returns `ChartSideUnread::NoLever` (`spline_trim.rs` ~957
and ~961). The face is exempt although its chart area's sign is certain.
Every such wall read and agreed at `76def5740f`, before the side was
metered; now each is exempt, so a pinned-corner or lune wall with its
bit flipped passes check 6.

## Size, measured

- 31 `NoLever` reads in 10 rows of `pinned_corners_build` and
  `pinned_corners_at_the_loft_door`, over the whole `sweep` fast set
  (one review's count), all on honest bodies.
- 139 `NoLever` reads over 18 rows on the other review's wider slice,
  which also took slow rows, `a_wall_against_itself_at_its_collapsed_side`
  among them.

The largest exempt class of the spline reading in any corpus measured.

## Reproducer

`sweep` `pinned_corners_build::each_wall_of_the_wedge_flipped_alone_is_refused_at_the_sense_gate`
(`#[ignore]`d, red): the wedge's two triangle walls (`3v1`, `5v1`) are
unread, and each flipped alone reports `Ok(())`.

## What would close it

The lever has to stop being one global floor that a zero arm at one
point of the window throws away. One means, not a ruling: meter the area
and the perimeter per cell, a lower bound on the metric area summed over
the cells the region crosses and an upper bound on the metric perimeter
summed over the pieces, so a vanishing arm at the apex costs only its
own cell.

Two more ways the lever can be lost, neither exhibited:

- On a closed chart the window can reach past the knot domain (seen by
  inspection only, unsure). It can only move a face between read and
  exempt.
- A chart whose metres per chart unit is itself inside the band: each
  arm is gated against the band as a length (`spline_chart_arms`), so
  such a chart reads `NoLever` whatever the face's size. Remote at a
  run's ε, since the arm is a rate per chart unit and a chart parametrized
  so finely is not one a constructor mints.

## Closed

Closed by PR 9698 (2026-12-21).
- A spline wall's side is now read through a tiling of its chart. Each tile's speed is bounded, and the tiles are held about the same origin as the domain. That replaces the window lever that read zero at a collapsed side, so check 6 no longer exempts such a wall.
- The strip form for closed channels (from PR 9729) is read through the same tiling.
- Residue is filed:
  - `a-rational-far-side-piece-reads-past-an-open-channels-domain`;
  - `the-fold-evidence-is-a-point-sampled-normal-pair`;
  - PCERT's `a-spline-chart-short-and-far-from-zero-fails-pcurve-certification`.
