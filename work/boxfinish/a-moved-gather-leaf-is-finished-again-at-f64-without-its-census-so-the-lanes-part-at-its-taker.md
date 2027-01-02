---
id: a-moved-gather-leaf-is-finished-again-at-f64-without-its-census-so-the-lanes-part-at-its-taker
kind: issue
title: A moved ⊔ leaf is finished again at f64 from values, without its census, so a drive's two lanes log different vectors at its taker
status: closed
opened: 2026-12-06
closed: 2027-01-02
priority: P1
cost: E
rides_with: delete-the-box-scalar-sweep-leaf-switch
branch: boxfinish/delete-sweep-leaf-switch
---

Found by both re-reviews of PR 7723 (gather-carries) and filed by that
lane. The probes:
- `boxfinish/review-gather-carries-r1`'s
  `crates/topo/tests/review_gather_carries_r2.rs`
  (`r2_a_moved_gather_leaf_is_taken_at_f64_and_interval`,
  `r2_a_mirrored_gather_leaf_is_taken_at_f64_and_interval`);
- `boxfinish/review-gather-carries-r2`'s
  `crates/sweep/tests/review_gather_carries_r2_moved_replay.rs`
  (`review_a_moved_gather_logs_one_vector_at_every_lane`).

It is on main already. This unit changes which part is missing.

**What parts.** A `⊔`'s leaf (`AtRestPolicy::leaf_assembled`) is moved
(`LeafBody::moved_by`: the mirror, the twist, a held value's move), then
taken (`topo::take`).
- At `f64` and `Probe` the move finishes the image again as a plain body
  (`LeafBody::moved_by` for `AtRestBody`: `T::leaf(Built::of(image)...)`,
  `crates/topo/src/finish.rs`). That is tier 3 from values, held for the
  taker to relog. It is not the `⊔`'s gate (`finish_assembled`), so no
  census runs, and the image's records are the source's, unread by a
  census.
- At the box scalars the move moves the replay. Its taker runs the `⊔`'s
  gate (`take` → `finish_assembled` over `Replay::assembled`), which
  carries or derives tier 3 and then runs the census.

So the two lanes' takers log different vectors. Unmoved, they log one.

**Measured** (two finished bricks 1 cm apart, the `⊔`'s leaf turned 0.02
rad about `z`, then taken; the verdicts logged from the `⊔` on; f64
against plain `Interval` at the point turn). The head is
`boxfinish/gather-carries` after its third fix pass, and "derive forced"
is that head with the gate's carried arm switched off (main's path):

| | moved, f64 | moved, Interval | unmoved, f64 | unmoved, Interval |
|---|---|---|---|---|
| head (carries) | 1,709 | 312 | 312 | 312 |
| derive forced (main's path) | 1,709 | 2,021 | 2,021 | 2,021 |

- The `f64` image's 1,709 is tier 3 from values with no census. 2,021 −
  1,709 = 312 is the census.
- On main the box lane logs tier 3 and the census (2,021); with the carry
  it logs the census alone (312).
- The reviewers measured 1,757 at `f64` on `fd79522365`, before main's
  merge at `eeb0ec7728`.

**Where it matters.** A drive certifies a leaf only on exact
verdict-vector equality with its `f64` witness, so a document that moves
a `⊔` (a mirror or a twist of an assembly), whose result a door then
takes, parts its lanes at that taker on main and on this head alike. No
row of the suite moves a `⊔` leaf and compares the lanes.

**What done is.** A moved `⊔` leaf logs one vector at both lanes. Either
the `f64` move keeps the `⊔`'s gate: it re-runs `finish_assembled`
over the moved graft (the arrivals map and the moved kept verdicts are
the replay's `Arrivals`; at `f64` the leaf is an `AtRestBody` that holds
none), or the box lane's taker logs what `f64` logs. It goes with the
switch: once the box scalars' leaf is finished, a moved `⊔` is a moved
finished body at every lane (`FinishedBody::moved_by`, no re-finish).
So this is an item on `delete-the-box-scalar-sweep-leaf-switch`'s list,
or a gate-keeping move before then. The leaf doc's sentence that a
moved leaf's `f64` record "is what the box lane's taker decides of the
same body" (`AtRestPolicy::leaf`, `crates/topo/src/props.rs`) is
corrected to cite this row. (gather-carries lane)

**2026-12-13, orchestrator: it rides with the switch.** PR 7723 is on
main, so the box lane now logs the census alone (312) and the `f64`
move logs tier 3 from values (1,709). Of the two ways to done above,
the gate-keeping move (the `f64` move re-running `finish_assembled`) is
code the switch deletes, and the switch is the final state: a moved `⊔`
is a moved finished body at every lane. So this row is not a unit of
its own. What it owes the switch's unit: a row that moves a `⊔` leaf
and compares the two lanes' vectors at its taker (none exists), and the
corrected sentence at `AtRestPolicy::leaf`.

## Closed (2027-01-02): with the switch

A moved `⊔` is a moved finished body at every lane, and the move runs no finish. The row that compares the lanes'
vectors is `crates/topo`'s `a_moved_gather_logs_one_vector_at_f64_and_interval`, and through a drive
`a_mirrored_gather_under_a_union_driven_certifies_in_one_leaf`. The sentence at `AtRestPolicy::leaf` went with it.
