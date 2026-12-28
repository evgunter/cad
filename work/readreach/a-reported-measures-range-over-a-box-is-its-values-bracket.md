---
id: a-reported-measures-range-over-a-box-is-its-values-bracket
kind: issue
title: The range a measure or a stackup reports over a box is the value's bracket, which counts a shared parameter twice
status: open
opened: 2026-12-06
priority: P2
cost: M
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

- 2026-12-20 — moved from BOXFINISH to READREACH by the track split (BOXFINISH log, 2026-12-20).
- 2026-12-21 — **Two more reported brackets from check 7** (BOXFINISH,
  PR 9719). That PR moves check 7's certifying read at an enclosing
  scalar to the role walk's own sum, read through the read door, and
  away from the interval re-derivation. Two reported ranges then follow
  it and stay this row's:
  - The bracket an unresolved sign reports, `SignCertificate::outward_volume`
    (`crates/topo/src/props.rs`). At an enclosing scalar this is now the
    walk's own enclosure stepped one ulp outward, where it used to be the
    face-by-face re-derivation.
  - `deciding_walk`'s relation steps (`AtMost`, `AtLeast`, `Contains`).
    These are decisions, and that PR moved them by the same policy: the
    walk's own settlement stands at an enclosing scalar.
  The reported ranges are still the value's bracket. (boxfinish/plate-past-the-junction lane)
- 2026-12-24 — **`outward_volume`'s range can be no range** (BOXFINISH,
  `boxfinish/a-boxed-plates-volume-gives-its-bracket`). Over a plate with a
  hole, `r ∈ [0.09, 0.41]`, `d ∈ [0.34, 0.66]`, the walk's own sum is
  invalid, `(-∞, ∞)`: a cylinder wall's flux divides by its anchor's
  distance from the axis, whose interval holds zero. The door reads
  `[0.952, 2.821]` of the same sum. That plate's role is read, so nothing is
  printed; a body whose sign stays unread would print the infinite ends. Read
  off the code, with no document in hand. The door gives a bracket there
  (`CertifiedEnclosure::door_bracket`), so the cure is to ask it.
