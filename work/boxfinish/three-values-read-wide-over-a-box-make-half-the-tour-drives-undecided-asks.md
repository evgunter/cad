---
id: three-values-read-wide-over-a-box-make-half-the-tour-drives-undecided-asks
kind: issue
title: Three values read wide over a box make half the tour drive's undecided asks: a root's subtrahend that is zero at every member, a winding's vector of rounding size, and a period tie joined as a hull
status: closed
opened: 2026-11-28
closed: 2026-12-24
priority: P2
cost: M
refs: [a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice, a-holes-finish-climbs-the-ladder-on-eight-pose-disc-decisions-that-end-indeterminate, the-box-lane-escalates-at-the-nominal-point-where-f64-decides, tier-3-at-every-box-replay-leaf-multiplies-the-decisions]
---


Found by M17's addendum and M18 (the probe lane, 2026-11-28;
`probe/M17-REPORT.md` and `probe/M18-REPORT.md` on
`boxfinish/probe-side-reading` at `03fee65402`; runs on
`boxfinish/probe-switch-off` with main at PR 7712 merged in), on the
tour's first drive with the switch's box arm off. Measured unless
marked. Members are the box's 8 corners and 5 diagonal points per ask.

## What this is not

**No verdict and no split of that drive rests on any of these.** All
511 splits and all 301 refusals name one deciding node whose last
undecided margin is `assert_bound`, the document assertion's own
comparand, and in every one the assertion's boundary passes through
the box (445 with both signs at corner members, 66 reaching the band
from one side; none with two certified children). The drive ends at
512 leaves because the tour's driver sets `max_leaves: 512`
(`demos/tour/src/tolerance.rs`), not at a depth budget. The asks
below sit in two document nodes, in 977 of the drive's 1,023 boxes,
199 of its 211 certified leaves among them: a leaf certifies with
them in it. So on this drive they are leaf time (392 s after PR 7712,
of which 55% is in leaves that go on to split). Elsewhere a margin of
the same shape does block: `the-box-lane-escalates-at-the-nominal-point-where-f64-decides`.

## The three values

- **A root's subtrahend that is zero at every member** (26,784 asks:
  `curve_carrier_clear` 13,392, `curve_pair_span_end_chord` 8,928,
  `curve_carrier_gap` 4,464). All three divide by ONE denominator,
  `sqrt(…) − (a sum)`: [−5.4e-5, 3.4e-4] over the box, 1.874e-4 to
  1.920e-4 at every member, so the margin is invalid by the
  enclosure's width alone. The sum is [−9.5e-5, 1.1e-4] over the box
  and −1.4e-20 to 6.8e-21 at every member: a value that is zero,
  carried on the value channel as wide as the box. **Inferred, not
  re-traced:** this is `geom_brep::quartic::quadratic_roots` dividing
  by `√disc − b` on the wall quadratic whose `b` is identically zero,
  which is what PR 7724 (the wall's roots) re-spells. The probe lane
  is asked for one pass with PR 7724's branch merged in; if the asks
  go, this bullet closes with that PR.
- **A winding's vector of rounding size** (8,270 asks,
  `side_at_infinity_winding`, `solid_contain`'s loop turn): `atan2`
  of two differences each about 1e-12 wide over the box and 4.5e-14
  to 8.3e-13 at every member. That is not a width: the vector is
  about 1e-12 long at every member, three decades inside the band,
  so an angle is being read off a vector that is zero to rounding.
  DESIGN `[simple.conditioned]`: a quantity that can vanish is a pose
  decided before anything takes its angle. The stored values behind
  the two differences are not traced. The fixed-ray unit
  (`the-side-readers-ray-rides-the-body-it-reads-over-a-box`) re-poses
  the side reader's ray and may move this; re-measure after it.
- **A period tie joined as a hull** (`period_near_mark`,
  `curve_pair_span_end_side`): `Period::run_from`
  (`crates/geom-core/src/period.rs`) at a tie of `period_run_behind`
  returns `ahead.enclosure_hull(behind)`, the two candidates of a
  selection, which differ at every member by exactly one period
  (−1.5708 and 4.7124). Which is right at a member is the sign of
  `n − from` there, and the probe's own pass reads `n − from` as a
  point. Not traced: why the lane's `period_run_behind` margin ties
  where that difference is a point. A tie between two branch values
  carried as a value is the reader's to re-pose so the branch is a
  decision.

## What done looks like

Each value traced to what mints it, then fixed there: the asks gone
from the drive's count, measured by the drive's leaf time and by the
nominal-point table's `Invalid` rows, with no verdict of the tour
moved. One unit per value that survives PR 7724 and the fixed-ray
unit. (BOXFINISH orchestrator)

## Parked on the read door (2026-12-06)

ERROR-DESIGN E12 (Ev, PR 7852): over a box a read encloses the
value's expression, and no site is re-spelled for the box's sake. The
three values are re-measured with the door on
(`sites-re-spelled-for-a-boxs-sake-are-not-re-judged-once-a-read-encloses-the-expression`).

## Re-judged with the read door on (2026-12-23): gone from the tour's first drive, still there where the door declines

Measured on PR 9973: the tour's first drive with every undecided
decision at `Sym<Interval>` printed by name. It ends as this row has it
(211 certified, 301 refused, 511 splits) and leaves 812 decisions
undecided, every one `assert_bound`, the drive's own comparand, once for
each split and each refusal. `curve_carrier_clear`,
`curve_pair_span_end_chord`, `curve_carrier_gap`,
`side_at_infinity_winding`, `period_near_mark` and
`curve_pair_span_end_side` are undecided in none.

The root's subtrahend was cured at the site too (PR 7724), and putting
the plain spelling back moves none of these counts, so the door alone
covers it here. `Period::run_from` still joins its two copies at a tie:
what is gone is the undecided asks, not the hull
(`work/readreach/a-selections-value-over-a-box-is-the-hull-of-its-arms.md`).

### Where the door declines (why this row is open)

The door reads a margin only through an expression it can enclose. One
that holds an opaque value (a crossing found by iteration) it does not,
and the value's own interval is the read, spelling and all
(`Real::meet_readings` in `geom-core` states the class). A unit slab of
height `1 ± h` less a round rod leaning half a radian, by
`topo::subtract` at `Sym<Interval>` with the shipped rules, is such a
body. Its undecided asks, each with whether its margin reaches an opaque
node (a scratch log, PR 9973):

| predicate | undecided, `h = 0.25` | widest |
|---|---|---|
| `curve_carrier_clear` | 102 (and 9 that reach none) | 3.2 |
| `curve_pair_span_end_chord` | 63 | 3.5 |
| `curve_carrier_gap` | 45 | 5.5 |

So the three asks this row names are undecided there, though on no leaf
of the tour's first drive. None of the three is left undecided at
`h = 0.45`, where the walk stops earlier. Not shown: that the wide
values this row found are what widens them on this body.

## Closed (2026-12-24, tracker clean-up): merged into `an-offset-read-twice-through-its-own-foot-or-axial-part-widens-over-a-box-in-twenty-five-generic-readings`

The three values are gone from the tour's first drive (PR 7724 and the read door). What the 2026-12-23 re-judging left is the read door declining an opaque value on the leaning-rod body, which the survivor holds.
