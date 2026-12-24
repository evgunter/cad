---
id: an-end-roots-window-leaves-its-search-open-over-a-box
kind: issue
title: The window past an end's root leaves its quarter turn and its bisection open on the record over a box
status: open
opened: 2026-12-24
priority: P1
cost: M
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

**Owed.** The bisection's failed halvings are a search's one-sided tests, and leave
nothing on the record. The run is the lesser of the span and the quarter turn, at every
scalar, and whether it covers the span is asked only where that is needed.

**Closes when** the union above leaves no `EndRootRead` open over a box that `f64` settles.
