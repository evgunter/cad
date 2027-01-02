---
id: work-is-counted-in-one-unit-where-it-is-done
kind: unit
title: Work is counted in one unit where it is done, a kept result charged once by its content, and the count reports and refuses nothing yet
status: dispatched
opened: 2026-12-28
priority: P1
cost: H
---

The first unit of `docs/DESIGN.md` `[failure]` as Ev approved it (PR 11000, 2026-12-28).
It carries no cap: until the count of a question depends on the question alone, it may only
report.

**Done when:**

- `geom_core` counts work where it is done: one for an operation on intervals, two for a test
  of a number against the tolerance, at least one for each round of a search. No search states
  its own count.
- An outermost search opens a question, and what it asks on the way is counted in it. Parts
  that run in parallel are counted to the same number in any schedule.
- A kept result is charged once in a question, known by its content, at what it costs from
  nothing: an entry holds its own work and the list of the entries that it read. Every store of
  kept results goes through one door that charges, `bern_weights`
  (`geom-core/src/spline/compose.rs`) and `large_weights` among them, and a gate finds a
  store that does not.
- Readings held on curves and surfaces are known by content. Today two equal surfaces built
  apart are two entries.
- A test asks the same questions with the stores full and empty, and the counts are equal.
- What is handed down has room for the caller's stop beside the factor, so that a stop inside
  an operation
  (`work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`) needs no
  second pass over the signatures.
- **What it costs is measured**, in time and in memory, on the suites, the tour and the loft
  turned by 0.6: the count alone, and the lists. The count alone slowed four tests by 0.6 to
  8%. If the lists are dear, stop and say so: Ev was promised to hear of it before anything
  is changed.

**Where to start:** the scratch recorder on `scalar/what-a-step-costs` (`stepcost/REPORT.md`,
`REPORT-2.md`), which counted all of this and is not for merging; the designers' reports
(`briefs/fork-cap-unit/` on `scalar/briefs`).
