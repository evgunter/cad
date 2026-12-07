---
id: a-partner-zero-no-carrier-signs-beside-a-stuck-part-is-not-typed-stuck
kind: issue
title: Beside a part stuck at a vertex, a partner presented by a zero no carrier arm reads (a past side, a side through a vertex, a corner of two regular sides, a curve run on along its next edge) is not typed stuck, so the pair splits to the depth floor
status: open
opened: 2026-12-07
priority: P2
cost: M
---


## Finding

From the sweep of PR 8703 (`embedwalk/departure-budget`), which types
one such partner stuck: a side a row bounds (`Form::Row`,
`unsigned_by_row` in `crates/topo/src/injective.rs`).

Where one face's part of a touching pair is `Unpresented::Structural`
at a vertex and the other's is presented, `first_order` has one arm
left: the stuck face's carrier signing the partner (the carrier arm).
`stuck_together` refuses the pair at once only where the partner is
typed stuck there too (`unsigned_against`, `unsigned_by_row`);
otherwise the pair splits, and every sub-pair holding the vertex splits
again to the depth floor.

`sign_on` with no `On` (the carrier arm's call) answers `None` for
these zeros at any depth, read off its arms:

- `Zero::Past`: `past_read(p, None)` is false ("never in the carrier
  arm");
- `Zero::Through`: needs an `On`;
- `Zero::Corner` of two regular sides, or of two collapsed ones, and
  any `Zero::Corner` under a carrier with no linear part (not a plane);
- `Zero::Curve` with `run` (a curve run on along its next edge), and
  with `past` (`past_read` again). The past curve is typed stuck already
  (`stuck`).

None of them is typed stuck against an unpresented partner. Whether
each holds at every depth beside the vertex (the locus
`stuck_together` needs to be true) is not read: unlike a row, these
zeros are the cell's reading of a corner, and a smaller cell holding the
vertex may present the face otherwise. No measured refusing ask has
been traced to one of them: the drum union PR 8703 measured is all
rows.

## What is needed

For each zero above, either an argument that every cell holding the
vertex is read the same way (then it joins `unsigned_by_row`), or a
measurement showing it never sits beside a stuck part on a refusing ask.
