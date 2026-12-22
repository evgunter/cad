---
id: spline-control-drift-is-not-charged-and-tracked-is-retired
kind: unit
title: A spline cut is a convex blend of exact control data and charges no drift: Tracked and its doors are retired
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/spline-drift
refs: [8299, 7652]
closed: 2026-12-18
pr: 9012
---


## The unit

U2 of the re-posing census (`analysis/oneround/reposing-census/units.md`
and `sites.tsv` on `oneround/reposing-census` at `a2addf0122`), under
Ev's answer on PR 8299. Forty-nine sites in `topo::spline_trim` and
`geom_brep::pcurve_cache::spline_incidence`: a cut is a convex blend of
exact control data with weights shown positive, so it is well
conditioned and the control drift PR 7652 charged is a pad.

- `Cut` and `Cell` hold plain `T`; `Patch::floor` and `Net::floor` read
  `Margin::of(gap)`.
- `Piece::bbox` carries its nodes as the enclosure they are and takes
  the box as their hull. The bracket half-width `Tracked::at_middle`
  holds is an enclosure's width, not rounding, and stays as one.
- `Piece::halves` re-spells the `f64` de Casteljau step `Rounded::step`
  holds, bit for bit as `SpanLocate::homogeneous_step` has it, so that
  pieces sharing an end stay identical.
- Deleted from `geom_core::running`: `Tracked`, `net_drift`,
  `dehomogenized`, `box_drift`, `Rounded::{outward_ends, ratio, step}`;
  `with_charge` loses its spline callers.
- Rows on other slates this re-frames, edited by the unit and not
  closed unread: `splice`'s
  `the-spline-face-floors-read-charge-is-wider-than-its-read` (the
  charge goes) and `charttail`'s
  `the-spline-chart-arms-read-an-uncharged-f64-cut` (it asks for a
  charge; the cut is well conditioned).

Floors only rise, so the census reads no new refusal; a cell within
`u·reach` above the band's zero on a far chart reads excluded where it
read in band. The lane measures base against head and counts what
moves.

## Tier

M. A single FULL review on Fable 5.2: the bit-identity of the shared
step and the enclosure that must not be deleted with the charges are
claims a reader has to check by running, not by reading.

## Closed

Merged as PR 9012 on 2026-12-18 (merge `b775245944`, head `39b0fb0e19`), over main's `enclosure_mints` red (held by SPLICE). The review's three MAJORs were fixed with rows; the delta read approved. Two points at ε 2.5e-13 newly refuse; they lie 1.04ε and 1.78ε off the exact chart, so the head is right, and that ε is below PR 9580's least.
