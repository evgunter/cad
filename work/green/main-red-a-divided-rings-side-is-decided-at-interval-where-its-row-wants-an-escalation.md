---
id: main-red-a-divided-rings-side-is-decided-at-interval-where-its-row-wants-an-escalation
kind: issue
title: main red (slow set): a divided ring's side is decided at Interval since PR 12090, where its row wants an escalation
status: open
opened: 2026-12-29
priority: P1
cost: C
---

## Finding

From EMBEDGATE, 2026-12-29. `topo::all
a_band_cut_at_its_hole_alone::an_undecided_side_of_a_divided_ring_escalates_at_interval`
(`crates/topo/tests/a_band_cut_at_its_hole_alone.rs:120`) is red at ε 1e-9:

```
normal +1: the side is undecided, and one was picked
```

Walked down main's first parents, each built and run:

| commit | |
|---|---|
| `c301fa0c2a6` (PR 12063's merge) | passes |
| `ca3d8ac1ac5` (PR 12090's merge) | red, and at every later merge run |

**It reads as a better answer and a stale row.** The drum's pocket at `+x`
leaves the middle of the section's chord half a turn from the rim's one vertex,
so no path to it has a decided turn, and the join escalated
(`RingPathRead::Turn`). Since PR 12090 `chord_join::loop_holds_outer` goes on
to the points of the loop's other edges where the chord's middle decides
nothing, and one of those decides. The side it picks is the right one: with the
plane facing either way, both halves pass tier 3 and hold 3.0823975 each, half
of the whole and what the halves hold with the pocket at `+y`, whose side was
always decided.

## What would close it

The row says that the side is read there and holds the volumes, and another
pose holds that an undecided side escalates, if one is still found.
`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`
names this row as a pinned pose of its own finding and is corrected with it.
