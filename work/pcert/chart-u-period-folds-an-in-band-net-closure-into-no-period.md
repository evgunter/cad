---
id: chart-u-period-folds-an-in-band-net-closure-into-no-period
kind: issue
title: chart_u_period folds an in-band seam closure into 'no period', so a spline wall's wrap joint misses as decided
status: open
priority: P3
cost: M
refs: [an-in-band-near-pole-read-is-dropped-so-a-half-turn-joint-misses-as-decided]
opened: 2026-10-14
---

Found by PR 5071's second review (MINOR-2); filed in that PR. The same
class as its parent: an undecided reading folded into a decided answer.

**The fold.** `topo::pcurves::chart_u_period`
(`crates/topo/src/pcurves.rs`) decides whether a spline
chart's net closes in `u` by `pcurve_chart_u_closed` on each seam pair
of control points, and takes `Ok(Sign::Zero) => {}`, `_ => return None`.
An in-band seam distance is folded into "no period", the same answer as
a seam decided open.

**The reach.** A spline wall whose seam rows are apart by more than
the band's zero and less than its escalate edge. Its chart is read as
aperiodic, so `decide_joint`'s azimuth rule is `Aperiodic` and a wrap
joint (a seam crossed whole) keeps its gap of a whole `u` range.
`spline_gap_closes` then decides that gap a definite
`PinMiss::Discontinuity`, i.e. `PcurveMintError::LoopDiscontinuity`,
where the honest answer is an escalation: the net may close.
The joint's step is measured on the chart it is given
(`decision::JointStep`), so the step from the last `u` to the first of
such a net runs round the whole sheet and reads as the body's gap.

**The `v` channel too (PCERT unit C).** `chart_u_period` and
`chart_v_period` now share one closure rule, `net_closes`
(`crates/topo/src/pcurves.rs`), deciding `pcurve_chart_u_closed` or
`pcurve_chart_v_closed`. The fold is that helper's, so a net whose `v`
seam rows sit in band is read as open in `v`, and its seam joint keeps a
whole `v` range as its gap. (The rule reads
the first and last control rows as the boundary, which holds because
every knot vector is clamped: `KnotVector`'s constructors, `clamped`,
`bezier` and `unit_segment` in `crates/geom-core/src/spline/knots.rs`,
admit no other.) The fix below covers `v` with `u`.

**Rows that part by their weights** are read as the two curves they are
(`geom_brep::spline_net_closes`), so a share of the weights in band folds to
open as a gap of the points does. The fix below covers it too. Two things
measured in PR 11332's review belong with it. The rule reads a bound of the
rows' distance, 2.5 to 4.5 times the distance itself on a barrel, so walls
whose rows part by 0.31 to 0.39 ε (a bound of 1.005 to 1.67 ε) are read as
open and refused as `LoopDiscontinuity`, at ε 1e-9, 1e-6 and 1.37e-12. And a
sound barrel 1 mm in size, its last column's weights the first's times √2,
every weight rounded to 6 digits in its file (rows 0.77 ε apart, a bound of
2.65 ε), does not import.

**Pinned** by `pcurves::net_period_rows::a_seam_a_near_band_offset_apart`
(`crates/topo/src/pcurves.rs`): a prism net closed in `v` whose last row
is moved off its first by `d`. Under the band's zero (`d` up to 0.5 ε)
it reads closed and its seam crossing is one `v` period; in the band it
folds to open and the same crossing refuses as a decided
`PinMiss::Discontinuity`. The fix turns that last assertion into an
escalation.

**The fix shape.** `chart_u_period` answers a tri-state (closes, decided
open, in band with its cause). Its callers (`chart_boundary`,
`decide_joint`'s callers, the split and merge walks, about six sites)
surface the in-band case as an escalation.

**Same shape elsewhere, not judged:**
- `editor-core::expr::refuse_non_finite`
  (`crates/editor-core/src/expr.rs:1908`, `expr_non_finite`):
  `Ok(Sign::Zero) => Ok(value), _ => Err(NonFiniteResult)`.
- `editor-core::clearance` (`crates/editor-core/src/clearance.rs:3370`):
  `Ok(Sign::Zero) => .., _ => false` on the bound's margin.

**Sweep owed with this item** (PR 5071 review, R1 S4): the
`.ok()` / `.unwrap_or(..)` drop of an `Err` on a `Result<Sign, _>`, a
shape PR 5071's sweep named as its blind spot and did not walk. It is
common in this codebase; walk it here and dispose of each hit.
