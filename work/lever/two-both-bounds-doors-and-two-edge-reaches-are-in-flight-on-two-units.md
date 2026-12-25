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

## 2026-12-05: what the merged tree shows (the departure unit over the turn lever)

Read on `oneround/sector-departure` after merging `oneround/ev-sector-bound` at `10905a971` (main with PR 7262). Both units' doors coexist; none is unified.

- **One read, two spellings — the both-bounds door.** `geom_brep::decide_at_lever` (`extent.rs`, the departure unit's: both bounds read eagerly, agreed or a straddle) and `geom_brep::decide_at_reach` (`reach.rs`, the turn lever's: the bound from below first, the bound from above only past a Zero, `decide_past_a_zero`). Where the margin keeps its sign along the lever they answer alike; `reach.rs`'s `Levered` and `Acts` state that shape, `decide_at_lever`'s closure does not.
- **One read, two spellings — the bounds type.** `LeverBounds` (`Exact` or `Between`) and `ReachBounds` (`exact`, `lazy`, `below_only`, `folded`).
- **Two reads, one name — the edge reaches.** `geom_brep::EdgeReach` is an edge's own far distance from a point, both bounds (`cover::edge_reach_bounds`), carrying that point. `topo::wedge_reach::EdgeReach` is the reach of the edge's two faces over it (bound from below off their points, from above off their covers). `pcurves::decision::edge_reach` (`TurnReach`) is a third, the same wedge reach over a face a mint walks. `cover::holds_points` is the turn lever's alone.
- **Where one unit's code meets the other's.**
  - `splitting::rules::edge_wedge` reads the turn lever's `edge_wedge_reach(.., band).bounds()` for `classify_dihedral` and `folded_lever_arm`. It sits beside the departure unit's star corner, whose arm is a `CornerArm` over `geom_brep::EdgeReach`.
  - Tier 3 likewise reads the turn lever's wedge reach in checks 2 and 4 (`validate.rs`, `crate::WedgeReach`) and the departure unit's `WedgeSide` in its pinch corners.
  - The base's `validate::decide_at_lever` and `decide_agreed` (the turn lever's doc for them points at `decide_at_reach`) are gone in the departure unit. `validate::decide_levered` and `tied_vertex::read_tie` call `geom_brep::decide_at_lever`.

## 2026-12-05: one agreement, two rules for a Zero at one length

Named by the link's departure unit (`the-links-cone-takes-the-departure-record`), which routes a cone of directions' readings through the one agreement, `geom_brep::settle_at_bounds` (the both-bounds door's own `decide_at_lever_off` now one of its callers). Each caller decides a reading at one length by its own rule, and two rules for a Zero now share the agreement:

- **The gap rule** (`decide_at_lever_off`, a reading taken off the point it stands for by up to `gap`): a reading `m` stands as Zero only where `m − gap` and `m + gap` both read Zero.
- **The slack rule** (`topo::link::metric::settle_reported`, a link's reading over its tie and its charged first-order residue): a Zero stands as the band reads `m`; only a definite sign is moved by the slack and re-read.

They differ on every reading the band decides Zero within the slack (or gap) of the band's zero edge: the gap rule refuses it, the slack rule keeps it. The link keeps the slack rule (its tie is itself a decided coincidence, `metric::Reading`'s stated reason for a slack); taking the gap rule there is a change to what a link's Zero means, which wants its own measurement and its own unit. One rule for a Zero at one length is this row's.

The slack rule's Zero is not always a decided coincidence. Under `topo::link::metric::Reading::charged` the slack is a first-order residue charged one order down, and no coincidence was decided there; a Zero the band reads within that slack still stands as Zero. Four sites act on a Zero read under a slack: `link::on_ray` (and `Cone::closes`, which counts bounds on bounds by it), `rest::kept_bound`, `Sector::place`'s `Place::Bound`, and `second_order::kind` (a pinch's or a lying line's gap read Zero). Unifying the Zero rule decides what each of them may take a Zero for (the review of PR 8333, row R5, prints both rules on one reading).

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
- 2026-12-23: parked on the design question itself, `a-sign-between-two-directions-out-of-a-corner-names-no-claim-on-curved-edges`, in place of the umbrella.

- 2026-12-24: opened, the item it was parked on being closed. No corner in `topo` reads `EdgeReach::placed_at` or `PlacedReach` any more (`geom_brep/src/extent.rs`), and nothing else in `topo` does; `EdgeReach` itself is still what a departure carries.

- 2026-12-24: `decide_at_lever_off` and `decide_at_levers` are deleted with `PlacedReach`, their one reader, so the gap rule for a Zero at one length is gone and the slack rule of `topo::link::metric` is the one left beside the band alone. `geom_core::k_stats::decide_across_served` has no reader outside its own rows. What this row still owes is one both-bounds door, one bounds type and two names for the two reaches.
