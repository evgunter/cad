---
id: the-arc-held-rows-refusals-are-a-census-kept-by-hand-in-the-test
kind: issue
title: curve_pair's arc-held rows carry a hand-kept census of the poses they excuse as refusals, about 30% of what they read
status: open
opened: 2026-12-01
priority: P3
cost: M
---


Filed from PR 7543's second delta read (`analysis/oneround/conic-pair-readers/delta2-report.md` on `oneround/conic-pair-readers-review` at `4dc4409c1`, N4).

`crates/geom-brep/src/curve_pair/arc_held_rows.rs` reads seven meeting families on the arc-held sections at three ε. It owes a right answer for every pose, and excuses a refusal only where its `REFUSING` list names that pose, lane, band and row, with a reason (`TIP`, `IN_PLANE`, `LEVEL_ARC`, `UNREAD`). A listed pose that answers is red too. The list is honest and keeps the rows from passing a new refusal silently.

It is also large. At the review it held 204 entries of eight fields, about 2,650 of the file's 3,459 lines, against roughly 670 readings, so about 30% of what the rows read is excused. Every improvement turns it red and costs a hand edit. PR 7543's last pass took 27 entries off (`arc_held_rows` and `ladder_rows`) for that reason. `ladder_rows`' slice keeps a list of the same shape.

**Done when** the census is generated rather than written: either the rows read their expected refusals from the unit's ladder and its join (the ladder row already joins base to head), or the list is emitted by a tool and checked for staleness. The reasons stay attached either way. Not reworked in PR 7543 by the orchestrator's ruling.
