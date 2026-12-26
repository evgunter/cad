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
whole `v` range as its gap. The same rule also compares control points
only, not weights, so two boundary rows with equal points and unequal
(non-proportional) weights read as closed, in either channel. (It reads
the first and last control rows as the boundary, which holds because
every knot vector is clamped: `KnotVector`'s constructors, `clamped`,
`bezier` and `unit_segment` in `crates/geom-core/src/spline/knots.rs`,
admit no other.) The fix below covers `v` with `u`.

**What such a net does past its seam.** A certificate reads a chart that
closes by this rule in its cover, so a net whose boundary rows agree in
points and not in weights reaches it. The certificate accepts nothing on that
agreement: the composite (`geom_core::spline::compose::tensor`) bounds a span on both
sides of every seam its coefficients leave it on, whatever the rows' weights,
so the bound holds the rows' own distance
(`pcurve_cache::closed_seam_rows::a_row_along_a_seam_whose_rows_part_between_the_breaks_is_refused`).
A point read (`eval_in_cover`) takes one side and only samples. A row that
stays in the domain reads its own side and asks no closure. The volume lane
refuses a face past the seam, and the wedge's stations decide their own
distance across it. What the missing weight test costs is therefore a
refusal later than it might be, by a bound and not by name.

**A joint does accept on it.** `decide_plain_joint` folds the step from an
exit at `u = 1` to an entry at `u = 0` by the period, so it answers that the
joint closes. On a ring whose last row has other weights than its first, that
is said across 0.25 m of the model at `v = 0.5`, at `f64` and at an interval,
at ε 1e-6, 1e-9 and 1.37e-12 (run, PR 11299's review, and the same before that
PR). A body whose wall is torn so along its seam passes tier 3 and finishes:
[`a-wall-torn-at-its-seam-by-its-weights-alone-finishes`](../scalar/a-wall-torn-at-its-seam-by-its-weights-alone-finishes.md),
P0, which takes the weights out of this row.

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
