---
id: chart-turns-are-read-off-stored-ends-and-the-injective-slack-goes
kind: unit
title: Chart turns are read off stored ends as data, and the injective charts' ulp slack goes
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/chart-turns
refs: [8299]
pr: 9030
closed: 2026-12-15
---


## The unit

U13 of the re-posing census (`analysis/oneround/reposing-census/units.md`
and `sites.tsv` on `oneround/reposing-census` at `a2addf0122`), under
Ev's answer on PR 8299. Twenty-five sites in `topo::injective`
(`few_ulps`, `whole_turn`, `continues`, `chart_slack` and its readers;
the touch grants; `on_sphere`), `topo::clearance`'s meet closure and
`topo::separation::image`. Chart turns are read off the stored ends
plus whole turns, as data, not off evaluations, and the ulp slack goes;
`on_sphere` reads `|p − c| − r`; `separation::image`'s hand-rolled
interval arithmetic on a broad-phase box goes to `Interval`.

What could newly refuse, by the census's reading (unsure, per row): a
chart edge whose end lies within ulps of a whole turn, where its extent
comes from evaluation and not from stored ends; a corner touch a
rounding inside a cell's line. The lane measures both; a class of valid
bodies that newly refuses is reported to Ev before the unit lands.

## Tier

M. A single FULL review on Fable 5.2: the touch grants decide whether a
face's chart is injective, and five EMBED programs own the ground.

## Closed

Merged as PR 9030 on 2026-12-15. The row was left open on the tracker by an oversight and closed on 2026-12-18 (found by the definite-sign re-scoping).
