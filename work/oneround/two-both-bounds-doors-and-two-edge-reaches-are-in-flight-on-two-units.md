---
id: two-both-bounds-doors-and-two-edge-reaches-are-in-flight-on-two-units
kind: issue
title: Two both-bounds doors and two EdgeReach types are in flight on two units: decide_at_reach over ReachBounds (the turn lever) beside decide_at_lever over LeverBounds (sector-departure, from validate)
status: open
opened: 2026-12-01
priority: P1
cost: M
---


Found by the orchestrator on 2026-12-01, writing the review brief for the turn lever (PR 7262, frozen head `0c48bcead9`) with `sector-departure` (PR 7942, head `a8ad269c4a`) in its fix pass. Neither branch holds the other.

**The doors.** On main `topo::validate` holds `decide_at_lever` and `decide_agreed` over `geom_brep::LeverBounds`: decide at both bounds, and they agree or the reading straddles and refuses.

- **The turn lever** adds `geom_brep::decide_at_reach` (`crates/geom-brep/src/reach.rs`) over a new `ReachBounds`: decide at the bound from below, where a definite sign stands; read the bound from above only on a Zero (lazily, with a typed missing bound). It keeps `validate`'s doors beside it. Its doc states the precondition that makes the two the same decision, "`margin` grows with the length it is levered at", which nothing enforces.
- **`sector-departure`** moves `validate`'s doors down into `geom_brep` as `decide_at_lever` (with `decide_at_lever_off` and `decide_at_levers`, `crates/geom-brep/src/extent.rs`) and deletes `validate::decide_agreed`.

**The reaches.** The turn lever adds `topo::wedge_reach::EdgeReach<'w, 'a, 'c, T>` (an edge's reach inside a wedge reader: points read eagerly, covers on first ask). `sector-departure` adds `geom_brep::EdgeReach<T>` (a reach from a vertex along an edge, holding its pivot). One name, two things, two crates.

**What is owed.** Once both have landed: one both-bounds door in `geom_brep` (the lazy second read is an evaluation order of the same decision where the margin is monotone in the lever; where it is not, neither door's result at one bound stands between the bounds, which `sector-departure`'s report says of `bound_side`'s jet), one bounds type, and two names for the two reaches. The second unit to land says in its body what it met of the first; the unifying is this row's. The turn lever's reviewers are asked (claim C10 of their brief, `analysis/oneround/turn-lever-review-brief`) for which margins the two doors decide differently.

**Also on this row** (from the departure unit's delta review, Y3): the free doors `geom_brep::decide_at_lever`, `decide_at_lever_off` and `decide_at_levers` are `pub` over a bare `LeverBounds`, so any caller decides at any bounds it holds; `geom_brep::edge_reach_bounds(carrier, span, pivot, above)` and `span_reach_bounds` are `pub` and take a caller's `above`; and `topo::cover` holds two doors for one edge's far distance, `edge_reach_bounds` (bounds, read by the offsets, the census's line wedges and a face's boundary reach) and `departure_reach` (the `EdgeReach` mint). The one door and the one bounds type this row owes close these too.

**And main's `topo::cover::face_extent_below`** (`crates/topo/src/cover.rs:648`, read by `boolean/reduce.rs:691` and `separating.rs:176`): a face's lever from below, the largest of its boundary edges' `edge_extent_inf`, a third door for a length from below beside `edge_reach_bounds` and `departure_reach`. Met by the departure unit on merging its base at `ce5c177e9`; left as it stands, for this row's unifying.

## 2026-12-04: `decide_past_a_zero` takes a Zero nothing ties to its reading

Found by the turn lever's delta review (reviewer r1 D4, reviewer r2 m3,
both by inspection). `geom_brep::decide_past_a_zero(rows, lower, reading,
reach, band)` (`crates/geom-brep/src/reach.rs`) resumes the door after a
Zero decided elsewhere. Only a `debug_assert` checks that `lower` is a
Zero, and nothing checks that it is `reading`'s, read at the reach's bound
from below.

It has one caller, the singular-set turn (`turn_at_reach`,
`crates/topo/src/pcurves/decision.rs`):
- it hands the walk's own Zero (`BranchMiss::OnMark`, decided by
  `geom_core::period`'s walk over the gap levered at the bound from below);
- it re-reads `Levered::first(mark)`.

The two agree by the caller's care: the mark is the gap less the
branches' multiple, read at the same lever. The reading is decided once,
as T9 ruled.

Tying them is not a small change. The door would have to take the first
read itself, which decides the mark twice, or take a value only that
read mints, which `geom_core::period`'s walk mints in another crate from
another margin. That is a design for whichever unit unifies the two
doors.
