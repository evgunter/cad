---
id: the-probe-reads-every-vertex-of-a-pair-that-a-face-pair-has-already-decided-overlaps
kind: issue
title: The containment probe reads every vertex of a pair that a face pair has already decided overlaps
status: open
opened: 2026-12-24
priority: P2
cost: M
design: true
---

**What happens.** Where a face of each of two solids lies on one carrier,
facing the same way and sharing interior, the census has decided that the
two overlap before `backstop_instance_containment` reaches the pair
(`crates/topo/src/census.rs:14087`, `coincident`). The backstop then
still places vertices of each solid against the other, in both orders,
until one lies strictly inside. On such a pair the probe changes only
which finding says that the two overlap:

- `InstanceInterference { outer, inner, witness }`, where a vertex of
  `inner` lies strictly inside `outer`'s material. One for each order
  that finds one.
- `SameSideInterference { a, b }`, the two faces, where no vertex does.

The arm's docs state that order as a rule: a vertex inside gives
`InstanceInterference`, "whatever else stands" (`census.rs:13173`).

**What it costs.** `heat_sink` over a box, with the at-rest exception
deleted: 0.68 s of a drive of about 3.3 s, for 245 placements over five
pairs, in one run with counters in. All five are decided by a face pair
first, and each then finds one vertex inside, so all five are named
`InstanceInterference` today.

**Who reads the two names.**

- **Which solids interfere** reads them alike:
  `census_interference_solids` (`census.rs`) and
  `census_finding_solids` (`census/finding_solids.rs`) take the same pair
  from either.
- **The at-rest check** (`crates/editor-core/src/checks/at_rest.rs`,
  `partition` and `localize`) builds the overlap from the pair. It carries
  the finding as `InterferenceFinding::evidence` and does not read the
  witness.
- **The sentence differs** (`crates/topo/src/validate.rs`, `Display`): "a
  corner of one lies inside the other", or "a face of each lies on one
  surface facing the same way".
- **Python's tag differs** (`crates/pncad-py/src/tags.rs`):
  `instance_interference` or `same_side_interference`.
- **Tests** in topo and editor-core match on each name.

**The question.** What does a report owe on a pair that is already
decided: the vertex that lies inside, or only that the two overlap?

- **The overlap only.** The probe is skipped where `coincident` holds. The
  five pairs of `heat_sink` would be named `SameSideInterference`, with
  two faces and no vertex, and up to 0.68 s goes.
- **The vertex too.** The probe stays, and its cost is the price of the
  witness.
