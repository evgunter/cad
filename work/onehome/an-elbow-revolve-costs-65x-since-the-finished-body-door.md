---
id: an-elbow-revolve-costs-65x-since-the-finished-body-door
kind: issue
title: An elbow revolve costs 65x since the finished body became the doors' one constructor
status: open
opened: 2026-11-10
priority: P2
cost: M
---

Filed by `pcert/spline-certificate-door` (PR 6531's cost re-take), bisected
on main's first-parent line.

## What

`sweep::all pinned_corners_at_the_loft_door::an_elbow_reads_alike_from_every_spelling`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`): the unit circle
turned about an axis outside it, in its plane or tilted 0.3 rad out of it,
authored from every 45° and in both senses, every spelling built.

At opt-level 1, `--test-threads 1`, one row at a time:

- `40e3f0f7f971901203be7778cde7ace23763f01a` (main before the merge): 0.188 s;
- `80a5227c5a368278c3c0740908f4186de75292f5`, the merge of PR 6371
  (`onehome/finished-body`: "the scalar's finish is the one constructor of a
  finished body; doors take and return it, consumer re-gates go"): 15.05 s;
- main at `bc788a7b8`: 14.8–15.4 s.

The bisect's other points agree: every first-parent commit up to
`40e3f0f7f` reads about 0.2 s, every one from `80a5227c5` on about 15 s. The
row is unchanged between them (`git diff f6e97bd62 bc788a7b8 --
crates/sweep/tests/pinned_corners_at_the_loft_door.rs` is empty), so the
cost is the kernel's.

## Where to look

Not profiled. PR 6371 changed `crates/sweep/src/revolve/mod.rs`, `loft.rs`,
`extrude.rs` and `test_support.rs`; the elbow is a revolve, so the finish its
door now runs is the first suspect (a gate per build, once per spelling the
row builds). If the finish is meant to cost that, the row belongs in
the slow set and the cost is the design's; otherwise the finish repeats work
the door has already done.

## Fix

Profile the row at `80a5227c5` against `40e3f0f7f`, and either cut the
repeated work or record the cost as the finish's (and move the row to the
slow set, which it now passes the 0.5 s bar for).

## Read 2026-12-26 (nothing run)

The row is a loft, not a revolve. `an_elbow_reads_alike_from_every_spelling`
calls `sweep::loft_body` on two placed circles, and no revolve door. So the
suspect in "Where to look" is the wrong door.
- `loft_body` (`crates/sweep/src/loft.rs`) is `loft_body_construction(..)`
  then `.leaf(tol)`, which is `T::leaf(topo::Built::of(body), tol)`: one
  finish a loft, by reading.
- The row's loops make 2 × 4 × 3 × 8 × 2 = 384 lofts. 15 s over them is
  about 39 ms each, against about 0.5 ms before. So this is likely the
  price of the at-rest gate on one lofted elbow, not one finish repeated.
- `work/boxfinish/tier-3-at-every-box-replay-leaf-multiplies-the-decisions.md`
  already lists this row among those that "the loft door finishes" at `f64`,
  in the slow set, and takes the cost as the finish's.
Next: profile one lofted elbow's finish, not the revolve door. What tier 3
costs at a door is that other row's question too.
