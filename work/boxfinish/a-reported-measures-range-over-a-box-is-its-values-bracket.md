---
id: a-reported-measures-range-over-a-box-is-its-values-bracket
kind: issue
title: The range a measure or a stackup reports over a box is the value's bracket, which counts a shared parameter twice
status: parked
opened: 2026-12-06
priority: P2
cost: M
blocked_on: [a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice]
---


ERROR-DESIGN E12's Decision (Ev, PR 7852, 2026-12-06) names the range
a measure reports among the reads that enclose the expression. E12's
own example reports [-2.09e-9, 2.00e-4] for a margin whose true range
is [5.79e-5, 1.42e-4]. Named by the three designers of the wide-support fork when Ev asked how far PR 7852 reaches (2026-12-06; `probe/briefs/fork-wide-support/A-reach.md`, `B-reach.md`, `C-reach.md` on `boxfinish/briefs`), each from the tree. The site-by-site hit list is the reach census's (`probe/reach-census.md` on `boxfinish/reach-census`), appended here when it reports.

**Where a range is reported off the value's bracket today.**
`editor_core`'s measure and stackup reports and `assert_bound`.
`check-7s-volume-reading-is-loose-over-a-box` is the volume's
instance. M26 part 1 (the tour's first drive): 812 `assert_bound`
crossings stay undecided under the first-order reading.

The unit reads a reported range through the door the sign uses.
M26 part 2 measures a reported range against its members' spread: if
reported ranges are already within a few percent, this row is tidiness
and its band stands; if not, it is a wrong number shown to a user and
is re-banded.

Signed: (BOXFINISH orchestrator)

## Sites (2026-12-06), from the reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`; read at the sites unless marked swept), appendix B-editor and B-topo

- **One funnel**: `read_leaf` (`editor-core/src/eval/mod.rs`) reports
  `certified_bracket(value)` and `(value.lo(), value.hi())` of the
  `Sym<Interval>` in hand: the value channel, the expression dropped.
  Inherited by `stackup::worst_case`, `report::leaf_histogram` (which
  tabulates the stored bracket even where a domain violation leaves
  `certified_bracket` empty, by its doc), `drive::assertion_at`
  (`pncad`) and the tour's `certified_pin_boxes`.
- **Kernel**: `topo`'s mass properties (`from_computed` of a midpoint
  plus a pad), the quadrature lane's `FaceCutBounds`, the closed-form
  props lane. Bounding boxes prune only: loose, never wrong, not hits.
- `pncad-py` has no box measure door.
The census prices this P1 H; the band here stands on M26 part 2's
number (how far a reported range is from its members' spread).
