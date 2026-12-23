---
id: a-touching-pairs-shared-area-is-answered-off-the-first-shared-run-so-a-box-passes-a-members-overlap-in-silence
kind: issue
title: The chart-region walk stops at the first shared run, so over a box a pair that overlaps at some member can answer as touching with nothing recorded
status: closed
opened: 2026-12-23
priority: P1
cost: M
pr: 10004
branch: boxfinish/a-shared-chart-areas-sign-over-a-box
refs: [a-shared-chart-areas-sign-is-undecided-at-a-sixteenth-of-the-tolerance-where-main-certifies]
closed: 2026-12-23
---

`chart_region::proper_crossings` returns `TouchingBoundary` at the first
pair of edges that share a run, so no later pair is read. The one reading
after it, the interior witness (`decomposition_witness`), places its
candidates by the middles of the corners' enclosures, so where the
nominal pair has no shared cell it proposes no point in one that another
member has.

**Measured** on main's reader (`glued_pair_overlap`, `Sym<Interval>`): an
L, `[0,3]x[0,1]` with `[0,1]x[1,2]`, and a block in its corner,
`[1-g,3]x[1,2]`. At `f64`, `g = 0` touches and `g = 1e-3` is
`PositiveArea`. Over `g` in `[-1e-3, 1e-3]`, and in `[-1e-5, 1e-5]`, the
box escalates in 9 of the 12 ways to order the L's corners and the two
faces, and in the other 3 answers `TouchingBoundary` with nothing
recorded. Which it does depends only on the order.

**Not shown:** that a whole document certifies wrongly by it. The census's
other sweeps read the same cells and may escalate there.

## Closed

PR 10004: the outlines are read whole, so the answer turns on no corner or
order, and a pair of edges that no reading places leaves the pair undecided
(`chart_region`: `lane_rows::a_pair_a_member_laps_past_its_first_shared_run_escalates`).
