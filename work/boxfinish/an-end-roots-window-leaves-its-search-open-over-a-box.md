---
id: an-end-roots-window-leaves-its-search-open-over-a-box
kind: issue
title: The window past an end's root leaves its quarter turn and its bisection open on the record over a box
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: M
pr: 10924
---

Found behind `a-closed-edge-at-a-junction-is-asked-which-of-its-ends-is-there`: the next
thing that keeps a rod and a bell on its cap from certifying over a box.

**Measured** on a scratch merge of that cure with the order of a rim's cuts
(`b83dd25aa8`). A rod of radius 1 and a bell of tube radius 0.5 on its cap, both orders,
at a box of no width. The union builds in both lanes, and `Interval` leaves open what
`f64` settles:

| | `f64` | `Interval` |
|---|---|---|
| `EndRootRead::Spread` | 0 | 23 |
| `EndRootRead::Run` | 0 | 1 |
| `EdgeFacePose::Clearance` | 0 | 10 |

The first two are `geom_brep::curve_face::end_root::end_window`'s.

- **`Spread`**: the spread is bracketed by 52 halvings, each a `prove` of the excess's
  sign. Close to the root every enclosure holds zero. The search treats that as "not yet
  positive", which is sound, but each such reading stays on the record as undecided, though
  nothing rests on it: the bracket's upper end is always one that was proven.
- **`Run`** (`local`): whether a circle's span is at most a quarter turn. On an edge of
  exactly a quarter turn the difference reads zero at `f64` and `±8.9e-16` over the box. So
  the window covers the span in one lane and not in the other, and the two lanes go on by
  different readings.

`Clearance` was not traced.

- **`Tail`** has `Spread`'s shape: the window is halved until the terms past the pivot are
  proven at most half of it, and each halving that is not proven stays on the record. None
  was seen open in the bell's union.

**The cure.** The three searches (`Tail`, `Spread`, `WindowClear`) ask by
`k_stats::one_sided`, and leave nothing but the reading that ends them or that they refuse on.
`Run` is gone: the run is the lesser of the span and a quarter turn. Whether the window is the
whole span is asked once (`EndRootRead::Whole`), as the length left past it, against the band.

**Closed by** the rows `end_root::rows::a_quarter_arcs_window_is_whole_by_one_record_in_both_lanes`
and `a_search_records_what_it_refuses_on_and_nothing_else`. Measured after it, on main with the
order of a rim's cuts: the rod and the bell leave no `EndRootRead` open over a box of no width,
in either order. Ten `EdgeFacePose::Clearance` are what is left, and their verdicts are the
whole difference between the two lanes' records.
