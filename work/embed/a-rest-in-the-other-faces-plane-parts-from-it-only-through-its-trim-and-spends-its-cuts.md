---
id: a-rest-in-the-other-faces-plane-parts-from-it-only-through-its-trim-and-spends-its-cuts
kind: issue
title: A rest that lies in the other face's plane parts from it only through its trim, and spends its cuts beside the head
status: open
opened: 2026-12-20
priority: P2
---

Found by `embed/rest-of-an-edge` while it wired the rest ask
(`crates/topo/src/clearance/part_distance.rs:1774`, `ask`; the rest is
read at `:1821` by `distance_to_face`, `:640`).

**The shape.** The slotted pyramid at slot half-width `s = 1e-6`
(`crates/topo/src/rest_rows/rows.rs:138`, `base`; measured by the
ignored `the_hand_over_under_placement_at_certified_error`, `:377`).
Of its 144 rests, 140 clear and 4 read `Undecided Cuts`: the edges from
the apex to `(3, ±s, 0)`, each against a face whose plane holds it
(the carrier distance over the rest's first stretch is
`[-7.8e-16, 6.7e-16]`). Each head reaches 0.0174 along its edge, the
true leave to within its chord. The four are the same two edges read
from each of their two faces.

**Why it spends its cuts.** Against a face whose plane holds it, no
carrier reading lifts the rest's low end: it parts from the face only
through the face's trim, so every cut beside the head's end, where the
distance is just past the band, is read by cells of the trim's fringe
(the run's tally: 17 810 fringe cuts near the head, against 1 460 at
`s = 1e-3`). It stops at `RUN_CUTS`
(`crates/topo/src/injective/near_run.rs:34`) and the pair refuses on
its budget (`CellBudget::RunCuts`). Read from a head at two bands
instead, all 144 clear, in 1.27 s against 4.54 s (opt-level 1, `f64`).

**What it costs today.** A valid body refuses on a budget. No crossing
is let through, so it is not a soundness defect. No sign reading exists
for these rests, since their sign against the carrier is zero.

**Not settled here.** Whether a rest in the other face's plane is
read by its distance to the trim's edge in that plane (a 2-D distance,
decided past the band directly), or whether the cut budget should be
spent differently beside a head. Either changes how a rest is read and
is a design question for the EMBED program before it is a unit.
