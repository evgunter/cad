---
id: other-distance-floors-are-asked-as-values-at-the-symbolic-scalar
kind: issue
title: Other distance floors, asked only whether they clear, are decided as values and can ask the symbolic tier for a proof
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: M
refs: [other-hull-bounds-still-ask-the-symbolic-tier-to-mark-a-zero]
---

Filed from the sweep of the change that closes
`main-red-the-vessels-lane-parity-does-not-end-since-a-path-reads-each-edge-clear`.

A floor on a distance, clamped at zero, reads exactly 0 wherever it says
nothing. Decided as a value, that 0 goes to the symbolic tier's identity
test, which expands the floor's maxima, minima and roots into a normal form
to show that it is zero, and the caller asked only whether it is positive.
In `region.rs` one such question took 33 s, and another was still running
minutes later when it was stopped.
`region::past_twice_the_band` now decides it as a bound
(`Margin::hull_bound`).

**These ask the same kind of question at the caller's scalar, as a value:**

- `cover::holds_points` (`crates/topo/src/cover.rs:2603`), the nearest
  distance from a cover to a point;
- `EdgePairPose::SpanClear` in `spans_apart`
  (`crates/geom-brep/src/curve_pair/pose.rs:3277`);
- `clears` (`crates/topo/src/census/depth_gap.rs:271`), one box's gap from
  another;
- `ReachRead::FoldBinds` (`crates/geom-brep/src/reach.rs:225`), which asks
  only whether a difference of two lengths is positive;
- `region::one_side_along` (`crates/topo/src/region.rs`), which reads a line
  edge's offsets from a ruling's plane and gives up on a zero. Marked, its
  walks go (2 beside a ruling edge on the leg, on commit `7f8c849e8`);
- `region::Places::passes`, whether a joined path's point is on its course,
  through the shared door `geom::Curve3::on_carrier`. A point on a rim whose
  radius and height are parameters asked for one normal form in each of two
  walks (142 forms, on main `79691bf322`);
- `validate::definitely_positive` (`crates/topo/src/validate.rs:525`), the
  door through which `depth_gap.rs` and others ask for a positive alone.

**Two were timed, by the review of PR 11078**, at zero width in a debug
build (the probes are on branch `sect/review-11078`, at `3ac13bbd02`):

| site | as a value | as a bound |
|---|---|---|
| `spans_apart`: `curve_pair::meet` on two crossing arcs, in a frame that two angle parameters turn | 100.6 s | 35.4 s |
| `spans_apart`, one gap | 18 to 36 s | 20 to 30 µs |
| `holds_points`, one vertex | 0.2 to 0.8 s | under 0.3 ms |

So `spans_apart` runs away as `region.rs` did. The other 35 s of the two
arcs were not traced. The other sites were not timed, and no slow row is
known to be theirs.

Each has to be read before it moves: over a box, a floor that only the normal
form's enclosure could sign becomes undecided, and `holds_points` takes
anything not positive as held, so there it could change an answer.

Closes when each is read, and is decided as a bound or says at its site why
it asks.

**Closed: each is read.** Beside each, what its zero says:

- `spans_apart`, `clears`, `one_side_along`: nothing, and the next reading
  answers. Decided as bounds.
- `FoldBinds`: nothing, and the cover is read. Decided as a bound.
- `definitely_positive`: it takes a bound alone now. Its other caller, the
  meetings ahead along a line in `stands.rs`, proposes no candidate at a
  zero.
- `holds_points`: a zero holds the point, by the number over the whole box,
  so it is asked as a bound first. An undecided reading holds the point too,
  so there a proof could change the answer, and it is asked as a value.
- `passes`: its zero is the answer, that the point is on the carrier, so it
  is a value and stays one. `on_carrier.rs` says so.

**The other 35 s of the two arcs were two more floors of the same kind**, in
the reading of the crossing that is found: the floor of the gap over its
window (`EdgePairPose::Closest`), and the conditions under which a piece of
the window recedes (`PairWindowRead`). Both are read for a positive sign
alone, and are decided as bounds. The two arcs then take 1.8 s, in the build
that took 33 s with `spans_apart` alone marked.
