---
id: a-chart-rows-refused-box-reads-as-the-whole-line-which-means-coverage-elsewhere
kind: issue
title: ChartCurve::at, rate and deck read a refused row's box as the whole line, the value edge_ranges uses for coverage: each reader should choose its direction from an Option
status: open
opened: 2026-12-05
priority: P2
cost: M
---


Filed by EMBEDCHART's endpoint-census unit (PR 8295), from its review.

## What

`injective::bounds` (`crates/topo/src/injective.rs`) now refuses a chart
row's box with an end that does not certify. `ChartCurve::at` and `rate`
then answer `whole_line()`, and `deck` answers no deck. The same value
`whole_line()` also means "covers everything" in `edge_ranges` (a full
iso's range), so one interval carries two meanings, and every reader of
`at`/`rate` has to be safe on the whole line in its own direction.

PR 8295 swept the about 30 readers. A strict read fails on the whole line
(`is_bounded`, `turn_ladder`, `within`, `x.lo() > a`), so most refuse.
`meets_rect` reads it as meeting, so the piece is examined, not dropped.
One reader admitted on it: `curves_lean`'s lean read as `Lean::Undecided`,
the premise of `alone_run`'s and the both-shared run's admission. That
reader now asks, and gives no lean. A NaN sentinel would be unsafe the
other way: `meets_rect` on NaN reads "misses", which `walk_from_vertex`
takes as the piece being gone.

## Owed

`at`, `rate` and `deck` return `Option` (or a typed refusal), so each of
their readers states which way a refused row reads at its site, rather
than every reader being safe on one shared sentinel by inspection.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

Shape only, not re-measured: a typing finding (`at`, `rate` and `deck` answer a shared sentinel), with no failing case.

## Read 2026-12-26 (nothing run)

- The sentinel is now made in two places only in `ChartCurve`
  (`crates/topo/src/injective.rs`): `point_over` (behind `at`, `on` and
  `on_lap`) and `derivative_over` (behind `rate`, `rate_from`, `rate_lap`
  and `second_rate`). So `second_rate` and the lap readers carry the same
  double meaning, which the row does not list.
- `deck` already returns `Option<(i64, Interval)>`, and its three callers
  (`lapped`, `reduced` and the one that keeps only the count) pass `None`
  on. Nothing is owed there.
- `chart_lean` still guards by `is_bounded`, by a comment naming this case.
- Next step: type `point_over` and `derivative_over` first. The remaining
  work is their readers.
