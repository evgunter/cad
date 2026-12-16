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

## Measured on the gate's landing census (2026-12-15)

The EMBEDGATE landing census traced two reds of PR 9341's closure run
(run 49464544852). Both are valid on main `adb627477f` and refused on
`embedgate/gate` `9c2e89f274`, so they are **gate-landing blockers**.
That changes this row's weight: a pair split to the depth floor here is
a valid body the gate refuses. The probe was measurement only, in CI's
closure config: a print at each `Uncertified { Departure }` refusal and
at `first_order`'s `Split` returns.

Each refusal is `CellBudget::Depth` turning a Departure split into
`Uncertified` (`crates/topo/src/clearance.rs:2731`) at a vertex the
pair shares alone (`Near { edges: [], vertices: [v] }`). At that point
the deepest splits are `first_order`'s unpresented return
(`crates/topo/src/injective.rs:18292`).

- `sweep::all` `curved_notch_pinch::the_curved_notch_less_a_corner_pinch_meshes`
  (`crates/sweep/tests/curved_notch_pinch.rs:479`). It is refused
  `Uncertified { 6v1, 10v3, Vertex(11v1), Departure }`, cylinder `6v1`
  against plane `10v3`, at depth 75.
  - The cylinder is `Unpresented::Structural(Vertices([11v1]))`; the
    plane is presented.
  - In the cells where both present, the cylinder's zero is a
    `Through` its side at `11v1` and the plane's a `Point` corner; the
    carrier arm signs neither way.
- `sweep::all` `m5_pr12_fix_pass::f4_an_oblique_trihedron_builds_and_passes_tier_3`
  (`crates/sweep/tests/m5_pr12_fix_pass.rs:241`, the Fillet's finish).
  It is refused `Uncertified { 1v5, 13v5, Vertex(31v1), Departure }`,
  sphere `1v5` (the corner patch) against plane `13v5`, at depth 78.
  - The sphere is `Structural(Vertices([31v1]))`; the plane is
    presented.
  - Why the sphere's corner is `Structural` was not traced. By shape it
    fits `work/embedchart/a-torus-or-cone-corner-at-a-vertex-alone-reads-no-quadrant`,
    a sphere's corner at a vertex the pair shares alone read
    `Structural`.

Neither partner is typed stuck, so the pair splits to the floor rather
than refusing at once. Typing the partner would refuse these two
earlier. It would not build them.

