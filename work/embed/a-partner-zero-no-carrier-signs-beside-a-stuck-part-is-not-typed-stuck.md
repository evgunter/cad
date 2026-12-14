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
one such partner stuck: a side that is a row read alone (`Form::Row`
with no `run`, `unsigned_by_row` in `crates/topo/src/injective.rs`).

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
  `unsigned_against` types only a corner of two shared arcs;
- `Zero::Curve` with `run` (a curve run on along its next edge), a row
  or not. It is NOT typed: PR 8703's review showed that the run is a
  corner's fallback reading. At `SPLINE`'s corner with the line from
  `(0.5, −0.5)`, the cell `(0.5, 1.1) × (−0.1, 0.6)` reads the row run on
  along the line, while `(0.6, 1.1) × (−0.1, 0.4)` and smaller cells read
  the line as a side that a carrier holding it signs (probe 47831683357,
  pinned as `a_row_run_on_along_its_next_edge_is_not_typed_unsigned`).
  A locus there would be too large;
- `Zero::Curve` with `past` (`past_read` again). `stuck` types it only
  where `run` is none, or where the vertex it runs past is the one the
  pair shares alone.

None of them is typed stuck against an unpresented partner. It is not
read whether each holds at every depth beside the vertex, which is the
locus `stuck_together` needs to be true. Unlike a row read alone,
these zeros are the cell's reading of a corner, and a smaller cell
holding the vertex may present the face otherwise: the run row does. No measured refusing ask has
been traced to one of them: the drum union PR 8703 measured is all
rows.

## What is needed

For each zero above, either an argument that every cell holding the
vertex is read the same way (then it joins `unsigned_by_row`), or a
measurement showing it never sits beside a stuck part on a refusing ask.
