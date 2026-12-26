---
id: a-curved-rational-charts-width-reads-far-under-its-truth
kind: issue
title: A curved rational chart's width reads far under its truth, so check 6 reads its side only at a band far under its width
status: closed
opened: 2026-12-21
priority: P2
cost: H
refs: [a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it, 9698]
closed: 2026-12-24
---

Filed by BOXFINISH's `boxfinish/collapsed-side-lever` (PR 9698) from its
fix pass. It is the part of review item 5 ("quartering serves the
margin") that the pass did not reach. Check 6 refuses nothing because of
it: a bound read under the truth only exempts, as `Thin` or `Undecided`.

## What

`topo::spline_trim::chart_winding` meters a spline face's signed chart
area to a lower bound on its metric mean width `2·A_m/P_m` over tiles of
the loops' window (`Tiling`). Each tile reads
`geom_brep::chart_stretch_inf`'s hull bounds over its restricted cell:
an area-element floor and speed ceilings. Each boundary piece is metered
at the speeds of the tiles it meets. Where the margin has no side, the
ladder quarters the tiles that cost it, under `TILE_READS` (64).

On a strongly curved rational patch, the hull bounds tighten too slowly
for 64 reads to come near the truth. Measured at the PR's fix-pass head
on `spline_trim_review_rows.rs`'s charts, over the unit square: the
reading's threshold (the largest band zero at which it reads a side)
against the true width by the midpoint rule.

| chart | reads a side below | true width |
|---|---|---|
| `curved()`: bicubic, weights `0.05` to `8` | `2.9·10⁻³` (`1.7·10⁻³` at `891a4f3e68`) | `0.934` |
| `collapsed_side()` | `0.134` | `0.312` |
| `lune()` | `0.120` | `0.420` |

So a curved rational face narrower than about 300 times the band reads
no side, where its width would allow one.

## What would close it

The terms the reading is loose in:
- the element floor and the speed ceilings, read per tile off the
  hull;
- the per-piece runs, Floater's `n·(w_max/w_min)²` over the
  longest leg.

Either a tighter per-tile reading (the signed hull of a smaller tile
converges, but slowly at a 160:1 weight spread), or a larger tile
budget spent only where it is measured to help. Neither is a design
question: it is cost against reach, and the corpus shows the reach. Over
the `sweep` fast set at the default ε and at `1e-6`, no former
`NoLever` read ends `Thin` or `Undecided`. Measure a corpus with
rational walls before building it.

## Closed (2026-12-24)

No width is read any more. The side is read at a point that stands ε or
farther from every edge in space (`topo::spline_trim::side`), and no bound
on the chart's metric enters. On this row's `curved()` patch, weights from
`0.05` to `8`, a strip 3ε wide at its widest reads its side and one 1.5ε
wide does not (`side_rows`' `a_strip_on_a_curved_rational_sheet_is_read`),
where a face under about 300 times the band read none.
